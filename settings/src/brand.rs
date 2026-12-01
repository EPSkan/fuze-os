//! Fuze's logo where Settings shows it (About): the installed artwork in the brand red of the mode,
//! as the terminal greets with the head. Only this reads it (test/lint.d/brand.sh).

use std::cell::Cell;

use adw::prelude::*;
use gtk::glib;
use serde_json::Value as Json;

/// The logo as tall as `brand.about_logo`, in `brand.red`, or `brand.red_on_dark` in dark mode,
/// repainted when the mode changes while it shows.
pub fn logo(theme: &Json) -> gtk::Picture {
    let svg = std::fs::read_to_string(crate::fuze::share_path().join("brand/fuze-logo.svg"))
        .expect("the installed Fuze logo");
    let reds = ["red", "red_on_dark"].map(|key| {
        theme["brand"][key]
            .as_str()
            .expect("brand reds in the theme")
            .to_owned()
    });
    let paint = move |dark: bool| {
        gtk::gdk::Texture::from_bytes(&glib::Bytes::from_owned(
            svg.replace("currentColor", &reds[usize::from(dark)]),
        ))
        .expect("the Fuze logo as a picture")
    };
    let styles = adw::StyleManager::default();
    let picture = gtk::Picture::builder()
        .paintable(&paint(styles.is_dark()))
        .content_fit(gtk::ContentFit::Contain)
        .height_request(
            theme["brand"]["about_logo"]
                .as_i64()
                .expect("brand.about_logo") as i32,
        )
        .build();
    let shown = picture.downgrade();
    let handler = Cell::new(Some(styles.connect_dark_notify(move |styles| {
        if let Some(picture) = shown.upgrade() {
            picture.set_paintable(Some(&paint(styles.is_dark())));
        }
    })));
    picture.connect_destroy(move |_| {
        if let Some(handler) = handler.take() {
            styles.disconnect(handler);
        }
    });
    picture
}
