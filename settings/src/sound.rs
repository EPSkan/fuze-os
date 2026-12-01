//! The Sound page: the default output and input, their volume and mute, through `fuze sound`,
//! then its rows (pages.rs). Read again every time the page shows: headphones come and go.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::Context;
use crate::i18n::tr;

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let devices = context.list(&["sound", "list"]);
    for (kind, title) in [("output", tr("Output")), ("input", tr("Input"))] {
        let of_kind: Vec<&Json> = devices
            .iter()
            .filter(|device| device["kind"] == kind)
            .collect();
        if !of_kind.is_empty() {
            page.add(&group(context, kind, &title, &of_kind));
        }
    }
    crate::build_page(page, crate::pages::page("sound").groups, context);
}

fn group(
    context: &Rc<Context>,
    kind: &'static str,
    title: &str,
    devices: &[&Json],
) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(title).build();
    let names: Vec<String> = devices
        .iter()
        .map(|device| device["name"].as_str().unwrap_or_default().to_owned())
        .collect();
    let labels: Vec<&str> = devices
        .iter()
        .map(|device| device["description"].as_str().unwrap_or_default())
        .collect();
    let current = devices.iter().position(|device| device["default"] == true);
    // The volume and mute rows follow the default device, or the first without one.
    let default = devices[current.unwrap_or(0)];

    let choice = crate::controls::combo(&tr("Device"), &labels, current.ok_or(""), {
        let context = context.clone();
        move |index| context.call(&["sound", "use", &names[index]])
    });
    group.add(&choice);

    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 0.05);
    scale.set_value(default["volume"].as_f64().unwrap_or(0.0));
    scale.set_hexpand(true);
    scale.set_draw_value(false);
    // A drag moves through many values: set the one it stops on, once.
    let pending: Rc<RefCell<Option<gtk::glib::SourceId>>> = Rc::default();
    scale.connect_value_changed({
        let context = context.clone();
        move |scale| {
            if let Some(timer) = pending.take() {
                timer.remove();
            }
            let (context, pending_after) = (context.clone(), pending.clone());
            let volume = format!("{:.2}", scale.value());
            let timer = gtk::glib::timeout_add_local_once(
                std::time::Duration::from_millis(250),
                move || {
                    pending_after.take();
                    context.report(context.fuze.call(&["sound", "volume", kind, &volume]));
                },
            );
            pending.replace(Some(timer));
        }
    });
    let volume = crate::rows::plain(&tr("Volume"), None);
    volume.add_suffix(&scale);
    group.add(&volume);

    let mute = crate::toggle::new(default["muted"] == true, &context.value("theme"), {
        let context = context.clone();
        move |on| context.call(&["sound", "mute", kind, &on.to_string()])
    });
    group.add(&crate::toggle::row(&tr("Mute"), &mute));
    group
}
