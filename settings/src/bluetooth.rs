//! The Bluetooth page: on or off, the user's devices, and the ones nearby, through
//! `fuze bluetooth`. Read again every time the page shows, and after every change.

use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::Context;
use crate::i18n::tr;

#[path = "bluetooth_pairing.rs"]
mod pairing;

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let Some(listing) = context.fetch(&["bluetooth", "list"]) else {
        return;
    };
    let group = adw::PreferencesGroup::builder()
        .title(tr("Bluetooth"))
        .build();
    page.add(&group);
    if listing["present"] != true {
        group.add(&crate::rows::plain(
            &tr("This computer has no Bluetooth"),
            None,
        ));
        return;
    }

    let on = listing["powered"] == true;
    let switch = crate::toggle::command(on, page, context, &["bluetooth", "power"]);
    switch.set_tooltip_text(Some(&tr("Bluetooth")));
    group.set_header_suffix(Some(&switch));
    if !on {
        return;
    }

    let devices = listing["devices"].as_array().cloned().unwrap_or_default();
    crate::rows::known_and_nearby(
        page,
        &devices,
        "paired",
        (&tr("My devices"), &tr("Nearby devices")),
        |device| device_row(page, context, device),
    );
}

fn device_row(page: &adw::PreferencesPage, context: &Rc<Context>, device: &Json) -> adw::ActionRow {
    let address = device["address"].as_str().unwrap_or_default().to_owned();
    let name = device["name"].as_str().unwrap_or(&address).to_owned();
    let (paired, connected) = (device["paired"] == true, device["connected"] == true);
    let icon = device["icon"].as_str().unwrap_or("bluetooth");
    let row = crate::rows::item(
        &name,
        icon,
        false,
        paired.then(|| crate::rows::connection(connected)),
    );
    row.set_activatable(!connected);
    if paired {
        let (label, verb) = if connected {
            (tr("Disconnect"), "disconnect")
        } else {
            (tr("Connect"), "connect")
        };
        row.add_suffix(&crate::live::details(
            page,
            context,
            vec![(tr("Name"), name.clone()), (tr("Device type"), kind(icon))],
            vec![
                (
                    tr("Forget This Device"),
                    vec!["bluetooth", "forget", &address],
                ),
                (label, vec!["bluetooth", verb, &address]),
            ],
        ));
    }
    // A click pairs a new device and connects a known one, as on a Mac.
    row.connect_activated({
        let (page, context) = (page.clone(), context.clone());
        move |row| {
            row.set_subtitle(&tr("Connecting…"));
            pairing::connect(&page, &context, &address, &name);
        }
    });
    row
}

fn kind(icon: &str) -> String {
    match icon {
        "headphones" => tr("Headphones"),
        "speaker" => tr("Speaker"),
        "keyboard" => tr("Keyboard"),
        "mouse" => tr("Mouse"),
        "phone" => tr("Phone"),
        "computer" => tr("Computer"),
        "gamepad" => tr("Game controller"),
        _ => tr("Other"),
    }
}
