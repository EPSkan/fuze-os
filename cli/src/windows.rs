use fuze::{i18n::tr, tr as trf};
use serde_json::Value;
use std::process::Command;

fn number(theme: &Value, key: &str) -> Result<f64, String> {
    fuze::json_f64(theme, &format!("/window/{key}"))
}

pub fn stylesheet(theme: &Value, mode: Option<&str>) -> Result<String, String> {
    let style = theme.pointer("/window/decoration").and_then(Value::as_str);
    if !matches!(style, Some("hyprland" | "macos" | "windows11")) {
        return Err(tr("invalid theme.window.decoration"));
    }
    let (selector, group, foreground) = if mode.is_none() {
        (
            "windowcontrols > button",
            "windowcontrols",
            "var(--window-fg-color)",
        )
    } else {
        (
            "headerbar.titlebar:not(.selection-mode) button.titlebutton:not(.appmenu)",
            "headerbar.titlebar:not(.selection-mode)",
            "@window_fg_color",
        )
    };
    if style == Some("hyprland") {
        let button = number(theme, "close_button_size")?;
        let size = number(theme, "close_icon_size")?;
        let circle = number(theme, "close_circle_padding")?;
        let padding = number(theme, "headerbar_padding")?;
        let [rest, hover, pressed] =
            ["close_fill", "close_fill_hover", "close_fill_pressed"].map(|key| number(theme, key));
        let (rest, hover, pressed) = (rest?, hover?, pressed?);
        let icon_size = if mode.is_none() {
            format!("-gtk-icon-size: {size}px;")
        } else {
            String::new()
        };
        // The previous user provider remains underneath the live stylesheet in running GTK apps:
        // every property another style sets is set again.
        return Ok(format!(
            "{selector} {{ background: none; border: none; box-shadow: none; color: {foreground}; min-width: {button}px; min-height: {button}px; margin: 0; padding: {padding}px; }}\n\
{selector} > image {{ background-color: alpha(currentColor, {rest}); border-radius: 100%; padding: {circle}px; box-shadow: none; color: inherit; opacity: 1; {icon_size} -gtk-icon-source: -gtk-icontheme('window-close-symbolic'); }}\n\
{selector}:hover > image {{ background-color: alpha(currentColor, {hover}); }}\n\
{selector}:active > image {{ background-color: alpha(currentColor, {pressed}); }}\n"
        ));
    }
    let style = style.unwrap();
    let caption = style == "windows11";
    let width = number(
        theme,
        if caption {
            "caption_button_width"
        } else {
            "titlebar_button_size"
        },
    )?;
    let height = number(
        theme,
        if caption {
            "caption_button_height"
        } else {
            "titlebar_button_size"
        },
    )?;
    let gap = if caption {
        0.0
    } else {
        number(theme, "titlebar_button_gap")?
    };
    let padding = number(theme, "headerbar_padding")?;
    let inset = if caption {
        0.0
    } else {
        number(theme, "titlebar_padding")?
    };
    let image_size = if mode.is_none() {
        "-gtk-icon-size: 0;"
    } else {
        ""
    };
    let mut css = format!(
        "{selector} {{ min-width: {width}px; min-height: {height}px; padding: 0; margin: 0 {gap}px 0 0; border: none; border-radius: 0; background: none; background-repeat: no-repeat; background-position: center; background-size: {width}px {height}px; box-shadow: none; color: transparent; opacity: 1; }}\n\
{selector}:last-child {{ margin-right: 0; }}\n\
{selector} > image {{ {image_size} -gtk-icon-source: none; min-width: 0; min-height: 0; padding: 0; margin: 0; background: none; opacity: 0; }}\n"
    );
    if mode.is_none() {
        css.push_str(&format!("windowcontrols {{ border-spacing: 0; opacity: 1; }}\nwindowcontrols.start {{ margin-left: {}px; }}\nwindowcontrols.end {{ margin-right: {}px; }}\n", inset - padding, inset - padding));
    }
    if caption {
        css.push_str(&format!(
            "{selector} {{ margin-top: -{padding}px; margin-bottom: {padding}px; }}\n"
        ));
    }
    for palette_mode in ["dark", "light"] {
        if mode.is_some_and(|value| value != palette_mode) {
            continue;
        }
        if mode.is_none() {
            css.push_str(&format!(
                "@media (prefers-color-scheme: {palette_mode}) {{\n"
            ));
        }
        for (name, svg) in drawings(theme, palette_mode)? {
            let action_state = name.strip_prefix(&format!("{style}-")).unwrap();
            let (action, state) = action_state.rsplit_once('-').unwrap();
            let (window, action) = if action == "restore" {
                ("window.maximized ", "maximize")
            } else {
                ("", action)
            };
            let target = match state {
                "rest" => format!("{window}{selector}.{action}"),
                "inactive" => format!("{window}{selector}.{action}:backdrop"),
                _ if !caption => format!(
                    "{window}{group}:hover > button.{action}, {window}{selector}.{action}:hover, {window}{selector}.{action}:focus"
                ),
                _ => {
                    format!("{window}{selector}.{action}:hover, {window}{selector}.{action}:focus")
                }
            };
            let image = if mode.is_some() {
                format!("window-{name}.svg")
            } else {
                format!(
                    "data:image/svg+xml,{}",
                    svg.replace('#', "%23")
                        .replace(' ', "%20")
                        .replace('<', "%3C")
                        .replace('>', "%3E")
                )
            };
            css.push_str(&format!(
                "{target} {{ background-image: url(\"{image}\"); }}\n"
            ));
        }
        if mode.is_none() {
            css.push_str("}\n");
        }
    }
    Ok(css)
}

