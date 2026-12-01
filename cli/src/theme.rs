//! The theme as the desktop draws it: the theme file and the appearance settings in, the views
//! consumers read out.

use crate::tr as trf;
use serde_json::Value as Json;

const DEFAULT_ACCENT: &str = "slate";

/// Both palettes with the chosen accent, sizes in pixels, motion in each engine's units: what
/// `fuze config get theme`, the app styles, the theme check and the installer read.
pub fn palettes(theme: &mut Json, appearance: &Json) {
    accent(
        theme,
        appearance["accent"].as_str().unwrap_or(DEFAULT_ACCENT),
    );
    // The same folders, with the app drawings fuze-app-icons filters to gray or to Fuze's red.
    if let Some(filter @ ("mono" | "fuze")) = appearance["app_icons"].as_str() {
        let name = format!(
            "{}-{filter}",
            theme["icons"]["name"].as_str().unwrap_or_default()
        );
        theme["icons"]["name"] = name.into();
    }
    crate::sizes::resolve(theme);
    crate::motion::resolve(theme);
}

/// Only the palette `appearance.mode` picks, what `fuze config export` gives the shell and
/// Hyprland.
pub fn active(theme: &mut Json, appearance: &Json) {
    palettes(theme, appearance);
    if let Some(palette) = appearance["mode"]
        .as_str()
        .and_then(|mode| theme["color"].get(mode))
        .cloned()
    {
        theme["color"] = palette;
    }
}

/// A theme color as Qt reads it: `#aarrggbb`.
pub fn qt_color(hex: &str) -> Result<String, String> {
    let [r, g, b, a] = crate::contrast::parse(hex)
        .ok_or_else(|| trf!("not a theme color: {hex}", hex))?
        .bytes();
    Ok(format!("#{a:02x}{r:02x}{g:02x}{b:02x}"))
}

/// Every color of the theme, the strings that start with `#`, in Qt's order: what the shell reads,
/// converted here once. A color that is not one fails, whoever reads the theme.
pub fn to_qt(theme: &mut Json) -> Result<(), String> {
    match theme {
        Json::String(text) if text.starts_with('#') => *text = qt_color(text)?,
        Json::Object(map) => map.values_mut().try_for_each(to_qt)?,
        Json::Array(list) => list.iter_mut().try_for_each(to_qt)?,
        _ => {}
    }
    Ok(())
}

