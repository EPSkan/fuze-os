//! `fuze didier`: Didier, drawn in the terminal from his own picture (brand/didier.svg), in
//! half blocks: each character holds two pixels, the upper one in the foreground.

use fuze::i18n::tr;

// Pixels across Didier's 8 × 8 squares: two characters each way, so he reads as a cube.
const STEPS: usize = 16;

struct Square {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: String,
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(tag[start..].split('"').next()?.to_owned())
}

/// The picture's rectangles in drawing order, each with the fill it has or inherits from its group.
fn squares(svg: &str) -> Vec<Square> {
    let mut group = String::new();
    let mut found = Vec::new();
    for tag in svg.split('<').skip(1) {
        if tag.starts_with("g ") {
            group = attribute(tag, "fill").unwrap_or_default();
        } else if tag.starts_with("/g") {
            group.clear();
        } else if tag.starts_with("rect ") {
            let number = |name| {
                attribute(tag, name)
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0.0)
            };
            found.push(Square {
                x: number("x"),
                y: number("y"),
                width: number("width"),
                height: number("height"),
                color: attribute(tag, "fill").unwrap_or_else(|| group.clone()),
            });
        }
    }
    found
}

/// `#rrggbb` as the terminal's 24-bit color parameters.
fn rgb(color: &str) -> String {
    let channel =
        |at: usize| u8::from_str_radix(color.get(at..at + 2).unwrap_or("00"), 16).unwrap_or(0);
    format!("{};{};{}", channel(1), channel(3), channel(5))
}

pub fn draw(svg: &str) -> String {
    let squares = squares(svg);
    let size = squares.first().map_or(1.0, |square| square.width);
    let pixel = |column: usize, row: usize| {
        let (x, y) = (
            (column as f32 + 0.5) * size / STEPS as f32,
            (row as f32 + 0.5) * size / STEPS as f32,
        );
        squares
            .iter()
            .rev()
            .find(|s| (s.x..s.x + s.width).contains(&x) && (s.y..s.y + s.height).contains(&y))
            .map_or_else(String::new, |square| rgb(&square.color))
    };
    let mut out = String::new();
    for row in (0..STEPS).step_by(2) {
        out.push_str("  ");
        for column in 0..STEPS {
            out += &format!(
                "\x1b[38;2;{}m\x1b[48;2;{}m▀",
                pixel(column, row),
                pixel(column, row + 1)
            );
        }
        out.push_str("\x1b[0m\n");
    }
    out
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let svg = std::fs::read_to_string(fuze::i18n::share_path().join("brand/didier.svg"))?;
    print!("{}", draw(&svg));
    let lines = [
        tr("Didier, still stuck alone in the FuzeCorp."),
        tr("Didier is the original, the icon, the cult one!"),
        tr("Didier, obsidian blockling, born in Modded Minecraft season 4."),
        tr("A blockling named Didier has been kidnapped. If you see him, do not act alone."),
    ];
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
    println!("  {}", lines[now.subsec_nanos() as usize % lines.len()]);
    crate::sound::hear(crate::sound::Event::Didier);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_the_eyes_in_lava_on_the_obsidian() {
        let svg = r##"<svg viewBox="0 0 8 8"><rect width="8" height="8" fill="#14101c"/><g fill="#ff8a1e"><rect x="1.5" y="2.8" width="2" height="1.1"/></g></svg>"##;
        let drawn = draw(svg);
        let lines: Vec<&str> = drawn.lines().collect();
        assert_eq!(lines.len(), 8);
        assert!(!lines[0].contains("255;138;30"));
        assert!(lines[3].contains("255;138;30"), "{}", lines[3]);
        assert!(lines[3].contains("20;16;28"));
    }
}
