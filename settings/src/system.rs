//! Pages about the computer itself, through `fuze system`: About (with its name), Date & Time,
//! Language & Region and Energy. Read again every time a page shows, and after every
//! change; a change that needs an administrator asks for the password on the desktop (polkit).

use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::i18n::tr;
use crate::{Context, text};
use ::fuze::tr as trf;

fn info(context: &Context) -> Json {
    context.fetch(&["system", "info"]).unwrap_or_default()
}

/// A combo row over `(value, label)` pairs, the current value selected; picking runs
/// `fuze system <verb> <value>` and fills the page again.
fn picker(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    title: &str,
    choices: Vec<(String, String)>,
    current: &str,
    verb: &'static str,
) -> adw::ComboRow {
    let (values, labels): (Vec<String>, Vec<String>) = choices.into_iter().unzip();
    let selected = values
        .iter()
        .position(|value| value == current)
        .ok_or(current);
    let (page, context) = (page.clone(), context.clone());
    crate::controls::combo(title, &labels, selected, move |index| {
        crate::run(&page, &context, &["system", verb, &values[index]], None);
        true
    })
}

// MARK: General

/// Everything about the computer and its apps on one page, a section each, rather than pages
/// opening over it.
pub fn general(page: &adw::PreferencesPage, context: &Rc<Context>) {
    about(page, context);
    language(page, context);
    date_time(page, context);
    crate::catalog::fill(page, context);
    crate::autostart::fill(page, context);
}

// MARK: About

pub fn about(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let info = info(context);
    let name = adw::EntryRow::builder()
        .title(tr("Name"))
        .text(text(&info["hostname"]))
        .show_apply_button(true)
        .build();
    name.connect_apply({
        let (page, context) = (page.clone(), context.clone());
        move |row| crate::run(&page, &context, &["system", "hostname", &row.text()], None)
    });
    let brand = adw::PreferencesGroup::new();
    brand.add(&crate::brand::logo(&context.value("theme")));
    page.add(&brand);
    let group = adw::PreferencesGroup::builder().title(tr("About")).build();
    group.add(&name);
    for (title, value) in machine(context) {
        group.add(&crate::rows::fact(&title, &value));
    }
    page.add(&group);
}

/// What the computer is made of, for About: (title, value) rows.
fn machine(context: &Context) -> Vec<(String, String)> {
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_default();
    let processor = read("/proc/cpuinfo")
        .lines()
        .find_map(|line| {
            line.strip_prefix("model name")
                .and_then(|rest| rest.split(':').nth(1))
        })
        .map(|name| name.trim().to_owned())
        .unwrap_or_else(|| std::env::consts::ARCH.to_owned());
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get());
    let memory = read("/proc/meminfo")
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))
        .and_then(|rest| rest.split_whitespace().next()?.parse::<f64>().ok())
        .map(|kib| trf!("{size} GB", size = format!("{:.0}", kib / 1024.0 / 1024.0)))
        .unwrap_or_default();
    let version = context.fuze.version().unwrap_or_default();
    let version = version.trim_start_matches("fuze ");
    vec![
        (tr("System"), format!("Fuze OS {version}")),
        (
            tr("Processor"),
            format!(
                "{processor} · {}",
                crate::i18n::trn("{count} core", "{count} cores", cores)
            ),
        ),
        (tr("Memory"), memory),
        (
            tr("Kernel"),
            format!("Linux {}", read("/proc/sys/kernel/osrelease").trim()),
        ),
        (tr("Mascot"), tr("Didier")),
    ]
}

// MARK: Date & Time

pub fn date_time(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let info = info(context);
    let group = adw::PreferencesGroup::builder()
        .title(tr("Date & Time"))
        .build();
    let automatic = crate::toggle::new(info["network_time"] == true, &context.value("theme"), {
        let (page, context) = (page.clone(), context.clone());
        move |on| {
            let on = on.to_string();
            crate::run(&page, &context, &["system", "network-time", &on], None);
            true
        }
    });
    let automatic = crate::toggle::row(&tr("Set the time automatically"), &automatic);
    automatic.set_subtitle(&tr("From the internet"));
    group.add(&automatic);
    let zones: Vec<String> = context
        .list(&["system", "timezones"])
        .iter()
        .map(|zone| text(zone).to_owned())
        .collect();
    // "Europe/Brussels" reads "Europe · Brussels", underscores as spaces.
    let choices = zones
        .into_iter()
        .map(|zone| {
            let label = zone.replace('_', " ").replace('/', " · ");
            (zone, label)
        })
        .collect();
    group.add(&picker(
        page,
        context,
        &tr("Time zone"),
        choices,
        text(&info["timezone"]),
        "timezone",
    ));
    page.add(&group);
    // How the time reads, after where it is.
    crate::build_page(page, crate::pages::page("datetime").groups, context);
}

// MARK: Language & Region

pub fn languages(context: &Rc<Context>) -> Vec<(String, String)> {
    let Some(languages) = context.fetch(&["system", "languages"]) else {
        return Vec::new();
    };
    let mut choices: Vec<(String, String)> = languages["languages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|language| {
            (
                text(&language["code"]).to_owned(),
                text(&language["name"]).to_owned(),
            )
        })
        .collect();
    choices.insert(0, ("system".into(), tr("Follow the system language")));
    choices
}

pub fn language(page: &adw::PreferencesPage, context: &Rc<Context>) {
    crate::build_page(page, crate::pages::page("language").groups, context);
    let group = adw::PreferencesGroup::new();
    let Some(formats) = context.fetch(&["system", "locales"]) else {
        return;
    };
    // "French (Belgium)", never "fr_BE.UTF-8".
    let choices = formats["locales"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|locale| {
            (
                text(&locale["code"]).to_owned(),
                text(&locale["name"]).to_owned(),
            )
        })
        .collect();
    group.add(&picker(
        page,
        context,
        &tr("Regional formats"),
        choices,
        text(&formats["locale"]),
        "locale",
    ));
    page.add(&group);
}

// MARK: Energy

pub fn energy(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let info = info(context);
    let label = |profile: &str| match profile {
        "power-saver" => tr("Power saver"),
        "balanced" => tr("Balanced"),
        "performance" => tr("Performance"),
        other => other.to_owned(),
    };
    let choices = info["power_profiles"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|profile| (text(profile).to_owned(), label(text(profile))))
        .collect();
    let group = adw::PreferencesGroup::new();
    let row = picker(
        page,
        context,
        &tr("Power mode"),
        choices,
        text(&info["power_profile"]),
        "power-profile",
    );
    row.set_subtitle(&tr(
        "Performance uses more power, power saver lasts longer on battery",
    ));
    group.add(&row);
    page.add(&group);
    crate::build_page(page, crate::pages::page("energy").groups, context);
}
