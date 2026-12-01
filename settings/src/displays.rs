//! The Displays page: the arrangement, and below it the settings of the screen picked there, built
//! from `fuze displays list`, rebuilt after every change because a new mode changes the scales
//! on offer.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::controls::{combo, segmentable, segments};
use crate::display_arrangement::arrangement;
use crate::i18n::tr;
use crate::{Context, text};

/// The one rule for a screen in use, the same as fuze's: on unless turned off.
pub fn is_on(screen: &Json) -> bool {
    screen["enabled"] != false
}

thread_local! {
    /// The screen whose settings show: the page is rebuilt after every change.
    static PICKED: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn pick(page: &adw::PreferencesPage, context: &Rc<Context>, key: &str) {
    PICKED.replace(key.to_owned());
    crate::window::refresh(page, context);
}

pub fn placed(screen: &Json) -> bool {
    is_on(screen) && screen["mirror"].is_null()
}

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let screens = context.list(&["displays", "list"]);
    let picked = PICKED.with_borrow(|key| {
        screens
            .iter()
            .position(|screen| text(&screen["key"]) == key)
            .unwrap_or(0)
    });
    let drawn = screens.iter().filter(|screen| placed(screen)).count();
    if drawn > 1 {
        page.add(&arrangement(page, context, &screens, picked));
    }
    if drawn < screens.len() && screens.len() > 1 {
        page.add(&chooser(page, context, &screens, picked));
    }
    if !screens.is_empty() {
        page.add(&group(page, context, &screens, picked));
    }
}

/// A screen left out of the arrangement, turned off or mirroring, is reached from here.
fn chooser(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    screens: &[Json],
    picked: usize,
) -> adw::PreferencesGroup {
    let labels: Vec<String> = screens
        .iter()
        .enumerate()
        .map(|(index, screen)| numbered(index, screen))
        .collect();
    let keys: Vec<String> = screens
        .iter()
        .map(|screen| text(&screen["key"]).to_owned())
        .collect();
    let (page, context) = (page.clone(), context.clone());
    let choose = move |index: usize| {
        let (page, context, key) = (page.clone(), context.clone(), keys[index].clone());
        gtk::glib::idle_add_local_once(move || pick(&page, &context, &key));
        true
    };
    let group = adw::PreferencesGroup::new();
    if segmentable(&labels) {
        let row = crate::rows::plain(&tr("Show settings of"), None);
        row.add_suffix(&segments(&labels, Some(picked), choose));
        group.add(&row);
    } else {
        group.add(&combo(&tr("Show settings of"), &labels, Ok(picked), choose));
    }
    group
}

/// Numbered like the cards of the arrangement.
fn numbered(index: usize, screen: &Json) -> String {
    format!("{}. {}", index + 1, text(&screen["label"]))
}

