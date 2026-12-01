//! The desktop's glyphs (shell/Commons/glyphs.js, ADR 0028), read once for the terminal's icon
//! font and Settings, which draw them as the shell does.

/// A glyph of glyphs.js: `d` stroked, `f` filled, `dim` stroked faintly, all in a `vb` by `vb` box.
#[derive(Debug, Default, PartialEq)]
pub struct Glyph {
    pub name: String,
    pub d: String,
    pub f: String,
    pub dim: String,
    pub vb: f64,
    pub stroke: Option<f64>,
}

impl Glyph {
    /// Its stroke width in its own box: its weight, or the theme's (`theme.icon.stroke`), is set in
    /// a 24-unit box, so the line grows with the icon and keeps Phosphor Bold's proportions.
    pub fn line(&self, stroke: f64) -> f64 {
        self.stroke.unwrap_or(stroke) * self.vb / 24.0
    }
}

/// Every glyph of glyphs.js, read from its one-line entries: `"name": { d: "…", f: "…", vb: 18 },`.
pub fn parse(source: &str) -> Vec<Glyph> {
    let field = |line: &str, key: &str| {
        let start = line.find(&format!("{key}: \""))? + key.len() + 3;
        let end = start + line[start..].find('"')?;
        Some(line[start..end].to_owned())
    };
    let mut glyphs: Vec<Glyph> = source
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let name = line.strip_prefix('"')?.split('"').next()?.to_owned();
            let number = |key: &str| {
                line.split(&format!("{key}: "))
                    .nth(1)?
                    .split([' ', ',', '}'])
                    .next()?
                    .parse::<f64>()
                    .ok()
            };
            Some(Glyph {
                vb: number("vb")?,
                stroke: number("stroke"),
                d: field(line, "d").unwrap_or_default(),
                f: field(line, "f").unwrap_or_default(),
                dim: field(line, "dim").unwrap_or_default(),
                name,
            })
        })
        .collect();
    // A name given twice: the last one counts, as in a JavaScript object.
    let mut seen = std::collections::HashSet::new();
    glyphs.reverse();
    glyphs.retain(|glyph| seen.insert(glyph.name.clone()));
    glyphs.reverse();
    glyphs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_path_and_keeps_the_last_of_a_name() {
        let glyphs = parse(
            r#"
const glyphs = {
  "wifi": { d: "M1 1 L2 2", vb: 18 },
  "dot": { dim: "M3 3", d: "M0 0", f: "M1 1 a1 1 0 1 0 2 0 Z", vb: 18 },
  "wifi": { f: "M12 0Z", stroke: 1.5, vb: 24 },
}"#,
        );
        assert_eq!(
            glyphs,
            [
                Glyph {
                    name: "dot".into(),
                    d: "M0 0".into(),
                    f: "M1 1 a1 1 0 1 0 2 0 Z".into(),
                    dim: "M3 3".into(),
                    vb: 18.0,
                    stroke: None,
                },
                Glyph {
                    name: "wifi".into(),
                    f: "M12 0Z".into(),
                    vb: 24.0,
                    stroke: Some(1.5),
                    ..Glyph::default()
                },
            ]
        );
    }

    #[test]
    fn the_line_follows_the_theme_unless_the_glyph_sets_its_own() {
        let bold = Glyph {
            vb: 256.0,
            ..Glyph::default()
        };
        assert_eq!(bold.line(2.25), 24.0);
        assert_eq!(bold.line(3.0), 32.0);
        let regular = Glyph {
            stroke: Some(1.5),
            ..bold
        };
        assert_eq!(regular.line(3.0), 16.0);
    }
}