// GTK and the compositor use these same drawings, without substituting font glyphs.
pub fn drawings(theme: &Value, mode: &str) -> Result<Vec<(String, String)>, String> {
    let style = theme
        .pointer("/window/decoration")
        .and_then(Value::as_str)
        .unwrap_or("hyprland");
    if style == "hyprland" {
        return Ok(Vec::new());
    }
    let caption = style == "windows11";
    let colored = theme
        .pointer("/window/control_style")
        .and_then(Value::as_str)
        == Some("colored");
    let color = |name: &str| -> Result<String, String> {
        let value = fuze::json_str(theme, &format!("/color/{mode}/{name}"))?;
        crate::appearance::css_color(value)
    };
    let width = number(
        theme,
        if caption {
            "caption_button_width"
        } else {
            "titlebar_button_size"
        },
    )?;
    let height = number(
        theme,
        if caption {
            "caption_button_height"
        } else {
            "titlebar_button_size"
        },
    )?;
    let icon = number(
        theme,
        if caption {
            "caption_icon_size"
        } else {
            "control_icon_size"
        },
    )?;
    let stroke = number(theme, "control_stroke")?;
    let outline = number(theme, "control_outline_width")?;
    let mut drawings = Vec::new();
    for action in ["close", "minimize", "maximize", "restore"] {
        for state in ["rest", "inactive", "hover"] {
            let hover = state == "hover";
            let inactive = state == "inactive";
            let mut ink = color(if inactive { "text_dim" } else { "text" })?;
            let plate = if caption {
                if hover {
                    if action == "close" {
                        ink = color("caption_close_ink")?;
                    }
                    format!(
                        "<rect width='{width}' height='{height}' fill='{}'/>",
                        color(if action == "close" {
                            "caption_close"
                        } else {
                            "card"
                        })?
                    )
                } else {
                    String::new()
                }
            } else {
                let fill = if inactive {
                    color("text_dim")?
                } else if colored {
                    color(if action == "restore" {
                        "control_maximize"
                    } else {
                        match action {
                            "close" => "control_close",
                            "minimize" => "control_minimize",
                            _ => "control_maximize",
                        }
                    })?
                } else {
                    color("text")?
                };
                ink = color(if colored { "control_ink" } else { "surface" })?;
                let edge = color("control_outline")?;
                let center = width / 2.0;
                let radius = (width - outline) / 2.0;
                format!(
                    "<circle cx='{center}' cy='{center}' r='{radius}' fill='{fill}' stroke='{edge}' stroke-width='{outline}'/>"
                )
            };
            let symbol = if !caption && !hover {
                String::new()
            } else {
                let shape = match (caption, action) {
                    (_, "close") => "<path d='M1 1 9 9 M9 1 1 9'/>",
                    (_, "minimize") => "<path d='M0 5 H10'/>",
                    (true, "maximize") => "<rect x='0.5' y='0.5' width='9' height='9' rx='0.5'/>",
                    (true, _) => "<path d='M3 0.5 H9.5 V7 M0.5 3 H7 V9.5 H0.5 Z'/>",
                    (false, "maximize") => {
                        "<path d='M0 0 H6 L0 6 Z M10 10 H4 L10 4 Z' stroke='none' fill='currentColor'/>"
                    }
                    (false, _) => {
                        "<path d='M4 4 H0 L4 0 Z M6 6 H10 L6 10 Z' stroke='none' fill='currentColor'/>"
                    }
                };
                let x = (width - icon) / 2.0;
                let y = (height - icon) / 2.0;
                let scale = icon / 10.0;
                let line = stroke / scale;
                format!(
                    "<g transform='translate({x} {y}) scale({scale})' fill='none' color='{ink}' stroke='{ink}' stroke-width='{line}' stroke-linecap='round' stroke-linejoin='round'>{shape}</g>"
                )
            };
            drawings.push((format!("{style}-{action}-{state}"), format!("<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{height}' viewBox='0 0 {width} {height}'>{plate}{symbol}</svg>")));
        }
    }
    Ok(drawings)
}

