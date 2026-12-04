//! The one dropdown, segmented choice, swatch row, dialog and secret field of Settings and its
//! apps.

use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;
use std::rc::Rc;

use adw::prelude::*;
use gtk::gdk::prelude::GdkCairoContextExt;

use crate::i18n::tr;

/// A list longer than this offers a search field.
const SEARCH_FROM: usize = 12;
/// A choice this short shows all its options side by side instead of in a dropdown: more would
/// crowd the row and its title. Counted in English, the longest translations stay within the row.
const SEGMENTS_UP_TO: usize = 3;
const SEGMENT_CHARS: usize = 30;
/// A swatch's diameter, and the ring around the chosen one, in pixels.
const SWATCH: f64 = 18.0;
const SWATCH_RING: f64 = 3.0;

/// The response of a `confirm` dialog's verb.
pub const CONFIRMED: &str = "confirm";

/// A dropdown over `labels`, on `current`: the index of the value in use, or that value as it
/// reads when the list does not offer it. `pick` stores a choice and says whether it held; when it
/// did not, the row moves back.
pub fn combo(
    title: &str,
    labels: &[impl AsRef<str>],
    current: Result<usize, &str>,
    pick: impl Fn(usize) -> bool + 'static,
) -> adw::ComboRow {
    let labels: Vec<&str> = labels.iter().map(AsRef::as_ref).collect();
    let count = labels.len() as u32;
    let model = gtk::StringList::new(&labels);
    // libadwaita's dropdown always selects an item: one more at the end shows a value not offered,
    // until a pick holds.
    let selected = current.ok().filter(|index| *index < labels.len());
    if selected.is_none() {
        model.append(current.err().unwrap_or_default());
    }
    let row = adw::ComboRow::builder()
        .title(title)
        .use_markup(false)
        .model(&model)
        .enable_search(labels.len() > SEARCH_FROM)
        .sensitive(!labels.is_empty())
        .selected(selected.map_or(count, |index| index as u32))
        .build();
    let previous = Cell::new(row.selected());
    // Set while the row moves itself back, so that move is not stored again.
    let reverting = Cell::new(false);
    row.connect_selected_notify(move |row| {
        let index = row.selected();
        if reverting.get() || index >= count {
            return;
        }
        if pick(index as usize) {
            previous.set(index);
            if model.n_items() > count {
                model.remove(count);
            }
        } else {
            reverting.set(true);
            row.set_selected(previous.get());
            reverting.set(false);
        }
    });
    row
}

/// Whether `labels` read side by side at the end of a row (`segments`), rather than in a dropdown.
pub fn segmentable(labels: &[impl AsRef<str>]) -> bool {
    labels.len() <= SEGMENTS_UP_TO
        && labels
            .iter()
            .map(|label| label.as_ref().chars().count())
            .sum::<usize>()
            <= SEGMENT_CHARS
}

/// Every option side by side, `current` lit, as `combo` stores: a pick that does not hold
/// moves back.
pub fn segments(
    labels: &[impl AsRef<str>],
    current: Option<usize>,
    pick: impl Fn(usize) -> bool + 'static,
) -> adw::ToggleGroup {
    let group = adw::ToggleGroup::builder()
        .valign(gtk::Align::Center)
        .build();
    for label in labels {
        group.add(adw::Toggle::builder().label(label.as_ref()).build());
    }
    let none = gtk::INVALID_LIST_POSITION;
    group.set_active(current.map_or(none, |index| index as u32));
    let previous = Cell::new(group.active());
    let reverting = Cell::new(false);
    group.connect_active_notify(move |group| {
        let index = group.active();
        if reverting.get() || index == none || index == previous.get() {
            return;
        }
        if pick(index as usize) {
            previous.set(index);
        } else {
            reverting.set(true);
            group.set_active(previous.get());
            reverting.set(false);
        }
    });
    group
}