pub fn accent(theme: &mut Json, accent: &str) {
    let Some(preset) = theme.pointer(&format!("/accents/{accent}")).cloned() else {
        return;
    };
    for mode in ["dark", "light"] {
        if let Some(colors) = preset.get(mode).and_then(Json::as_object) {
            for (name, value) in colors {
                theme["color"][mode][name] = value.clone();
            }
        }
    }
    if let Some(icons) = preset.get("icons") {
        theme["icons"]["name"] = icons.clone();
    }
    if let Some(gnome) = preset.get("gnome") {
        theme["gnome"]["accent"] = gnome.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_follow_the_appearance() {
        let theme = serde_json::json!({
            "icons": { "name": "Original" },
            "font": { "size": 17, "lengths_at": 13, "scale": { "body": 1.0 } },
            "island": { "height": 34 },
            "color": { "dark": { "accent": "dark" }, "light": { "accent": "light" } },
            "accents": { "slate": {}, "blue": { "icons": "BlueFolders",
                "dark": { "accent": "chosen-dark" }, "light": { "accent": "chosen-light" } } }
        });
        let mut both = theme.clone();
        palettes(&mut both, &serde_json::json!({ "accent": "blue" }));
        assert_eq!(
            both["color"],
            serde_json::json!({ "dark": { "accent": "chosen-dark" }, "light": { "accent": "chosen-light" } })
        );
        assert_eq!(both["icons"]["name"], "BlueFolders");
        assert_eq!(both["font"]["px"]["body"], 17.0);
        assert_eq!(both["island"]["height"], 44.0);
        for mode in ["dark", "light"] {
            let mut drawn = theme.clone();
            active(
                &mut drawn,
                &serde_json::json!({ "mode": mode, "accent": "blue" }),
            );
            assert_eq!(
                drawn["color"],
                serde_json::json!({ "accent": format!("chosen-{mode}") })
            );
            let mut neutral = theme.clone();
            active(&mut neutral, &serde_json::json!({ "mode": mode }));
            assert_eq!(neutral["color"], serde_json::json!({ "accent": mode }));
            assert_eq!(neutral["icons"]["name"], "Original");
        }
    }

    #[test]
    fn filtered_app_icons_keep_the_accent_folders() {
        for (filter, name) in [
            ("color", "Apps-blue"),
            ("mono", "Apps-blue-mono"),
            ("fuze", "Apps-blue-fuze"),
        ] {
            let mut theme = serde_json::json!({
                "icons": { "name": "Apps" }, "font": { "size": 17, "lengths_at": 13, "scale": {} },
                "island": { "height": 34 }, "accents": { "blue": { "icons": "Apps-blue" } }
            });
            palettes(
                &mut theme,
                &serde_json::json!({ "accent": "blue", "app_icons": filter }),
            );
            assert_eq!(theme["icons"]["name"], name);
        }
    }

    #[test]
    fn the_shell_gets_every_color_in_qt_order() {
        let mut theme = serde_json::json!({
            "color": { "island": "#11223344", "text": "#AABBCC" },
            "brand": { "paper": "#ffffff" }, "font": { "ui": "Inter" }, "list": ["#000000"]
        });
        to_qt(&mut theme).unwrap();
        assert_eq!(
            theme,
            serde_json::json!({
                "color": { "island": "#44112233", "text": "#ffaabbcc" },
                "brand": { "paper": "#ffffffff" }, "font": { "ui": "Inter" }, "list": ["#ff000000"]
            })
        );
        for broken in ["#12", "#zzzzzz", "#1122334455"] {
            assert!(to_qt(&mut serde_json::json!({ "color": { "island": broken } })).is_err());
        }
        let document: toml_edit::DocumentMut = include_str!("../../themes/fuze/theme.toml")
            .parse()
            .unwrap();
        to_qt(&mut crate::config::table_to_json(document.as_table())).unwrap();
    }

    #[test]
    fn every_shipped_accent_keeps_both_modes_readable() {
        let parse = |source: &str| {
            let document: toml_edit::DocumentMut = source.parse().unwrap();
            crate::config::table_to_json(document.as_table())
        };
        let theme = parse(include_str!("../../themes/fuze/theme.toml"));
        let rules = parse(include_str!("../../themes/contrast.toml"));
        for name in theme["accents"].as_object().unwrap().keys() {
            let mut selected = theme.clone();
            accent(&mut selected, name);
            let problems =
                crate::contrast::check_theme(&selected, rules["pair"].as_array().unwrap());
            assert!(problems.is_empty(), "{name}: {problems:?}");
            assert_eq!(
                selected["color"]["dark"]["surface"],
                theme["color"]["dark"]["surface"]
            );
            if name == "slate" {
                assert_eq!(selected["color"], theme["color"]);
            }
        }
    }

    // gsettings refuses any other accent-color, and `fuze appearance` stops there: GTK apps then
    // keep GNOME's blue and Adwaita's folders.
    #[test]
    fn every_shipped_accent_gives_gnome_one_of_its_accents() {
        let document: toml_edit::DocumentMut = include_str!("../../themes/fuze/theme.toml")
            .parse()
            .unwrap();
        let theme = crate::config::table_to_json(document.as_table());
        let gnome = [
            "blue", "teal", "green", "yellow", "orange", "red", "pink", "purple", "slate",
        ];
        for name in theme["accents"].as_object().unwrap().keys() {
            let mut selected = theme.clone();
            accent(&mut selected, name);
            let chosen = selected["gnome"]["accent"].as_str().unwrap_or_default();
            assert!(gnome.contains(&chosen), "{name}: {chosen:?}");
        }
    }
}
