//! Theme rules a designer must not be able to break by accident: colors stay strictly neutral
//! (duotone), and every text or shape keeps a readable contrast on what it sits on (WCAG 2.2).

use crate::{i18n::tr, tr as trf};
use serde_json::Value as Json;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    r: f64,
    g: f64,
    b: f64,
    a: f64,
}

impl Rgba {
    /// Red, green, blue and alpha, from 0 to 255.
    pub fn bytes(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a].map(|v| (v * 255.0).round() as u8)
    }
}

pub fn parse(hex: &str) -> Option<Rgba> {
    let digits = hex.strip_prefix('#')?;
    if !matches!(digits.len(), 6 | 8) || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |i: usize| {
        u8::from_str_radix(&digits[i..i + 2], 16)
            .ok()
            .map(|v| f64::from(v) / 255.0)
    };
    Some(Rgba {
        r: channel(0)?,
        g: channel(2)?,
        b: channel(4)?,
        a: if digits.len() == 8 { channel(6)? } else { 1.0 },
    })
}

const BLACK: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};
const WHITE: Rgba = Rgba {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};

fn over(top: Rgba, below: Rgba) -> Rgba {
    let mix = |t: f64, b: f64| t * top.a + b * (1.0 - top.a);
    Rgba {
        r: mix(top.r, below.r),
        g: mix(top.g, below.g),
        b: mix(top.b, below.b),
        a: 1.0,
    }
}

fn luminance(color: Rgba) -> f64 {
    let linear = |c: f64| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

fn ratio(a: Rgba, b: Rgba) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Contrast of `text` on `surface`. A translucent surface is judged over the worst of black and
/// white, since what shows through it (a wallpaper, a window) is unknown.
pub fn contrast(text: Rgba, surface: Rgba) -> f64 {
    [BLACK, WHITE]
        .into_iter()
        .map(|below| {
            let surface = over(surface, below);
            ratio(over(text, surface), surface)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Every rule broken by one palette (a table of token -> "#rrggbb[aa]"), as readable sentences.
pub fn check(palette: &Json, pairs: &[Json]) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(tokens) = palette.as_object() else {
        return vec![tr("the palette is not a table")];
    };
    for (name, value) in tokens {
        match value.as_str().and_then(parse) {
            None => problems.push(trf!("{name}: not a #rrggbb or #rrggbbaa color", name)),
            Some(c)
                if !matches!(
                    name.as_str(),
                    "accent"
                        | "control_close"
                        | "control_minimize"
                        | "control_maximize"
                        | "installer_accent"
                        | "caption_close"
                ) && (c.r != c.g || c.g != c.b) =>
            {
                problems.push(trf!(
                    "{name}: not neutral, the three channels must be equal",
                    name
                ))
            }
            Some(_) => {}
        }
    }
    for pair in pairs {
        let field = |key: &str| pair.get(key).and_then(Json::as_str).unwrap_or_default();
        let (text, surface) = (field("text"), field("on"));
        let minimum = pair
            .get("min")
            .and_then(Json::as_f64)
            .unwrap_or(f64::INFINITY);
        let color = |name: &str| tokens.get(name).and_then(Json::as_str).and_then(parse);
        match (color(text), color(surface)) {
            (Some(t), Some(s)) => {
                let measured = contrast(t, s);
                if measured < minimum {
                    problems.push(trf!(
                        "{text} on {surface}: {measured}:1, needs {minimum}:1",
                        text = text,
                        surface = surface,
                        measured = format!("{:.2}", measured),
                        minimum = minimum
                    ));
                }
            }
            _ => problems.push(trf!(
                "{text} on {surface}: token missing from the palette",
                text,
                surface
            )),
        }
    }
    problems
}

/// Every rule a theme breaks, in each of its dark and light palettes.
pub fn check_theme(theme: &Json, pairs: &[Json]) -> Vec<String> {
    let mut problems = Vec::new();
    if let Some(presets) = theme.get("accents").and_then(Json::as_object) {
        for name in presets.keys() {
            let mut selected = theme.clone();
            crate::theme::accent(&mut selected, name);
            selected.as_object_mut().unwrap().remove("accents");
            problems.extend(
                check_theme(&selected, pairs)
                    .into_iter()
                    .map(|p| format!("{name}: {p}")),
            );
        }
    }
    problems.extend(
        ["dark", "light"]
            .into_iter()
            .flat_map(|mode| match theme.pointer(&format!("/color/{mode}")) {
                Some(palette) => check(palette, pairs)
                    .into_iter()
                    .map(|problem| format!("{mode}: {problem}"))
                    .collect(),
                None => vec![trf!("{mode}: no [color.{mode}] palette", mode)],
            })
            .collect::<Vec<_>>(),
    );
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_accent_and_window_button_fills_may_have_a_hue() {
        assert!(check(&json!({"accent": "#92b4ff", "control_close": "#ff5f57", "control_minimize": "#febc2e", "control_maximize": "#28c840"}), &[]).is_empty());
        assert!(check(&json!({"installer_accent": "#9aa9dc"}), &[]).is_empty());
        assert_eq!(check(&json!({"surface": "#ff5f57"}), &[]).len(), 1);
    }

    #[test]
    fn matches_known_wcag_ratios() {
        let black = parse("#000000").unwrap();
        let white = parse("#ffffff").unwrap();
        assert!((contrast(white, black) - 21.0).abs() < 0.01);
        assert!((contrast(parse("#777777").unwrap(), white) - 4.48).abs() < 0.01);
    }

    #[test]
    fn translucency_is_judged_at_its_worst() {
        let text = parse("#dcdcdc").unwrap();
        let opaque = contrast(text, parse("#1a1a1a").unwrap());
        let see_through = contrast(text, parse("#1a1a1a59").unwrap());
        assert!(opaque > 10.0);
        assert!(see_through < 3.0, "{see_through}");
    }

    #[test]
    fn reports_hue_low_contrast_and_missing_tokens() {
        let palette = json!({ "island": "#000000", "text": "#1a1a1a", "card": "#d0bcff" });
        let pairs = [
            json!({ "text": "text", "on": "island", "min": 4.5 }),
            json!({ "text": "nope", "on": "island", "min": 3 }),
        ];
        let problems = check(&palette, &pairs);
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems.iter().any(|p| p.starts_with("card: not neutral")));
        assert!(problems.iter().any(|p| p.starts_with("text on island")));
        assert!(problems.iter().any(|p| p.contains("token missing")));
    }

    #[test]
    fn rejects_malformed_colors() {
        assert_eq!(parse("#12345"), None);
        assert_eq!(parse("123456"), None);
        assert_eq!(parse("#gg0000"), None);
    }
}