/// A value and its slider, for the end of a row. `store` gets the value a drag stops on, once.
pub fn level(
    (min, max): (f64, f64),
    step: f64,
    value: f64,
    store: impl Fn(f64) + Clone + 'static,
) -> (gtk::Label, gtk::Scale) {
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, step);
    scale.set_value(value);
    scale.set_width_request(240);
    scale.set_draw_value(false);
    let digits = if step >= 1.0 { 0 } else { 2 };
    scale.set_digits(digits as i32);
    // GtkScale positions its own value against the transformed trough. Keep the
    // value outside that layout so thickening the track cannot move the number.
    let level = gtk::Label::new(Some(&format!("{:.digits$}", scale.value())));
    level.set_width_chars(
        format!("{min:.digits$}")
            .len()
            .max(format!("{max:.digits$}").len()) as i32,
    );
    level.set_xalign(1.0);
    level.set_valign(gtk::Align::Center);
    level.add_css_class("fuze-scale-value");
    scale.set_valign(gtk::Align::Center);
    let pending: Rc<RefCell<Option<gtk::glib::SourceId>>> = Rc::default();
    let displayed_level = level.clone();
    scale.connect_value_changed(move |scale| {
        displayed_level.set_text(&format!("{:.digits$}", scale.value()));
        if let Some(timer) = pending.take() {
            timer.remove();
        }
        let (store, pending_after) = (store.clone(), pending.clone());
        let number = (scale.value() / step).round() * step;
        let timer =
            gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(250), move || {
                pending_after.take();
                store(number);
            });
        pending.replace(Some(timer));
    });
    (level, scale)
}

/// One color per option, `labels` as their tooltips, `current` ringed. `color` is read at every draw,
/// so a swatch follows the mode; a pick that does not hold leaves the ring where it was.
pub fn swatches(
    labels: &[impl AsRef<str>],
    color: impl Fn(usize, &gtk::Widget) -> gtk::gdk::RGBA + 'static,
    current: Option<usize>,
    pick: impl Fn(usize) -> bool + 'static,
) -> gtk::Box {
    let line = gtk::Box::builder().valign(gtk::Align::Center).build();
    let color = Rc::new(color);
    let pick = Rc::new(pick);
    let chosen = Rc::new(Cell::new(current));
    let side = (SWATCH + 2.0 * SWATCH_RING) as i32 + 2;
    let areas: Vec<gtk::DrawingArea> = (0..labels.len())
        .map(|index| {
            let area = gtk::DrawingArea::builder()
                .content_width(side)
                .content_height(side)
                .build();
            let (color, chosen) = (color.clone(), chosen.clone());
            area.set_draw_func(move |area, cairo, width, height| {
                let (x, y) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
                if chosen.get() == Some(index) {
                    cairo.set_source_color(&area.color());
                    cairo.set_line_width(1.5);
                    cairo.arc(x, y, SWATCH / 2.0 + SWATCH_RING - 0.75, 0.0, TAU);
                    let _ = cairo.stroke();
                }
                cairo.set_source_color(&color(index, area.upcast_ref()));
                cairo.arc(x, y, SWATCH / 2.0, 0.0, TAU);
                let _ = cairo.fill();
            });
            area
        })
        .collect();
    let redraw = {
        let areas: Vec<_> = areas.iter().map(|area| area.downgrade()).collect();
        move || {
            areas
                .iter()
                .filter_map(|area| area.upgrade())
                .for_each(|area| area.queue_draw());
        }
    };
    adw::StyleManager::default().connect_dark_notify({
        let redraw = redraw.clone();
        move |_| redraw()
    });
    for (index, (label, area)) in labels.iter().zip(areas).enumerate() {
        let button = gtk::Button::builder()
            .child(&area)
            .tooltip_text(label.as_ref())
            .css_classes(["flat", "circular"])
            .build();
        let (pick, chosen, redraw) = (pick.clone(), chosen.clone(), redraw.clone());
        button.connect_clicked(move |_| {
            if chosen.get() != Some(index) && pick(index) {
                chosen.set(Some(index));
                redraw();
            }
        });
        line.append(&button);
    }
    line
}

