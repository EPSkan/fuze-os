//! The drawing of the screens in use on the Displays page: click one to show its settings, drag
//! one to place it against the others.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::displays::{is_on, pick, placed};
use crate::i18n::tr;
use crate::{Context, text};

thread_local! {
    /// The drawing's width, so a rebuilt page places its cards before it shows them.
    static WIDTH: Cell<f64> = const { Cell::new(0.0) };
}

/// A screen's place and size in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect {
    fn of(screen: &Json) -> Rect {
        let number = |field: &str| screen[field].as_f64().unwrap_or(0.0);
        Rect {
            x: number("x"),
            y: number("y"),
            w: number("width"),
            h: number("height"),
        }
    }

    fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

/// Which of `screens` is under a point of the drawing.
fn under(screens: &[(String, Rect)], fit: (f64, (f64, f64)), x: f64, y: f64) -> Option<usize> {
    let (ratio, origin) = fit;
    let point = Rect {
        x: (x - origin.0) / ratio,
        y: (y - origin.1) / ratio,
        w: 0.0,
        h: 0.0,
    };
    screens.iter().position(|(_, rect)| rect.overlaps(&point))
}

/// Where a dragged screen lands: against the nearest side of another screen, sliding along it,
/// its edges lined up with that screen's when they come within a tenth of it. Never overlapping.
fn snap(moving: Rect, others: &[Rect]) -> (f64, f64) {
    // Slide along a side, then line up start, end or middle when close.
    let slide = |at: f64, size: f64, start: f64, length: f64| {
        let at = at.clamp(start - size, start + length);
        [start, start + length - size, start + (length - size) / 2.0]
            .into_iter()
            .find(|aligned| (at - aligned).abs() < length / 10.0)
            .unwrap_or(at)
    };
    let mut best: Option<(f64, (f64, f64))> = None;
    for other in others {
        let y = slide(moving.y, moving.h, other.y, other.h);
        let x = slide(moving.x, moving.w, other.x, other.w);
        for (cx, cy) in [
            (other.x + other.w, y),
            (other.x - moving.w, y),
            (x, other.y + other.h),
            (x, other.y - moving.h),
        ] {
            let candidate = Rect {
                x: cx,
                y: cy,
                ..moving
            };
            if others.iter().any(|other| candidate.overlaps(other)) {
                continue;
            }
            let distance = (cx - moving.x).powi(2) + (cy - moving.y).powi(2);
            if best.is_none_or(|(shortest, _)| distance < shortest) {
                best = Some((distance, (cx.round(), cy.round())));
            }
        }
    }
    best.map_or((moving.x, moving.y), |(_, at)| at)
}

/// How far a click may wander and stay a click, in pixels.
const CLICK: f64 = 3.0;