pub fn apply(all: &Value) -> Result<(), String> {
    let layout = match all
        .pointer("/theme/window/decoration")
        .and_then(Value::as_str)
    {
        Some("macos") => "close,minimize,maximize:",
        Some("hyprland") => ":close",
        Some("windows11") => ":minimize,maximize,close",
        _ => return Err(tr("invalid theme.window.decoration")),
    };
    let status = Command::new("gsettings")
        .args([
            "set",
            "org.gnome.desktop.wm.preferences",
            "button-layout",
            layout,
        ])
        .status()
        .map_err(|error| format!("gsettings: {error}"))?;
    if !status.success() {
        return Err(trf!(
            "gsettings refused {key} = {value}",
            key = "button-layout",
            value = layout
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn theme(style: &str) -> Value {
        let dir = tempfile::tempdir().unwrap();
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        std::os::unix::fs::symlink(repo.join("themes"), dir.path().join("themes")).unwrap();
        std::os::unix::fs::symlink(
            repo.join("rootfs/usr/share/fuze/config"),
            dir.path().join("config"),
        )
        .unwrap();
        let store = crate::config::Store::new(dir.path().to_path_buf(), dir.path().join("user"));
        let mut theme = store.get("theme").unwrap();
        theme["window"]["decoration"] = style.into();
        theme["window"]["control_style"] = "colored".into();
        theme
    }
    // The default style clears the other styles' drawings and draws libadwaita's close button, a
    // tinted circle, so apps that keep their own theme (Flatpaks) read the same.
    #[test]
    fn classic_clears_both_previous_drawings() {
        for mode in [None, Some("dark"), Some("light")] {
            let css = stylesheet(&theme("hyprland"), mode).unwrap();
            assert!(css.contains("background: none; border: none; box-shadow: none;"));
            assert!(css.contains(
                "> image { background-color: alpha(currentColor, 0.1); border-radius: 100%;"
            ));
            assert!(
                css.contains(":hover > image { background-color: alpha(currentColor, 0.15); }")
            );
            assert!(css.contains("min-width: 24px; min-height: 24px;"));
            assert!(!css.contains("url("));
        }
    }
    #[test]
    fn drawings_distinguish_hover_inactive_and_restore_without_fonts() {
        for style in ["macos", "windows11"] {
            for mode in ["dark", "light"] {
                let images = drawings(&theme(style), mode).unwrap();
                let image = |name: &str| {
                    &images
                        .iter()
                        .find(|(key, _)| key == &format!("{style}-{name}"))
                        .unwrap()
                        .1
                };
                assert!(!images.iter().any(|(_, svg)| svg.contains("<text")));
                assert_ne!(image("maximize-hover"), image("restore-hover"));
                assert_ne!(image("close-rest"), image("close-hover"));
                assert_ne!(image("close-rest"), image("close-inactive"));
                if style == "macos" {
                    assert!(!image("close-rest").contains("<path"));
                    assert!(image("close-hover").contains("<path"));
                } else {
                    assert!(!image("close-rest").contains("<rect"));
                    assert!(image("close-hover").contains("#c42b1c"));
                    assert!(image("close-hover").contains("#ffffff"));
                }
            }
        }
    }
}