/// A dialog that only closes, on `close`, Enter or Escape. Wide, so its buttons stay on one line:
/// narrow, libadwaita stacks two long ones ("Cancel", "Connect" in French).
pub fn notice(heading: &str, close: &str) -> adw::AlertDialog {
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .prefer_wide_layout(true)
        .default_response("close")
        .close_response("close")
        .build();
    dialog.add_response("close", close);
    dialog
}

/// Cancel or `verb`, answered `CONFIRMED`. Enter gives the verb, unless it destroys something:
/// then Fuze says it is a stupid idea (ADR 0062).
pub fn confirm(heading: &str, verb: &str, appearance: adw::ResponseAppearance) -> adw::AlertDialog {
    let dialog = notice(heading, &tr("Cancel"));
    dialog.add_response(CONFIRMED, verb);
    dialog.set_response_appearance(CONFIRMED, appearance);
    if appearance != adw::ResponseAppearance::Destructive {
        dialog.set_default_response(Some(CONFIRMED));
    } else if let Err(error) = crate::fuze::Fuze::new().spawn(
        &["sound", "play", "destructive"],
        gtk::gio::SubprocessFlags::NONE,
    ) {
        eprintln!("{error}");
    }
    dialog
}

/// Ask for one file of the `kind` named, read by its `mimes`; `chosen` gets its path, and nothing
/// happens when the dialog is dismissed.
pub fn pick_file(
    over: &impl IsA<gtk::Widget>,
    title: &str,
    (kind, mimes): (&str, &[&str]),
    folder: Option<std::path::PathBuf>,
    chosen: impl FnOnce(std::path::PathBuf) + 'static,
) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(kind));
    for mime in mimes {
        filter.add_mime_type(mime);
    }
    let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let dialog = gtk::FileDialog::builder()
        .title(title)
        .filters(&filters)
        .build();
    dialog.set_initial_folder(folder.map(gtk::gio::File::for_path).as_ref());
    let window = over.root().and_downcast::<gtk::Window>();
    dialog.open(
        window.as_ref(),
        None::<&gtk::gio::Cancellable>,
        move |file| {
            if let Some(path) = file.ok().and_then(|file| file.path()) {
                chosen(path);
            }
        },
    );
}

/// A password or a code: hidden, and Enter answers the dialog it is in.
pub fn secret(title: &str) -> adw::PasswordEntryRow {
    adw::PasswordEntryRow::builder()
        .title(title)
        .activates_default(true)
        .build()
}

/// The fields of a dialog, as one list.
pub fn fields(rows: &[&gtk::Widget]) -> gtk::ListBox {
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    for row in rows {
        list.append(*row);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    #[ignore = "requires the VM's graphical session"]
    fn a_value_not_offered_shows_itself_and_a_pick_not_stored_moves_back() {
        adw::init().unwrap();
        let picks = Rc::new(Cell::new(0));
        let row = combo("Size", &["Small", "Large"], Err("Medium"), {
            let picks = picks.clone();
            move |_| {
                picks.set(picks.get() + 1);
                false
            }
        });
        let shown = |row: &adw::ComboRow| {
            row.selected_item()
                .and_downcast::<gtk::StringObject>()
                .map(|item| item.string().to_string())
        };
        assert_eq!(shown(&row).as_deref(), Some("Medium"));
        row.set_selected(1);
        assert_eq!(shown(&row).as_deref(), Some("Medium"));
        assert_eq!(picks.get(), 1);

        let row = combo("Size", &["Small", "Large"], Err("Medium"), |_| true);
        row.set_selected(1);
        assert_eq!(shown(&row).as_deref(), Some("Large"));
        assert_eq!(row.model().unwrap().n_items(), 2);
    }
}
