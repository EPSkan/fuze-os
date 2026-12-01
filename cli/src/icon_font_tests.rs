use super::*;
use fuze::glyphs::parse;

const SOURCE: &str = r#"const glyphs = {
  "folder": { d: "M2.25 8.75 L15.75 8.75", vb: 18 },
  "dot": { f: "M5 5 L13 5 L13 13 L5 13 Z", vb: 18 },
}"#;

#[test]
fn every_glyph_gets_a_character_and_an_outline() {
    let glyphs = parse(SOURCE);
    assert_eq!(glyphs.len(), 2);
    let font = build(&glyphs, 1.8).unwrap();
    assert_eq!(
        font.map,
        vec![
            ("folder".to_owned(), '\u{10F000}'),
            ("dot".to_owned(), '\u{10F001}')
        ]
    );
    let face = ttf_parser::Face::parse(&font.data, 0).unwrap();
    assert_eq!(face.number_of_glyphs(), 3);
    let family = face
        .names()
        .into_iter()
        .find(|n| n.name_id == ttf_parser::name_id::FAMILY);
    assert_eq!(family.unwrap().to_string().as_deref(), Some(FAMILY));
    for (_, character) in &font.map {
        let glyph = face.glyph_index(*character).unwrap();
        assert_eq!(face.glyph_hor_advance(glyph), Some(600));
        let bounds = face.glyph_bounding_box(glyph).unwrap();
        // Within two cells across, within the line up and down.
        assert!(bounds.x_min >= 0 && bounds.x_max <= 1200, "{bounds:?}");
        assert!(
            i32::from(bounds.y_min) >= -DESCENT && i32::from(bounds.y_max) <= ASCENT,
            "{bounds:?}"
        );
    }
}

#[test]
fn a_stroke_becomes_an_outline_as_thick_as_the_theme_says() {
    let font = build(&parse(SOURCE)[..1], 1.8).unwrap();
    let face = ttf_parser::Face::parse(&font.data, 0).unwrap();
    let bounds = face
        .glyph_bounding_box(face.glyph_index('\u{10F000}').unwrap())
        .unwrap();
    // A horizontal line 1.35 units thick in an 18-unit box, at 840 units for the box.
    let thickness = f64::from(bounds.y_max - bounds.y_min);
    assert!(
        (thickness - 1.8 * 18.0 / 24.0 * SIZE / 18.0).abs() < 2.0,
        "{thickness}"
    );
}

#[test]
fn the_shipped_glyphs_all_build() {
    let source = include_str!("../../shell/Commons/glyphs.js");
    let glyphs = parse(source);
    assert!(glyphs.len() > 40);
    build(&glyphs, 1.8).unwrap();
}

#[test]
fn regular_glyphs_keep_their_weight_in_the_font() {
    let glyphs = parse(&SOURCE.replace("vb: 18", "vb: 18, stroke: 1.5"));
    let font = build(&glyphs, 2.25).unwrap();
    let face = ttf_parser::Face::parse(&font.data, 0).unwrap();
    let bounds = face
        .glyph_bounding_box(face.glyph_index('\u{10F000}').unwrap())
        .unwrap();
    assert!((f64::from(bounds.y_max - bounds.y_min) - 1.5 / 24.0 * SIZE).abs() < 2.0);
}
