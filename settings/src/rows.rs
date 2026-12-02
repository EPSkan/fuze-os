//! The rows of Settings and its apps, one per role. A page never builds a row itself
//! (test/lint.d/settings-rows.sh): the same kind of thing reads the same on every page.

use adw::prelude::*;

use crate::glyph::GlyphIcon;
use crate::i18n::tr;

/// A title, and what it says under it if anything: every row starts here, a page adds what it
/// does at its end (a button, a switch, a slider).
pub fn plain(title: &str, subtitle: Option<&str>) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(title)
        .use_markup(false)
        .build();
    if let Some(subtitle) = subtitle.filter(|subtitle| !subtitle.is_empty()) {
        row.set_subtitle(subtitle);
    }
    row
}

/// A fact: its name, its value dimmed at the end, selectable to copy (About, a device's details).
pub fn fact(title: &str, value: &str) -> adw::ActionRow {
    let row = plain(title, None);
    row.add_suffix(
        &gtk::Label::builder()
            .label(value)
            .css_classes(["dim-label"])
            .selectable(true)
            .build(),
    );
    row
}

/// Something to add (a user, a fingerprint): a plus before its words; a click opens what adds it.
pub fn add(title: &str) -> adw::ActionRow {
    let row = plain(title, None);
    row.set_activatable(true);
    row.add_prefix(&GlyphIcon::new("plus", "settings"));
    row
}

/// A page reached from this one: its glyph, its title, a chevron.
pub fn link(title: &str, glyph: &str) -> adw::ActionRow {
    let row = plain(title, None);
    row.set_activatable(true);
    row.add_prefix(&GlyphIcon::new(glyph, "settings"));
    row.add_suffix(&GlyphIcon::new("chevron-right", "settings"));
    row
}

/// One thing a page lists that can be connected (a Wi-Fi network, a Bluetooth device, a wired
/// port): its glyph, a lock in the glyph's corner when it asks a password, its name, its state.
pub fn item(title: &str, glyph: &str, locked: bool, state: Option<String>) -> adw::ActionRow {
    let row = plain(title, state.as_deref());
    let icon = GlyphIcon::new(glyph, "settings");
    if locked {
        icon.set_badge("lock");
    }
    row.add_prefix(&icon);
    row
}

/// The state of a known device or network, under its name in `item`.
pub fn connection(connected: bool) -> String {
    if connected {
        tr("Connected")
    } else {
        tr("Not connected")
    }
}

/// An empty list of things nearby, while the page keeps looking (Wi-Fi, Bluetooth).
pub fn searching() -> adw::ActionRow {
    plain(&tr("Searching…"), None)
}

/// The user's own things nearby (`known` is true), when there are some, then the others. The page
/// looks as long as it shows (`fuze network watch`, `fuze bluetooth watch`): nothing to start,
/// nothing to show while none is found.
pub fn known_and_nearby(
    page: &adw::PreferencesPage,
    things: &[serde_json::Value],
    known: &str,
    (mine_title, nearby_title): (&str, &str),
    row: impl Fn(&serde_json::Value) -> adw::ActionRow,
) {
    let (mine, others): (Vec<_>, Vec<_>) = things.iter().partition(|thing| thing[known] == true);
    let group = |title: &str, things: Vec<&serde_json::Value>| {
        let group = adw::PreferencesGroup::builder().title(title).build();
        for thing in things {
            group.add(&row(thing));
        }
        page.add(&group);
        group
    };
    if !mine.is_empty() {
        group(mine_title, mine);
    }
    let searching = others.is_empty();
    let nearby = group(nearby_title, others);
    if searching {
        nearby.add(&self::searching());
    }
}

/// Empty a page built from the system, before filling it again with what is there now.
pub fn clear(page: &adw::PreferencesPage) {
    fn collect(child: Option<gtk::Widget>, groups: &mut Vec<adw::PreferencesGroup>) {
        let mut child = child;
        while let Some(current) = child {
            match current.clone().downcast::<adw::PreferencesGroup>() {
                Ok(group) => groups.push(group),
                Err(other) => collect(other.first_child(), groups),
            }
            child = current.next_sibling();
        }
    }
    let mut groups = Vec::new();
    collect(page.first_child(), &mut groups);
    for group in groups {
        page.remove(&group);
    }
}
