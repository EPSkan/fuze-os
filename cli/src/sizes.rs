//! The theme's sizes as consumers read them, worked out from the one text size the user sets
//! (`font.size`): every text style (`font.px`), and the lengths drawn around text (the bar, its
//! icons, its sliders), so a larger text makes a larger bar rather than text that no longer fits.

use serde_json::{Map, Value as Json};

/// The lengths drawn around text, as [table, key] in the theme: they grow with the text from
/// `font.lengths_at`, the size they were drawn for.
const TEXT_LENGTHS: &[[&str; 2]] = &[
    ["island", "height"],
    ["island", "hover_margin"],
    ["island", "padding"],
    ["island", "gap"],
    ["island", "row_height"],
    ["island", "notification_width"],
    ["island", "line_width"],
    ["island", "search_width"],
    ["island", "artwork"],
    ["island", "media_artwork"],
    ["island", "panel_width"],
    ["icon", "size"],
    ["icon", "small"],
    ["icon", "medium"],
    ["icon", "settings"],
    ["icon", "large"],
    ["slider", "height"],
    ["workspaces", "padding"],
    ["workspaces", "width"],
    ["workspaces", "active_width"],
    ["workspaces", "height"],
    ["toggle", "width"],
    ["toggle", "height"],
    ["toggle", "padding"],
];

pub fn resolve(theme: &mut Json) {
    let font = &theme["font"];
    let Some(size) = font["size"].as_f64() else {
        return;
    };
    let mut px = Map::new();
    for (name, share) in font["scale"].as_object().into_iter().flatten() {
        if let Some(share) = share.as_f64() {
            px.insert(name.clone(), Json::from((size * share).round()));
        }
    }
    if let Some(share) = font["mono_scale"].as_f64() {
        px.insert("mono".into(), Json::from((size * share).round()));
    }
    let ratio = font["lengths_at"].as_f64().map_or(1.0, |at| size / at);
    theme["font"]["px"] = Json::Object(px);
    if (ratio - 1.0).abs() < 1e-9 {
        return;
    }
    for [table, key] in TEXT_LENGTHS {
        if let Some(length) = theme[table][key].as_f64() {
            theme[table][key] = Json::from((length * ratio).round());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_bar_grows_with_the_text() {
        let theme = |size: f64| {
            json!({
                "font": { "size": size, "lengths_at": 13, "scale": { "body": 1.0 } },
                "island": { "height": 34, "padding": 14, "launcher_rows": 8, "osd_hold": 1500 },
                "icon": { "size": 16, "stroke": 1.8 },
            })
        };
        let mut at = theme(13.0);
        resolve(&mut at);
        assert_eq!(at["island"]["height"], json!(34));
        let mut larger = theme(17.0);
        resolve(&mut larger);
        assert_eq!(larger["font"]["px"]["body"], json!(17.0));
        assert_eq!(larger["island"]["height"], json!(44.0));
        assert_eq!(larger["island"]["padding"], json!(18.0));
        assert_eq!(larger["icon"]["size"], json!(21.0));
        // Counts, durations and strokes are not lengths.
        assert_eq!(larger["island"]["launcher_rows"], json!(8));
        assert_eq!(larger["island"]["osd_hold"], json!(1500));
        assert_eq!(larger["icon"]["stroke"], json!(1.8));
    }
}
