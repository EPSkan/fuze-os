//! The Wi-Fi page (on or off, the user's networks and the others in range) and the Network page (the wired ports),
//! through `fuze network`. Read again every time a page shows, and after every change.

use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::Context;
use crate::i18n::tr;

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let Some(listing) = context.fetch(&["network", "list"]) else {
        return;
    };
    if listing["wifi"]["present"] == true {
        wifi(page, context, &listing["wifi"]);
    } else {
        let group = adw::PreferencesGroup::new();
        group.add(&crate::rows::plain(&tr("This computer has no Wi-Fi"), None));
        page.add(&group);
    }
}

pub fn fill_wired(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let Some(listing) = context.fetch(&["network", "list"]) else {
        return;
    };
    let ports = listing["wired"].as_array().cloned().unwrap_or_default();
    if ports.is_empty() {
        return;
    }
    let group = adw::PreferencesGroup::builder().title(tr("Wired")).build();
    for port in &ports {
        let plugged = port["state"] != "unavailable";
        let state = if plugged {
            crate::rows::connection(port["connected"] == true)
        } else {
            tr("Cable unplugged")
        };
        let row = crate::rows::item(&tr("Ethernet"), "ethernet", false, Some(state));
        let device = port["device"].as_str().unwrap_or_default();
        let switch = crate::toggle::command(
            port["connected"] == true,
            page,
            context,
            &["network", "wired", device],
        );
        switch.set_sensitive(plugged);
        row.add_suffix(&switch);
        group.add(&row);
    }
    page.add(&group);
}

fn wifi(page: &adw::PreferencesPage, context: &Rc<Context>, wifi: &Json) {
    let group = adw::PreferencesGroup::builder().title(tr("Wi-Fi")).build();
    let on = wifi["on"] == true;
    let switch = crate::toggle::command(on, page, context, &["network", "wifi"]);
    switch.set_tooltip_text(Some(&tr("Wi-Fi")));
    group.set_header_suffix(Some(&switch));
    page.add(&group);
    if !on {
        return;
    }
    let networks = wifi["networks"].as_array().cloned().unwrap_or_default();
    crate::rows::known_and_nearby(
        page,
        &networks,
        "saved",
        (&tr("My networks"), &tr("Nearby networks")),
        |network| network_row(page, context, network),
    );
}

fn network_row(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    network: &Json,
) -> adw::ActionRow {
    let ssid = network["ssid"].as_str().unwrap_or_default().to_owned();
    let (active, secure) = (network["active"] == true, network["secure"] == true);
    let asks_password = network["action"] == "password";
    let saved = network["saved"] == true;
    let row = crate::rows::item(
        &ssid,
        network["icon"].as_str().unwrap_or("wifi-low"),
        secure,
        saved.then(|| crate::rows::connection(active)),
    );
    row.set_activatable(!active);
    if saved {
        let (label, verb) = if active {
            (tr("Disconnect"), "disconnect")
        } else {
            (tr("Connect"), "connect")
        };
        let security = if secure {
            tr("Secured")
        } else {
            tr("Open network")
        };
        row.add_suffix(&crate::live::details(
            page,
            context,
            vec![(tr("Name"), ssid.clone()), (tr("Security"), security)],
            vec![
                (tr("Forget This Network"), vec!["network", "forget", &ssid]),
                (label, vec!["network", verb, &ssid]),
            ],
        ));
    }
    row.connect_activated({
        let page = page.clone();
        let context = context.clone();
        move |row| {
            row.set_subtitle(&tr("Connecting…"));
            if asks_password {
                ask_password(row, &page, &context, &ssid);
            } else {
                crate::run(&page, &context, &["network", "connect", &ssid], None);
            }
        }
    });
    row
}

fn ask_password(
    row: &adw::ActionRow,
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    ssid: &str,
) {
    let entry = crate::controls::secret(&tr("Password"));
    let dialog = crate::controls::confirm(
        &row.title(),
        &tr("Connect"),
        adw::ResponseAppearance::Suggested,
    );
    dialog.set_extra_child(Some(&crate::controls::fields(&[entry.upcast_ref()])));
    dialog.connect_response(Some(crate::controls::CONFIRMED), {
        let (page, context, ssid) = (page.clone(), context.clone(), ssid.to_owned());
        move |_, _| {
            let args = ["network", "connect", &ssid];
            crate::run(&page, &context, &args, Some(entry.text().into()));
        }
    });
    dialog.present(Some(row));
}
