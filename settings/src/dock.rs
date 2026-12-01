//! The Dock page: its rows (pages.rs), the screens it shows on when they are chosen one by one,
//! then the apps kept in it, in order, moved up or down, removed, or added from the installed apps.

use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::Context;
use crate::i18n::tr;

const PINNED: &str = "dock.pinned";
const OUTPUTS: &str = "dock.outputs";

pub fn page(page: &adw::PreferencesPage, context: &Rc<Context>) {
    crate::build_page(page, crate::pages::page("dock").groups, context);
    let screens = adw::PreferencesGroup::builder()
        .title(tr("Chosen screens"))
        .build();
    page.add(&screens);
    let list = adw::PreferencesGroup::builder()
        .title(tr("Apps in the Dock"))
        .build();
    page.add(&list);
    fill_screens(&screens, context);
    fill(page, &list, context);
}

/// A switch per connected screen. Turning one on or off makes the dock follow the chosen list.
fn fill_screens(group: &adw::PreferencesGroup, context: &Rc<Context>) {
    let chosen = context.value(OUTPUTS);
    let displays = context.list(&["displays", "list"]);
    for display in displays
        .iter()
        .filter(|display| crate::displays::is_on(display))
    {
        let id = display["key"].as_str().unwrap_or_default().to_owned();
        let on = chosen
            .as_array()
            .into_iter()
            .flatten()
            .any(|output| *output == id.as_str());
        let switch = crate::toggle::new(on, &context.value("theme"), {
            let (context, id) = (context.clone(), id.clone());
            move |on| {
                // The list as it is now: another switch of this group may have changed it.
                let current = context.value(OUTPUTS);
                let mut updated: Vec<String> = current
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Json::as_str)
                    .filter(|other| *other != id)
                    .map(str::to_owned)
                    .collect();
                if on {
                    updated.push(id.clone());
                }
                let json = serde_json::to_string(&updated).expect("strings always serialize");
                let stored = context.store(OUTPUTS, &json);
                if stored {
                    context.store("dock.screens", "chosen");
                }
                stored
            }
        });
        let row = crate::toggle::row(display["label"].as_str().unwrap_or_default(), &switch);
        group.add(&row);
    }
}

/// `fuze dock <verb> <app> [index]`: one change at a time, never the whole list.
fn fill(page: &adw::PreferencesPage, list: &adw::PreferencesGroup, context: &Rc<Context>) {
    let pinned = context.value(PINNED);
    let pinned: Vec<&str> = pinned
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .collect();
    let apps = context.list(&["apps"]);
    let name_of = |id: &str| {
        apps.iter()
            .find(|app| app["id"] == id)
            .and_then(|app| app["name"].as_str())
    };
    let kept = pinned
        .iter()
        .enumerate()
        .map(|(index, &id)| {
            let missing = name_of(id).is_none().then(|| tr("Not installed"));
            let row = crate::rows::plain(name_of(id).unwrap_or(id), missing.as_deref());
            for (label, place, sensitive) in [
                (tr("Up"), index.saturating_sub(1), index > 0),
                (tr("Down"), index + 1, index + 1 < pinned.len()),
            ] {
                let place = place.to_string();
                let button =
                    crate::app_list::button(page, context, &label, &["dock", "move", id, &place]);
                button.set_sensitive(sensitive);
                row.add_suffix(&button);
            }
            (id, row, vec!["dock", "unpin", id])
        })
        .collect();
    crate::app_list::fill(page, context, list, &apps, kept, &["dock", "pin"]);
}
