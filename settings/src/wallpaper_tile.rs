//! The Wallpaper page's tiles: a wallpaper drawn as a small screen.

use std::cell::RefCell;
use std::collections::HashMap;

use gtk::prelude::*;

use crate::glyph::GlyphIcon;
use crate::i18n::tr;

/// The width a tile's picture is decoded at. Its natural height follows, and keeps a lone tile
/// from flattening into a strip across the page.
const TILE_DECODE_WIDTH: i32 = 480;

thread_local! {
    // The page is built again after every click: each picture is decoded once.
    static STILLS: RefCell<HashMap<String, gtk::gdk::Texture>> = RefCell::new(HashMap::new());
}

/// A wallpaper as a screen: the picture to its rounded edges, no margin, a video marked.
pub fn tile(still: &str, selected: bool, video: bool) -> gtk::Widget {
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .can_shrink(true)
        .height_request(96)
        .build();
    show_still(&picture, still);
    let frame = gtk::Overlay::builder()
        .child(&picture)
        .overflow(gtk::Overflow::Hidden)
        .css_classes(["fuze-wallpaper"])
        .build();
    if selected {
        frame.add_css_class("selected");
    }
    if video {
        let play = GlyphIcon::new("play", "medium");
        play.set_halign(gtk::Align::Start);
        play.set_valign(gtk::Align::End);
        play.set_margin_start(8);
        play.set_margin_bottom(8);
        play.add_css_class("fuze-wallpaper-badge");
        frame.add_overlay(&play);
    }
    frame.upcast()
}

/// A full-size wallpaper takes long to decode: off the main thread and scaled, so the page shows
/// at once and the pictures follow.
fn show_still(picture: &gtk::Picture, still: &str) {
    if let Some(texture) = STILLS.with(|stills| stills.borrow().get(still).cloned()) {
        picture.set_paintable(Some(&texture));
        return;
    }
    let (picture, still) = (picture.clone(), still.to_owned());
    gtk::glib::spawn_future_local(async move {
        let file = gtk::gio::File::for_path(&still);
        let Ok(stream) = file.read_future(gtk::glib::Priority::DEFAULT).await else {
            return;
        };
        let decoded = gtk::gdk_pixbuf::Pixbuf::from_stream_at_scale_future(
            &stream,
            TILE_DECODE_WIDTH,
            -1,
            true,
        );
        let Ok(pixbuf) = decoded.await else {
            return;
        };
        let texture = gtk::gdk::Texture::for_pixbuf(&pixbuf);
        STILLS.with(|stills| stills.borrow_mut().insert(still, texture.clone()));
        picture.set_paintable(Some(&texture));
    });
}

pub fn add_tile() -> gtk::Widget {
    let plus = GlyphIcon::new("plus", "large");
    let frame = gtk::Overlay::builder()
        .child(&gtk::Box::builder().height_request(96).build())
        .overflow(gtk::Overflow::Hidden)
        .css_classes(["fuze-wallpaper", "fuze-wallpaper-add"])
        .tooltip_text(tr("Add a picture or a video…"))
        .build();
    frame.add_overlay(&plus);
    frame.upcast()
}
