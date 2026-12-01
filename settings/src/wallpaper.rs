//! The Wallpaper page, as macOS lays it out: what shows now on top, then a gallery to pick from.
//! The desktop takes one wallpaper for every mode or one per mode, the same on every screen or one
//! per screen (offered with several screens), the lock screen the desktop's or its own. Pictures and looping videos come from the library `fuze wallpaper` keeps.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::i18n::tr;
use crate::wallpaper_tile::{add_tile, tile};
use crate::{Context, text};

/// Where the gallery's choice goes: a slot ("desktop", "dark" or "lock"), on one screen (its key
/// in `fuze displays list`) or on all of them.
#[derive(Clone, PartialEq)]
struct Target {
    slot: &'static str,
    screen: Option<String>,
}

thread_local! {
    static TARGET: RefCell<Target> = const { RefCell::new(Target { slot: "desktop", screen: None }) };
}

fn target() -> Target {
    TARGET.with(|target| target.borrow().clone())
}

fn aim(slot: &'static str, screen: Option<String>) {
    TARGET.with(|target| target.replace(Target { slot, screen }));
}

/// The screens turned on: (key, name shown).
fn screens(context: &Context) -> Vec<(String, String)> {
    context
        .list(&["displays", "list"])
        .iter()
        .filter(|screen| crate::displays::is_on(screen))
        .map(|screen| {
            (
                text(&screen["key"]).to_owned(),
                text(&screen["label"]).to_owned(),
            )
        })
        .collect()
}

