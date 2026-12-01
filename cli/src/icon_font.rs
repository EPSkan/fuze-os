//! The desktop's icons for the terminal (ADR 0019): every glyph of shell/Commons/glyphs.js, the
//! Phosphor set the shell and Settings draw, in a font of our own, so a prompt shows the same icons
//! as the rest of the system instead of the Nerd Font's. Strokes are turned into filled outlines,
//! so they keep the theme's stroke weight at any size.
//!
//! Each icon is drawn a little larger than a letter and reaches into the next cell: the prompt
//! always puts a space after one, and Ghostty lets a symbol use two cells when the second is
//! empty. Inside that room it is drawn as designed, never shrunk.

use fuze::glyphs::Glyph;
use fuze::i18n::tr;
use kurbo::{BezPath, Cap, Join, PathEl, Point, Stroke, StrokeOpts};

/// The first code point (supplementary private use B): one per glyph, in glyphs.js order.
pub const FIRST: u32 = 0x10F000;
pub const FAMILY: &str = "Fuze Icons";

// JetBrains Mono's metrics, so the terminal sizes these glyphs with its text.
const EM: i32 = 1000;
const ADVANCE: i32 = 600;
const ASCENT: i32 = 1020;
const DESCENT: i32 = 300;
// An icon's square, in font units, and where its middle sits: on the middle of a capital.
const SIZE: f64 = 840.0;
const MIDDLE_Y: f64 = 365.0;
const LEFT: f64 = 30.0;
// How closely curves are followed, in font units.
const TOLERANCE: f64 = 0.5;

pub struct Font {
    pub data: Vec<u8>,
    /// Each glyph's name and the character that shows it, in order.
    pub map: Vec<(String, char)>,
}

/// The font of `glyphs`, strokes `stroke` wide in the 24-unit space the shell's icons use.
pub fn build(glyphs: &[Glyph], stroke: f64) -> Result<Font, String> {
    let mut outlines = Vec::new();
    let mut map = Vec::new();
    for (index, glyph) in glyphs.iter().enumerate() {
        let scale = SIZE / glyph.vb;
        let mut path = BezPath::new();
        if !glyph.d.is_empty() {
            let lines = BezPath::from_svg(&glyph.d).map_err(|e| format!("{}: {e}", glyph.name))?;
            let style = Stroke::new(glyph.line(stroke))
                .with_caps(Cap::Round)
                .with_join(Join::Round);
            path.extend(kurbo::stroke(
                lines,
                &style,
                &StrokeOpts::default(),
                TOLERANCE / scale,
            ));
        }
        if !glyph.f.is_empty() {
            path.extend(BezPath::from_svg(&glyph.f).map_err(|e| format!("{}: {e}", glyph.name))?);
        }
        // From the SVG box (y down) to the font's (y up), centred on a capital's middle.
        let place = |p: Point| {
            (
                (LEFT + p.x * scale).round() as i32,
                (MIDDLE_Y + SIZE / 2.0 - p.y * scale).round() as i32,
            )
        };
        outlines.push(contours(&path, place));
        let code = FIRST + index as u32;
        if code > FIRST + 0xFF {
            return Err(tr(
                "more glyphs than the 256 code points the terminal gives the font",
            ));
        }
        map.push((
            glyph.name.clone(),
            char::from_u32(code).ok_or(tr("code point out of range"))?,
        ));
    }
    Ok(Font {
        data: font(&outlines),
        map,
    })
}

// TrueType contours: points with an on-curve flag, cubics turned into quadratics.
type Contour = Vec<(i32, i32, bool)>;

fn contours(path: &BezPath, place: impl Fn(Point) -> (i32, i32)) -> Vec<Contour> {
    let mut out: Vec<Contour> = Vec::new();
    let mut current: Contour = Vec::new();
    let mut last = Point::ZERO;
    let close = |current: &mut Contour, out: &mut Vec<Contour>| {
        // A contour closes by itself: a last point on the first one is redundant.
        if current.len() > 1 && current.first() == current.last() {
            current.pop();
        }
        if current.len() > 2 {
            out.push(std::mem::take(current));
        }
        current.clear();
    };
    for element in path.elements() {
        match *element {
            PathEl::MoveTo(p) => {
                close(&mut current, &mut out);
                let (x, y) = place(p);
                current.push((x, y, true));
                last = p;
            }
            PathEl::LineTo(p) => {
                let (x, y) = place(p);
                current.push((x, y, true));
                last = p;
            }
            PathEl::QuadTo(c, p) => {
                let (cx, cy) = place(c);
                let (x, y) = place(p);
                current.push((cx, cy, false));
                current.push((x, y, true));
                last = p;
            }
            PathEl::CurveTo(c1, c2, p) => {
                let cubic = kurbo::CubicBez::new(last, c1, c2, p);
                for (_, _, quad) in cubic.to_quads(TOLERANCE / 4.0) {
                    let (cx, cy) = place(quad.p1);
                    let (x, y) = place(quad.p2);
                    current.push((cx, cy, false));
                    current.push((x, y, true));
                }
                last = p;
            }
            PathEl::ClosePath => close(&mut current, &mut out),
        }
    }
    close(&mut current, &mut out);
    out
}