fn group(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    screens: &[Json],
    index: usize,
) -> adw::PreferencesGroup {
    let screen = &screens[index];
    let description = text(&screen["key"]).to_owned();
    let group = adw::PreferencesGroup::builder()
        .title(numbered(index, screen))
        .build();

    // Every control runs `fuze displays set <screen> --<flag> <value>`, then the page rebuilds.
    let apply = {
        let (page, context, description) = (page.clone(), context.clone(), description.clone());
        Rc::new(move |flag: &str, value: String| {
            let args = ["displays", "set", &description, flag, &value];
            crate::run(&page, &context, &args, None);
            true
        })
    };

    let enabled = crate::toggle::new(is_on(screen), &context.value("theme"), {
        let apply = apply.clone();
        move |on| apply("--enabled", on.to_string())
    });
    group.add(&crate::toggle::row(&tr("Use this display"), &enabled));

    let modes: Vec<String> = screen["modes"].as_array().map_or_else(Vec::new, |modes| {
        modes
            .iter()
            .filter_map(Json::as_str)
            .map(str::to_owned)
            .collect()
    });
    let current_mode = text(&screen["mode"]);
    let selected = modes
        .iter()
        .position(|mode| mode.starts_with(current_mode))
        .ok_or(current_mode);
    group.add(&combo(&tr("Resolution"), &modes, selected, {
        let (apply, modes) = (apply.clone(), modes.clone());
        move |index| apply("--mode", modes[index].clone())
    }));

    let scales: Vec<f64> = screen["scales"].as_array().map_or_else(Vec::new, |scales| {
        scales.iter().filter_map(Json::as_f64).collect()
    });
    let labels: Vec<String> = scales
        .iter()
        .map(|scale| format!("{:.0} %", scale * 100.0))
        .collect();
    let current_scale = screen["scale"].as_f64().unwrap_or(1.0);
    let selected = scales
        .iter()
        .position(|scale| (scale - current_scale).abs() < 0.005);
    let scale_label = format!("{:.0} %", current_scale * 100.0);
    let selected = selected.ok_or(scale_label.as_str());
    group.add(&combo(&tr("Scale"), &labels, selected, {
        let apply = apply.clone();
        move |index| apply("--scale", scales[index].to_string())
    }));

    let rotations = [tr("0°"), tr("90°"), tr("180°"), tr("270°")];
    let rotation = screen["rotation"].as_u64().unwrap_or(0);
    let rotation_label = format!("{rotation}°");
    group.add(&combo(
        &tr("Rotation"),
        &rotations,
        match rotation {
            0 | 90 | 180 | 270 => Ok(rotation as usize / 90),
            _ => Err(&rotation_label),
        },
        {
            let apply = apply.clone();
            move |index| apply("--rotation", (index * 90).to_string())
        },
    ));

    let hdr = screen["hdr"] == true;
    if screen["can_wide"] == true && !hdr {
        let labels = [tr("Standard"), tr("Wide")];
        let wide = screen["wide"] == true;
        let row = crate::rows::plain(&tr("Colors"), None);
        row.add_suffix(&segments(&labels, Some(usize::from(wide)), {
            let apply = apply.clone();
            move |index| apply("--wide", (index == 1).to_string())
        }));
        group.add(&row);
    }

    if !screen["peak"].is_null() {
        let toggle = crate::toggle::new(hdr, &context.value("theme"), {
            let apply = apply.clone();
            move |on| apply("--hdr", on.to_string())
        });
        group.add(&crate::toggle::row(&tr("HDR"), &toggle));
    }
    if hdr {
        const LOWEST_WHITE: f64 = 100.0;
        const WHITE_STEP: f64 = 10.0;
        let row = crate::rows::plain(&tr("Desktop brightness"), None);
        let (level, scale) = crate::controls::level(
            (
                LOWEST_WHITE,
                screen["peak"].as_f64().unwrap_or(LOWEST_WHITE),
            ),
            WHITE_STEP,
            screen["white"].as_f64().unwrap_or(LOWEST_WHITE),
            {
                let apply = apply.clone();
                move |nits| {
                    apply("--white", (nits as u32).to_string());
                }
            },
        );
        row.add_suffix(&level);
        row.add_suffix(&scale);
        group.add(&row);
    }

    // Hyprland mirrors a screen that shows its own picture, and never a screen others mirror.
    if !screens.iter().any(|other| other["mirror"] == screen["key"]) {
        let shown: Vec<(String, String)> = screens
            .iter()
            .enumerate()
            .filter(|(_, other)| other["key"] != screen["key"] && other["mirror"].is_null())
            .map(|(number, other)| {
                let key = text(&other["key"]).to_owned();
                (numbered(number, other), key)
            })
            .collect();
        let labels: Vec<String> = std::iter::once(tr("None"))
            .chain(shown.iter().map(|(label, _)| label.clone()))
            .collect();
        let current = if screen["mirror"].is_null() {
            Ok(0)
        } else {
            shown
                .iter()
                .position(|(_, key)| screen["mirror"] == key.as_str())
                .map(|position| position + 1)
                .ok_or(text(&screen["mirror"]))
        };
        if !shown.is_empty() {
            group.add(&combo(&tr("Mirror of"), &labels, current, {
                let apply = apply.clone();
                move |index| {
                    let key = index.checked_sub(1).map(|index| shown[index].1.clone());
                    apply("--mirror", key.unwrap_or_else(|| "none".to_owned()))
                }
            }));
        }
    }

    group
}