/// What a target shows now: a screen's own when it has one, else the one for every screen. One of
/// Fuze's own named alone, as in the defaults, is the library's path to it.
fn shown(state: &Json, target: &Target) -> String {
    let field = if target.slot == "dark" {
        "wallpaper_dark"
    } else {
        "wallpaper"
    };
    let file = target
        .screen
        .as_ref()
        .and_then(|key| {
            state["screens"]
                .as_array()?
                .iter()
                .find(|screen| text(&screen["output"]) == key)
                .map(|screen| text(&screen[field]).to_owned())
        })
        .filter(|file| !file.is_empty())
        .unwrap_or_else(|| text(&state["shown"][target.slot]).to_owned());
    if file.is_empty() || file.contains('/') {
        return file;
    }
    crate::fuze::share_path()
        .join("wallpapers")
        .join(file)
        .to_string_lossy()
        .into_owned()
}

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let state = context.fetch(&["wallpaper", "list"]).unwrap_or_default();
    let per_mode = context.value("appearance.wallpaper_per_mode") == true;
    let lock_same = context.value("lock.wallpaper_same") != false;
    let displays = screens(context);
    let several = displays.len() > 1;
    let per_screen = several && context.value("appearance.wallpaper_per_screen") == true;
    // Every place a wallpaper can go, as the switches below set them.
    let mut slots: Vec<(Target, String)> = Vec::new();
    let places: Vec<(Option<String>, String)> = if per_screen {
        displays
            .iter()
            .map(|(key, name)| (Some(key.clone()), name.clone()))
            .collect()
    } else {
        vec![(None, tr("Desktop"))]
    };
    for (screen, name) in places {
        if per_mode {
            for (slot, mode) in [("desktop", tr("Light mode")), ("dark", tr("Dark mode"))] {
                let label = if per_screen {
                    format!("{name} · {mode}")
                } else {
                    mode
                };
                slots.push((
                    Target {
                        slot,
                        screen: screen.clone(),
                    },
                    label,
                ));
            }
        } else {
            slots.push((
                Target {
                    slot: "desktop",
                    screen,
                },
                name,
            ));
        }
    }
    if !lock_same {
        slots.push((
            Target {
                slot: "lock",
                screen: None,
            },
            tr("Lock screen"),
        ));
    }
    if !slots.iter().any(|(slot, _)| *slot == target()) {
        let first = slots[0].0.clone();
        aim(first.slot, first.screen);
    }
    // A shipped pair shows its picture for the mode in use.
    let dark = context.value("appearance.mode") == "dark";
    let thumbnail = move |entry: &Json| -> String {
        let pair_dark = dark && entry["thumbnail_dark"].is_string();
        text(if pair_dark {
            &entry["thumbnail_dark"]
        } else {
            &entry["thumbnail"]
        })
        .to_owned()
    };
    let still = |file: &str| -> String {
        let library = state["library"].as_array().into_iter().flatten();
        library
            .clone()
            .find(|entry| text(&entry["path"]) == file)
            .map(thumbnail)
            .unwrap_or_default()
    };

    // What shows where: one screen per place, the one the gallery fills outlined.
    let row = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .min_children_per_line(slots.len().min(3) as u32)
        .max_children_per_line(3)
        .column_spacing(16)
        .row_spacing(16)
        .build();
    // Without its own picture, the lock screen shows the theme's, on the side of the mode.
    let lock_still = || {
        let picture = context.value("theme.lock.picture");
        crate::fuze::share_path()
            .join("wallpapers")
            .join(picture.as_str().unwrap_or_default())
            .join(if dark { "dark.jpg" } else { "light.jpg" })
            .to_string_lossy()
            .into_owned()
    };
    for (slot, label) in &slots {
        let file = shown(&state, slot);
        let picture = if slot.slot == "lock" && file.is_empty() {
            lock_still()
        } else {
            still(&file)
        };
        let screen = tile(&picture, *slot == target(), false);
        let column = gtk::Box::new(gtk::Orientation::Vertical, 8);
        column.append(&screen);
        column.append(
            &gtk::Label::builder()
                .label(label)
                .css_classes(["caption-heading"])
                .build(),
        );
        if slots.len() > 1 {
            row.append(&clickable(column.upcast(), {
                let (page, context, slot) = (page.clone(), context.clone(), slot.clone());
                move || {
                    aim(slot.slot, slot.screen.clone());
                    crate::window::refresh(&page, &context);
                }
            }));
        } else {
            row.append(&column);
        }
    }
    let current = adw::PreferencesGroup::new();
    current.add(&row);
    page.add(&current);

    let options = adw::PreferencesGroup::new();
    if several {
        let first = displays.first().map(|(key, _)| key.clone());
        options.add(&switch(
            page,
            context,
            "appearance.wallpaper_per_screen",
            &tr("Same wallpaper on every screen"),
            !per_screen,
            true,
            (
                Target {
                    slot: "desktop",
                    screen: None,
                },
                Target {
                    slot: "desktop",
                    screen: first,
                },
            ),
        ));
    }
    options.add(&switch(
        page,
        context,
        "appearance.wallpaper_per_mode",
        &tr("Different wallpaper in dark mode"),
        per_mode,
        false,
        (
            Target {
                slot: "dark",
                screen: target().screen,
            },
            Target {
                slot: "desktop",
                screen: target().screen,
            },
        ),
    ));
    options.add(&switch(
        page,
        context,
        "lock.wallpaper_same",
        &tr("Same wallpaper on the lock screen"),
        lock_same,
        false,
        (
            Target {
                slot: "desktop",
                screen: None,
            },
            Target {
                slot: "lock",
                screen: None,
            },
        ),
    ));
    page.add(&options);

    // The gallery: every wallpaper, then a tile to add one.
    let title = slots
        .iter()
        .find(|(slot, _)| *slot == target())
        .map(|(_, label)| label.clone())
        .unwrap_or_default();
    let gallery = adw::PreferencesGroup::builder()
        .title(if slots.len() > 1 {
            format!("{} · {title}", tr("Wallpapers"))
        } else {
            tr("Wallpapers")
        })
        .build();
    let grid = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .min_children_per_line(4)
        .max_children_per_line(4)
        .column_spacing(12)
        .row_spacing(12)
        .build();
    let chosen = shown(&state, &target());
    let pick = {
        let (page, context) = (page.clone(), context.clone());
        move |file: String| crate::run(&page, &context, &set_args(&target(), &file), None)
    };
    for entry in state["library"].as_array().into_iter().flatten() {
        let file = text(&entry["path"]).to_owned();
        let video = text(&entry["kind"]) == "video";
        let widget = tile(&thumbnail(entry), file == chosen, video);
        let widget = clickable(widget, {
            let (pick, file) = (pick.clone(), file.clone());
            move || pick(file.clone())
        });
        // Fuze's own wallpapers stay: only what the user added can be removed.
        if text(&entry["kind"]) != "pair" {
            remove_menu(&widget, page, context, &file);
        }
        grid.append(&widget);
    }
    grid.append(&clickable(add_tile(), {
        let (page, context) = (page.clone(), context.clone());
        move || choose(&page, &context)
    }));
    gallery.add(&grid);
    page.add(&gallery);

    crate::build_page(page, crate::pages::page("wallpaper").groups, context);
}

