//! The apps a page keeps (opened at login, in the Dock, in pads): a row each with Remove, then
//! "Add an app" from the installed ones not kept yet. Every button runs its `fuze` command.

use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::Context;
use crate::i18n::tr;

pub fn button(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    label: &str,
    args: &[&str],
) -> gtk::Button {
    let button = gtk::Button::builder()
        .label(label)
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let (page, context) = (page.clone(), context.clone());
    button.connect_clicked(move |_| crate::run(&page, &context, &args, None));
    button
}

/// `kept`: each app's id, its row, and the command that removes it. `add` comes before the id of
/// the app added.
pub fn fill(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    group: &adw::PreferencesGroup,
    apps: &[Json],
    kept: Vec<(&str, adw::ActionRow, Vec<&str>)>,
    add: &[&str],
) {
    for (_, row, remove) in &kept {
        row.add_suffix(&button(page, context, &tr("Remove"), remove));
        group.add(row);
    }
    let candidates: Vec<&Json> = apps
        .iter()
        .filter(|app| !kept.iter().any(|(id, _, _)| app["id"] == *id))
        .collect();
    let labels: Vec<&str> = candidates
        .iter()
        .map(|app| app["name"].as_str().unwrap_or_default())
        .collect();
    let choice = crate::controls::combo(&tr("Add an app"), &labels, Ok(0), |_| true);
    let button = gtk::Button::builder()
        .label(tr("Add"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .sensitive(!candidates.is_empty())
        .build();
    let commands: Vec<Vec<String>> = candidates
        .iter()
        .map(|app| {
            let id = app["id"].as_str().unwrap_or_default();
            add.iter()
                .chain([&id])
                .map(|arg| (*arg).to_owned())
                .collect()
        })
        .collect();
    button.connect_clicked({
        let (page, context, choice) = (page.clone(), context.clone(), choice.clone());
        move |_| {
            if let Some(command) = commands.get(choice.selected() as usize) {
                crate::run(&page, &context, command, None);
            }
        }
    });
    choice.add_suffix(&button);
    group.add(&choice);
}