// A TrueType font with an empty .notdef and one glyph per outline.
fn font(glyphs: &[Vec<Contour>]) -> Vec<u8> {
    let count = glyphs.len() as u16 + 1;
    let mut glyf = Vec::new();
    // .notdef is empty: it starts and ends at 0.
    let mut loca = vec![0u32, 0];
    let mut hmtx = Vec::new();
    let (mut max_points, mut max_contours) = (0u16, 0u16);
    let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    put16(&mut hmtx, ADVANCE as u16);
    put16(&mut hmtx, 0);
    for glyph in glyphs {
        let points: Vec<&(i32, i32, bool)> = glyph.iter().flatten().collect();
        let lsb = points.iter().map(|p| p.0).min().unwrap_or(0);
        put16(&mut hmtx, ADVANCE as u16);
        put16(&mut hmtx, lsb as i16 as u16);
        if !points.is_empty() {
            let x0 = points.iter().map(|p| p.0).min().unwrap_or(0);
            let x1 = points.iter().map(|p| p.0).max().unwrap_or(0);
            let y0 = points.iter().map(|p| p.1).min().unwrap_or(0);
            let y1 = points.iter().map(|p| p.1).max().unwrap_or(0);
            bounds = [
                bounds[0].min(x0),
                bounds[1].min(y0),
                bounds[2].max(x1),
                bounds[3].max(y1),
            ];
            put16(&mut glyf, glyph.len() as u16);
            for value in [x0, y0, x1, y1] {
                put16(&mut glyf, value as i16 as u16);
            }
            let mut end = 0usize;
            for contour in glyph {
                end += contour.len();
                put16(&mut glyf, (end - 1) as u16);
            }
            put16(&mut glyf, 0);
            glyf.extend(points.iter().map(|p| u8::from(p.2)));
            let (mut lx, mut ly) = (0, 0);
            for p in &points {
                put16(&mut glyf, (p.0 - lx) as i16 as u16);
                lx = p.0;
            }
            for p in &points {
                put16(&mut glyf, (p.1 - ly) as i16 as u16);
                ly = p.1;
            }
            while glyf.len() % 4 != 0 {
                glyf.push(0);
            }
            max_points = max_points.max(points.len() as u16);
            max_contours = max_contours.max(glyph.len() as u16);
        }
        loca.push(glyf.len() as u32);
    }
    if bounds[0] == i32::MAX {
        bounds = [0, 0, 0, 0];
    }

    let mut head = Vec::new();
    put32(&mut head, 0x0001_0000);
    put32(&mut head, 0x0001_0000);
    put32(&mut head, 0); // checkSumAdjustment, set once the whole font is laid out
    put32(&mut head, 0x5F0F_3CF5);
    put16(&mut head, 0x000B);
    put16(&mut head, EM as u16);
    head.extend([0; 16]); // created, modified
    for value in bounds {
        put16(&mut head, value as i16 as u16);
    }
    put16(&mut head, 0); // macStyle
    put16(&mut head, 8); // lowestRecPPEM
    put16(&mut head, 2); // fontDirectionHint
    put16(&mut head, 1); // indexToLocFormat: long offsets
    put16(&mut head, 0);

    let mut hhea = Vec::new();
    put32(&mut hhea, 0x0001_0000);
    put16(&mut hhea, ASCENT as u16);
    put16(&mut hhea, (-DESCENT) as i16 as u16);
    put16(&mut hhea, 0);
    put16(&mut hhea, ADVANCE as u16);
    put16(&mut hhea, bounds[0] as i16 as u16);
    put16(&mut hhea, (ADVANCE - bounds[2]) as i16 as u16);
    put16(&mut hhea, bounds[2] as i16 as u16);
    put16(&mut hhea, 1); // caretSlopeRise
    hhea.extend([0; 12]); // caretSlopeRun, caretOffset, reserved
    put16(&mut hhea, 0); // metricDataFormat
    put16(&mut hhea, count);

    let mut maxp = Vec::new();
    put32(&mut maxp, 0x0001_0000);
    for value in [
        count,
        max_points,
        max_contours,
        0,
        0,
        2,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ] {
        put16(&mut maxp, value);
    }

    let mut os2 = Vec::new();
    put16(&mut os2, 4);
    for value in [ADVANCE as u16, 400, 5, 0] {
        put16(&mut os2, value);
    }
    os2.extend([0; 20]); // sub and superscript, strikeout
    put16(&mut os2, 0); // sFamilyClass
    os2.extend([2, 0, 5, 9, 0, 0, 0, 0, 0, 0]); // PANOSE: text, monospaced
    os2.extend([0; 16]); // ulUnicodeRange
    os2.extend(*b"MSTR");
    put16(&mut os2, 0x00C0); // REGULAR, USE_TYPO_METRICS
    put16(&mut os2, 0xFFFF);
    put16(&mut os2, 0xFFFF);
    for value in [ASCENT, -DESCENT, 0, ASCENT, DESCENT] {
        put16(&mut os2, value as i16 as u16);
    }
    os2.extend([0; 8]); // ulCodePageRange
    for value in [550, 730, 0, 32, 0] {
        put16(&mut os2, value);
    }

    let mut post = Vec::new();
    put32(&mut post, 0x0003_0000);
    put32(&mut post, 0);
    put16(&mut post, (-100i16) as u16);
    put16(&mut post, 50);
    put32(&mut post, 1); // isFixedPitch
    post.extend([0; 16]);

    let mut cmap = Vec::new();
    put16(&mut cmap, 0);
    put16(&mut cmap, 1);
    put16(&mut cmap, 3);
    put16(&mut cmap, 10);
    put32(&mut cmap, 12);
    put16(&mut cmap, 12);
    put16(&mut cmap, 0);
    put32(&mut cmap, 28);
    put32(&mut cmap, 0);
    put32(&mut cmap, 1);
    put32(&mut cmap, FIRST);
    put32(&mut cmap, FIRST + u32::from(count) - 2);
    put32(&mut cmap, 1);

    let names = [
        (1u16, FAMILY),
        (2, "Regular"),
        (4, FAMILY),
        (6, "FuzeIcons-Regular"),
    ];
    let mut name = Vec::new();
    let mut strings = Vec::new();
    put16(&mut name, 0);
    put16(&mut name, names.len() as u16);
    put16(&mut name, (6 + 12 * names.len()) as u16);
    for (id, value) in names {
        let encoded: Vec<u8> = value.encode_utf16().flat_map(u16::to_be_bytes).collect();
        for field in [3, 1, 0x409, id, encoded.len() as u16, strings.len() as u16] {
            put16(&mut name, field);
        }
        strings.extend(encoded);
    }
    name.extend(strings);

    let mut loca_bytes = Vec::new();
    for offset in loca {
        put32(&mut loca_bytes, offset);
    }

    let tables: [(&[u8; 4], Vec<u8>); 10] = [
        (b"OS/2", os2),
        (b"cmap", cmap),
        (b"glyf", glyf),
        (b"head", head),
        (b"hhea", hhea),
        (b"hmtx", hmtx),
        (b"loca", loca_bytes),
        (b"maxp", maxp),
        (b"name", name),
        (b"post", post),
    ];
    let mut out = Vec::new();
    put32(&mut out, 0x0001_0000);
    let count = tables.len() as u16;
    let power = 1u16 << (15 - count.leading_zeros());
    put16(&mut out, count);
    put16(&mut out, power * 16);
    put16(&mut out, power.trailing_zeros() as u16);
    put16(&mut out, count * 16 - power * 16);
    let mut offset = 12 + 16 * tables.len();
    let mut head_offset = 0;
    for (tag, data) in &tables {
        out.extend(*tag);
        put32(&mut out, checksum(data));
        put32(&mut out, offset as u32);
        put32(&mut out, data.len() as u32);
        if *tag == b"head" {
            head_offset = offset;
        }
        offset += data.len().div_ceil(4) * 4;
    }
    for (_, data) in &tables {
        out.extend(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
    out[head_offset + 8..head_offset + 12].copy_from_slice(&adjustment.to_be_bytes());
    out
}

fn put16(out: &mut Vec<u8>, value: u16) {
    out.extend(value.to_be_bytes());
}

fn put32(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_be_bytes());
}

fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

#[cfg(test)]
#[path = "icon_font_tests.rs"]
mod tests;