/// `fuze wallpaper set` for a target.
fn set_args(target: &Target, file: &str) -> Vec<String> {
    let mut args = vec![
        "wallpaper".to_owned(),
        "set".to_owned(),
        target.slot.to_owned(),
        file.to_owned(),
    ];
    if let Some(screen) = &target.screen {
        args.extend(["--screen".to_owned(), screen.clone()]);
    }
    args
}

/// `inverted` stores the opposite of what the row shows ("same everywhere" is per_screen off);
/// `aims` is where the gallery points once switched (on, off): the place just added.
fn switch(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    key: &'static str,
    title: &str,
    active: bool,
    inverted: bool,
    aims: (Target, Target),
) -> adw::ActionRow {
    let (page, context) = (page.clone(), context.clone());
    let switch = crate::toggle::new(active, &context.value("theme"), move |on| {
        let stored = context.store(key, &(on != inverted).to_string());
        if stored {
            let next = if on { &aims.0 } else { &aims.1 };
            aim(next.slot, next.screen.clone());
            crate::window::refresh(&page, &context);
        }
        stored
    });
    crate::toggle::row(title, &switch)
}

fn clickable(widget: gtk::Widget, then: impl Fn() + 'static) -> gtk::Widget {
    let click = gtk::GestureClick::new();
    click.connect_released(move |_, _, _, _| then());
    widget.add_controller(click);
    widget.set_cursor_from_name(Some("pointer"));
    widget
}

/// Right click on a tile of the library: delete it.
fn remove_menu(
    widget: &gtk::Widget,
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    file: &str,
) {
    let button =
        crate::app_list::button(page, context, &tr("Remove"), &["wallpaper", "remove", file]);
    let menu = gtk::Popover::builder().child(&button).build();
    menu.set_parent(widget);
    button.connect_clicked({
        let menu = menu.clone();
        move |_| menu.popdown()
    });
    let right = gtk::GestureClick::builder().button(3).build();
    right.connect_pressed(move |_, _, _, _| menu.popup());
    widget.add_controller(right);
}

fn choose(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&tr("Pictures and videos")));
    for mime in [
        "image/png",
        "image/jpeg",
        "image/webp",
        "video/mp4",
        "video/webm",
        "video/x-matroska",
        "video/quicktime",
    ] {
        filter.add_mime_type(mime);
    }
    let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let dialog = gtk::FileDialog::builder()
        .title(tr("Choose a picture or a video"))
        .filters(&filters)
        .build();
    let window = page.root().and_downcast::<gtk::Window>();
    let (page, context) = (page.clone(), context.clone());
    dialog.open(
        window.as_ref(),
        None::<&gtk::gio::Cancellable>,
        move |chosen| {
            let Some(path) = chosen.ok().and_then(|file| file.path()) else {
                return;
            };
            let place = target();
            // A video is copied and gets its still: seconds, off the main thread.
            crate::run_with(&page, &context, move |fuze| {
                let copy = fuze.text(&["wallpaper", "add", &path.to_string_lossy()])?;
                let args = set_args(&place, &copy);
                fuze.call(&args.iter().map(String::as_str).collect::<Vec<_>>())
            });
        },
    );
}