/// The screens in use, drawn to scale and as wide as the page allows, so the drawing never holds
/// the window wider than its tile; dragging one places it against the others, clicking it shows
/// its settings.
pub fn arrangement(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    screens: &[Json],
    picked: usize,
) -> adw::PreferencesGroup {
    const HEIGHT: f64 = 220.0;
    // Of the drawing the screens take. A dragged card is never held in: past the far side of
    // another screen is exactly where it must be able to go.
    const FILL: f64 = 0.5;
    // How far a mirrored screen's card sits from the card of the screen it shows.
    const STACKED: f64 = 8.0;
    let in_use: Vec<(usize, &Json, Rect)> = screens
        .iter()
        .enumerate()
        .filter(|(_, screen)| placed(screen))
        .map(|(index, screen)| (index, screen, Rect::of(screen)))
        .collect();
    let left = in_use.iter().map(|(_, _, r)| r.x).fold(f64::MAX, f64::min);
    let top = in_use.iter().map(|(_, _, r)| r.y).fold(f64::MAX, f64::min);
    let right = in_use
        .iter()
        .map(|(_, _, r)| r.x + r.w)
        .fold(f64::MIN, f64::max);
    let bottom = in_use
        .iter()
        .map(|(_, _, r)| r.y + r.h)
        .fold(f64::MIN, f64::max);

    let canvas = gtk::Fixed::new();
    // A scrolled view takes the width the page gives instead of asking for its child's; nothing
    // ever scrolls, the cards are drawn to fit.
    let view = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::External)
        .height_request(HEIGHT as i32)
        .child(&canvas)
        .build();
    if let Some(viewport) = view.child().and_downcast::<gtk::Viewport>() {
        viewport.set_scroll_to_focus(false);
    }
    // Pixels per logical pixel, and where the layout's origin falls on the canvas.
    let fit = Rc::new(Cell::new((1.0, (0.0, 0.0))));
    let cards: Rc<RefCell<Vec<(gtk::Label, Rect, f64)>>> = Rc::default();
    let place = {
        let (canvas, fit, cards) = (canvas.clone(), fit.clone(), cards.clone());
        move |width: f64| {
            WIDTH.set(width);
            // Room around the screens to drag one to any side of the others.
            let ratio = (width * FILL / (right - left)).min(HEIGHT * FILL / (bottom - top));
            let origin = (
                (width - (right - left) * ratio) / 2.0 - left * ratio,
                (HEIGHT - (bottom - top) * ratio) / 2.0 - top * ratio,
            );
            fit.set((ratio, origin));
            for (card, rect, offset) in cards.borrow().iter() {
                card.set_size_request((rect.w * ratio) as i32, (rect.h * ratio) as i32);
                canvas.move_(
                    card,
                    rect.x * ratio + origin.0 + offset,
                    rect.y * ratio + origin.1 + offset,
                );
                card.set_visible(true);
            }
        }
    };
    view.hadjustment().connect_page_size_notify({
        let place = place.clone();
        move |width| {
            let (place, width) = (place.clone(), width.page_size());
            // Resizing children while the view is being allocated would be ignored.
            gtk::glib::idle_add_local_once(move || place(width));
        }
    });

    let keys: Rc<Vec<(String, Rect)>> = Rc::new(
        in_use
            .iter()
            .map(|(_, screen, rect)| (text(&screen["key"]).to_owned(), *rect))
            .collect(),
    );
    let card = |index: usize, rect: Rect, offset: f64| {
        let card = gtk::Label::builder()
            .label((index + 1).to_string())
            .css_classes(["card", "title-2", "fuze-screen"])
            .visible(false)
            .build();
        if index == picked {
            card.add_css_class("selected");
        }
        canvas.put(&card, 0.0, 0.0);
        cards.borrow_mut().push((card.clone(), rect, offset));
        card
    };
    // A mirrored screen has no place of its own: greyed, behind the screen it shows.
    for (index, screen) in screens.iter().enumerate() {
        let Some((_, _, rect)) = in_use
            .iter()
            .find(|(_, shown, _)| is_on(screen) && shown["key"] == screen["mirror"])
        else {
            continue;
        };
        card(index, *rect, STACKED).set_sensitive(false);
    }
    let shown: Rc<Vec<gtk::Label>> = Rc::new(
        in_use
            .iter()
            .map(|&(index, _, rect)| card(index, rect, 0.0))
            .collect(),
    );
    if WIDTH.get() > 0.0 {
        place(WIDTH.get());
    }

    // On the view, which stays put: on a card, the gesture reads the pointer from the card it is
    // moving, so every step would feed back into the next and the card would shake.
    let held = Rc::new(Cell::new(None::<usize>));
    let drag = gtk::GestureDrag::new();
    drag.connect_drag_begin({
        let (canvas, keys, fit, shown, held) = (
            canvas.clone(),
            keys.clone(),
            fit.clone(),
            shown.clone(),
            held.clone(),
        );
        move |_, x, y| {
            held.set(under(&keys, fit.get(), x, y));
            if let Some(position) = held.get() {
                shown[position].insert_before(&canvas, None::<&gtk::Widget>);
            }
        }
    });
    drag.connect_drag_update({
        let (canvas, keys, fit, shown, held) = (
            canvas.clone(),
            keys.clone(),
            fit.clone(),
            shown.clone(),
            held.clone(),
        );
        move |_, dx, dy| {
            let Some(position) = held.get() else { return };
            let (ratio, origin) = fit.get();
            let rect = keys[position].1;
            canvas.move_(
                &shown[position],
                rect.x * ratio + origin.0 + dx,
                rect.y * ratio + origin.1 + dy,
            );
        }
    });
    drag.connect_drag_end({
        let (page, context, keys, fit, held) = (
            page.clone(),
            context.clone(),
            keys.clone(),
            fit.clone(),
            held.clone(),
        );
        move |_, dx, dy| {
            let Some(position) = held.take() else { return };
            if dx.abs() < CLICK && dy.abs() < CLICK {
                let (page, context, key) =
                    (page.clone(), context.clone(), keys[position].0.clone());
                // The gesture still runs: the view it belongs to must outlive it.
                gtk::glib::idle_add_local_once(move || pick(&page, &context, &key));
                return;
            }
            let (ratio, _) = fit.get();
            let rect = keys[position].1;
            let moved = Rect {
                x: rect.x + dx / ratio,
                y: rect.y + dy / ratio,
                ..rect
            };
            let others: Vec<Rect> = keys
                .iter()
                .enumerate()
                .filter(|&(other, _)| other != position)
                .map(|(_, &(_, rect))| rect)
                .collect();
            let (x, y) = snap(moved, &others);
            let mut args = vec!["displays".to_owned(), "arrange".to_owned()];
            for (other, (key, rect)) in keys.iter().enumerate() {
                let (x, y) = if other == position {
                    (x, y)
                } else {
                    (rect.x, rect.y)
                };
                args.push(format!("{key}={x},{y}"));
            }
            crate::run(&page, &context, &args, None);
        }
    });
    view.add_controller(drag);
    let group = adw::PreferencesGroup::builder()
        .title(tr("Arrangement"))
        .build();
    group.add(&view);
    group
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1440.0,
        h: 900.0,
    };

    #[test]
    fn a_press_finds_the_screen_under_it() {
        let wide = Rect {
            x: 1440.0,
            ..LAPTOP
        };
        let screens = [("laptop".to_owned(), LAPTOP), ("wide".to_owned(), wide)];
        let fit = (0.1, (10.0, 20.0));
        assert_eq!(under(&screens, fit, 20.0, 30.0), Some(0));
        assert_eq!(under(&screens, fit, 160.0, 30.0), Some(1));
        assert_eq!(under(&screens, fit, 5.0, 30.0), None);
    }

    #[test]
    fn a_dragged_screen_lands_against_the_nearest_side() {
        let wide = Rect {
            x: 1500.0,
            y: 30.0,
            w: 2560.0,
            h: 1440.0,
        };
        // Dropped a little right of the laptop and a little low: to its right, tops lined up.
        assert_eq!(snap(wide, &[LAPTOP]), (1440.0, 0.0));
        // Dropped above: on top, centred when close to the middle.
        let above = Rect {
            x: -520.0,
            y: -1500.0,
            ..wide
        };
        assert_eq!(snap(above, &[LAPTOP]), (-560.0, -1440.0));
    }

    #[test]
    fn a_screen_dragged_past_another_lands_on_its_far_side() {
        let dragged = Rect {
            x: -1500.0,
            y: 40.0,
            ..LAPTOP
        };
        assert_eq!(snap(dragged, &[LAPTOP]), (-1440.0, 0.0));
    }

    #[test]
    fn a_screen_dropped_onto_another_moves_out_of_it() {
        let dropped = Rect {
            x: 300.0,
            y: 100.0,
            ..LAPTOP
        };
        let (x, y) = snap(dropped, &[LAPTOP]);
        assert!(!Rect { x, y, ..LAPTOP }.overlaps(&LAPTOP));
    }
}
