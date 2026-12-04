//! A cut-out head of Fuze or of Doug, his dog, that drifts over a page and bounces off its edges,
//! another head at each bounce, as a DVD logo idles. It never takes a click.

use std::cell::Cell;

use adw::prelude::*;
use gtk::{gdk, glib};
use serde_json::Value as Json;

/// GDK frame times count microseconds.
const MICROSECONDS: f64 = 1_000_000.0;
/// The most seconds one frame moves the head: after a stall it resumes, it does not jump.
const LONGEST_FRAME: f64 = 0.032;

/// `content` under a head as large as `brand.head_size`, drifting at `brand.head_speed`. It holds
/// still when the system turns animations off.
pub fn over(content: &impl IsA<gtk::Widget>, theme: &Json) -> gtk::Overlay {
    let token = |key: &str| {
        theme["brand"][key]
            .as_f64()
            .unwrap_or_else(|| panic!("brand.{key} in the theme"))
    };
    let (size, speed) = (token("head_size"), token("head_speed"));
    let heads: Vec<gdk::Texture> = std::fs::read_dir(crate::fuze::share_path().join("heads"))
        .expect("the installed heads")
        .map(|head| {
            gdk::Texture::from_filename(head.expect("a head").path()).expect("a head as a picture")
        })
        .collect();
    let pick = move |picture: &gtk::Image| {
        let index = glib::random_int_range(0, heads.len() as i32) as usize;
        picture.set_paintable(Some(&heads[index]));
    };
    // An image, not a picture: a picture asks for its file's size whatever it is told.
    let picture = gtk::Image::builder()
        .can_target(false)
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Start)
        .pixel_size(size as i32)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    pick(&picture);
    let overlay = gtk::Overlay::builder().child(content).build();
    overlay.add_overlay(&picture);

    let animated =
        gtk::Settings::default().is_some_and(|settings| settings.is_gtk_enable_animations());
    if !animated {
        return overlay;
    }
    let turn = || [1.0, -1.0][glib::random_int_range(0, 2) as usize];
    // Where the head is, where it goes, and the frame it was drawn at.
    let drift = Cell::new((0.0, 0.0, turn(), turn(), 0_i64));
    overlay.add_tick_callback(move |overlay, clock| {
        let (mut x, mut y, across, down, last) = drift.get();
        let (width, height) = (
            f64::from(overlay.width()) - size,
            f64::from(overlay.height()) - size,
        );
        let time = clock.frame_time();
        // The first frame knows the page's size: the head starts anywhere on it.
        let step = if last == 0 {
            x = glib::random_double_range(0.0, 1.0) * width;
            y = glib::random_double_range(0.0, 1.0) * height;
            0.0
        } else {
            speed * ((time - last) as f64 / MICROSECONDS).min(LONGEST_FRAME)
        };
        let (x, across, side) = bounce(x, across, step, width);
        let (y, down, floor) = bounce(y, down, step, height);
        picture.set_margin_start(x as i32);
        picture.set_margin_top(y as i32);
        if side || floor {
            pick(&picture);
        }
        drift.set((x, y, across, down, time));
        glib::ControlFlow::Continue
    });
    overlay
}

/// One axis of the drift: the head moves `step` along `direction` (1 or -1) and turns back on
/// touching 0 or `room`, the free space beside it (none when the page is smaller than the head).
/// Returns the new position, the new direction and whether an edge was touched.
fn bounce(position: f64, direction: f64, step: f64, room: f64) -> (f64, f64, bool) {
    let room = room.max(0.0);
    let next = position + direction * step;
    if next <= 0.0 {
        (0.0, 1.0, true)
    } else if next >= room {
        (room, -1.0, true)
    } else {
        (next, direction, false)
    }
}

#[cfg(test)]
mod tests {
    use super::bounce;

    #[test]
    fn bounce_turns_at_both_edges() {
        assert_eq!(bounce(95.0, 1.0, 10.0, 100.0), (100.0, -1.0, true));
        assert_eq!(bounce(5.0, -1.0, 10.0, 100.0), (0.0, 1.0, true));
        assert_eq!(bounce(50.0, 1.0, 10.0, 100.0), (60.0, 1.0, false));
    }

    #[test]
    fn bounce_fits_a_room_smaller_than_the_head() {
        assert_eq!(bounce(0.0, 1.0, 10.0, -20.0).0, 0.0);
    }
}
