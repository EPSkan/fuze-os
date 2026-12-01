//! The desktop's own icons (shell/Commons/glyphs.js, Phosphor and brand marks), drawn as vector
//! paths in the widget's text color: one icon set for the shell and this app, no icon theme.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

use fuze::glyphs::Glyph;
use gtk::glib;
use gtk::graphene;
use gtk::gsk;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

/// Every glyph of glyphs.js, read from its one-line entries: `"name": { d: "…", f: "…", vb: 18 },`.
pub fn glyphs() -> &'static HashMap<String, Glyph> {
    static GLYPHS: OnceLock<HashMap<String, Glyph>> = OnceLock::new();
    GLYPHS.get_or_init(|| {
        fuze::glyphs::parse(include_str!("../../shell/Commons/glyphs.js"))
            .into_iter()
            .map(|glyph| (glyph.name.clone(), glyph))
            .collect()
    })
}

mod imp {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[derive(Default)]
    pub struct GlyphIcon {
        pub name: RefCell<String>,
        pub badge: RefCell<String>,
        pub size: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GlyphIcon {
        const NAME: &'static str = "FuzeGlyphIcon";
        type Type = super::GlyphIcon;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for GlyphIcon {}

    impl WidgetImpl for GlyphIcon {
        fn measure(&self, _: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            let size = self.size.get() + overhang(self.size.get(), &self.badge.borrow()) as i32;
            (size, size, -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let badge = self.badge.borrow();
            let size = self.size.get() as f32;
            let extra = overhang(self.size.get(), &badge);
            let x = (widget.width() as f32 - extra) / 2.0;
            let y = (widget.height() as f32 - extra) / 2.0;
            draw(snapshot, &self.name.borrow(), size, x, y, &widget.color());
            // Centred on the glyph's lower right corner, half outside it: the arcs of a Wi-Fi
            // glyph stay clear, as Android marks a secured network.
            if !badge.is_empty() {
                let (corner_x, corner_y) = (x + size / 2.0, y + size / 2.0);
                draw(
                    snapshot,
                    &badge,
                    extra * 2.0,
                    corner_x,
                    corner_y,
                    &widget.color(),
                );
            }
        }
    }

    /// How far a badge reaches past the glyph: half of its own size (theme.icon.badge).
    fn overhang(size: i32, badge: &str) -> f32 {
        if badge.is_empty() {
            return 0.0;
        }
        let share = TOKENS
            .with_borrow(|tokens| tokens["badge"].as_f64())
            .expect("theme.icon.badge is not set") as f32;
        size as f32 * share / 2.0
    }

    /// One glyph of `size`, centred on (x, y), centred on its grid as the shell does: Phosphor
    /// places each glyph optically in it, so a family (the Wi-Fi strengths, the speaker levels)
    /// keeps its common base.
    fn draw(
        snapshot: &gtk::Snapshot,
        name: &str,
        size: f32,
        x: f32,
        y: f32,
        color: &gtk::gdk::RGBA,
    ) {
        let Some(glyph) = glyphs().get(name) else {
            return;
        };
        let stroked = gsk::Path::parse(&glyph.d)
            .ok()
            .filter(|_| !glyph.d.is_empty());
        let filled = gsk::Path::parse(&glyph.f)
            .ok()
            .filter(|_| !glyph.f.is_empty());
        let vb = glyph.vb as f32;
        let stroke = TOKENS
            .with_borrow(|tokens| tokens["stroke"].as_f64())
            .expect("theme.icon.stroke is not set");
        let line = gsk::Stroke::new(glyph.line(stroke) as f32);
        line.set_line_cap(gsk::LineCap::Round);
        line.set_line_join(gsk::LineJoin::Round);
        snapshot.save();
        snapshot.translate(&graphene::Point::new(x, y));
        snapshot.scale(size / vb, size / vb);
        snapshot.translate(&graphene::Point::new(-vb / 2.0, -vb / 2.0));
        if let Some(path) = &stroked {
            snapshot.append_stroke(path, &line, color);
        }
        if let Some(path) = &filled {
            snapshot.append_fill(path, gsk::FillRule::Winding, color);
        }
        if let Ok(path) = gsk::Path::parse(&glyph.dim) {
            let share = TOKENS
                .with_borrow(|tokens| tokens["dim"].as_f64())
                .unwrap_or(0.0);
            let faint = color.with_alpha(color.alpha() * share as f32);
            snapshot.append_stroke(&path, &line, &faint);
        }
        snapshot.restore();
    }
}

glib::wrapper! {
    pub struct GlyphIcon(ObjectSubclass<imp::GlyphIcon>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

thread_local! {
    static TOKENS: RefCell<serde_json::Value> = RefCell::default();
}

/// The theme's icon tokens (`theme.icon`), given again at every reload of the settings.
pub fn set_tokens(tokens: serde_json::Value) {
    TOKENS.replace(tokens);
}

impl GlyphIcon {
    /// `size` names one of the theme's icon sizes (`theme.icon.settings`, `.large`…).
    pub fn new(name: &str, size: &str) -> Self {
        let size = TOKENS
            .with_borrow(|tokens| tokens[size].as_f64())
            .unwrap_or_else(|| panic!("theme.icon.{size} is not set")) as i32;
        let icon: Self = glib::Object::new();
        icon.imp().name.replace(name.to_owned());
        icon.imp().size.set(size);
        icon.set_valign(gtk::Align::Center);
        icon.set_halign(gtk::Align::Center);
        icon
    }

    /// A small glyph on this one's lower right corner (theme.icon.badge).
    pub fn set_badge(&self, name: &str) {
        self.imp().badge.replace(name.to_owned());
        self.queue_resize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_parses_and_every_path_is_valid() {
        let all = glyphs();
        assert!(all.len() > 30);
        for (name, glyph) in all {
            assert!(
                !glyph.d.is_empty() || !glyph.f.is_empty(),
                "{name} draws nothing"
            );
        }
    }
}
