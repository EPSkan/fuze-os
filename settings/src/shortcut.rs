//! A shortcut row: it shows the keys, and recording a new one is pressing it. While recording,
//! Hyprland runs a submap without the desktop's shortcuts (binds.lua), so Super+Space reaches
//! this window instead of opening a terminal.

use std::rc::Rc;

use adw::prelude::*;
use gtk::gdk;

use crate::Context;
use crate::controls::CONFIRMED;
use crate::i18n::tr;
use crate::pages::{Control, PAGES, Row};

/// Letters and digits by physical key, as keys.lua reads them: each US row of keys, from the XKB
/// keycode of its first key.
const ROWS: [(u32, &str); 4] = [
    (10, "1234567890"),
    (24, "QWERTYUIOP"),
    (38, "ASDFGHJKL"),
    (52, "ZXCVBNM"),
];

fn codes() -> impl Iterator<Item = (u32, char)> {
    ROWS.iter()
        .flat_map(|(first, keys)| (*first..).zip(keys.chars()))
}

/// The settings form of a key press, "SUPER + SHIFT + W"; `None` for a modifier alone or a key
/// without any modifier (it would fire while typing).
pub fn combo(keycode: u32, keyval: gdk::Key, modifiers: gdk::ModifierType) -> Option<String> {
    let key = codes()
        .find(|(code, _)| *code == keycode)
        .map(|(_, name)| name.to_string())
        .or_else(|| {
            let name = keyval.name()?.to_string();
            let modifier_only = [
                "Shift",
                "Control",
                "Alt",
                "Super",
                "Meta",
                "Hyper",
                "ISO_Level3",
            ]
            .iter()
            .any(|prefix| name.starts_with(prefix));
            (!modifier_only).then(|| {
                if name == "space" {
                    "Space".into()
                } else {
                    name
                }
            })
        })?;
    let mut parts: Vec<&str> = Vec::new();
    for (mask, name) in [
        (gdk::ModifierType::SUPER_MASK, "SUPER"),
        (gdk::ModifierType::CONTROL_MASK, "CTRL"),
        (gdk::ModifierType::ALT_MASK, "ALT"),
        (gdk::ModifierType::SHIFT_MASK, "SHIFT"),
    ] {
        if modifiers.contains(mask) {
            parts.push(name);
        }
    }
    let function_key = key.starts_with('F') && key[1..].parse::<u8>().is_ok();
    if parts.is_empty() && !function_key && key != "Print" {
        return None;
    }
    parts.push(&key);
    Some(parts.join(" + "))
}

/// GTK's drawing of a shortcut ("<Super><Shift>z"), with the letter printed on this keyboard's
/// key: settings name it at its US place (W), an AZERTY keyboard shows Z there.
fn accelerator(text: &str) -> String {
    text.split(" + ")
        .map(|part| match part {
            "SUPER" => "<Super>".to_owned(),
            "CTRL" => "<Control>".to_owned(),
            "ALT" => "<Alt>".to_owned(),
            "SHIFT" => "<Shift>".to_owned(),
            key if key.chars().count() == 1 => printed(key),
            "Space" => "space".to_owned(),
            // Other keys keep their XKB name ("Tab", "BackSpace"), as GTK reads them.
            key => key.to_owned(),
        })
        .collect()
}

/// The key at a letter's US place, as this keyboard prints it. Digits stay digits: their keys
/// carry them on every layout, under the symbols an AZERTY one types first.
fn printed(key: &str) -> String {
    let place = codes().find(|(_, name)| name.to_string().eq_ignore_ascii_case(key));
    let local = place
        .filter(|_| !key.chars().all(|c| c.is_ascii_digit()))
        .and_then(|(code, _)| gdk::Display::default()?.map_keycode(code))
        .and_then(|keys| {
            keys.into_iter()
                .find(|(key, _)| key.group() == 0 && key.level() == 0)
                .and_then(|(_, keyval)| keyval.name())
        });
    local.map_or_else(|| key.to_lowercase(), |name| name.to_string())
}

/// A shortcut as people read it, "Super+Z" on an AZERTY keyboard for "SUPER + W".
pub fn label(text: &str) -> String {
    gtk::accelerator_parse(accelerator(text))
        .map(|(keyval, modifiers)| gtk::accelerator_get_label(keyval, modifiers).to_string())
        .unwrap_or_else(|| text.to_owned())
}

/// What already answers to these keys: another shortcut row, or the main modifier with a digit
/// (workspaces, binds.lua). `shortcuts` holds every shortcut row's current keys.
fn taken_by(
    keys: &str,
    row: &Row,
    shortcuts: &[(&'static Row, String)],
    modifier: &str,
) -> Option<String> {
    let workspace = (1..=9).any(|digit| {
        keys == format!("{modifier} + {digit}") || keys == format!("{modifier} + SHIFT + {digit}")
    });
    if workspace {
        return Some(tr("Workspaces"));
    }
    shortcuts
        .iter()
        .find(|(other, current)| other.key != row.key && current == keys)
        .map(|(other, _)| tr(other.title))
}

fn submap(name: &str) {
    let _ = std::process::Command::new("hyprctl")
        .args(["dispatch", &format!("hl.dsp.submap(\"{name}\")")])
        .output();
}

pub fn row(row: &'static Row, context: &Rc<Context>) -> gtk::Widget {
    let widget = crate::rows::plain(&tr(row.title), Some(&tr(row.subtitle)));
    widget.set_activatable(true);
    let keys = gtk::ShortcutLabel::builder()
        .valign(gtk::Align::Center)
        .build();
    let show = {
        let keys = keys.clone();
        move |text: &str| {
            keys.set_accelerator(&accelerator(text));
            keys.set_disabled_text(&tr("None"));
        }
    };
    show(context.value(row.key).as_str().unwrap_or_default());
    widget.add_suffix(&keys);
    let context = context.clone();
    widget.connect_activated(move |widget| record(widget, row, &context, show.clone()));
    widget.upcast()
}

fn record(
    widget: &adw::ActionRow,
    row: &'static Row,
    context: &Rc<Context>,
    show: impl Fn(&str) + Clone + 'static,
) {
    let pressed = gtk::Label::builder()
        .label(tr("Press the new shortcut"))
        .css_classes(["title-3"])
        .build();
    let dialog = crate::controls::confirm(
        &tr(row.title),
        &tr("Save"),
        adw::ResponseAppearance::Suggested,
    );
    dialog.set_extra_child(Some(&pressed));
    dialog.set_response_enabled(CONFIRMED, false);
    let chosen = Rc::new(std::cell::RefCell::new(String::new()));
    let shortcuts: Vec<(&'static Row, String)> = PAGES
        .iter()
        .flat_map(|page| page.groups)
        .flat_map(|group| group.rows)
        .filter(|other| matches!(other.control, Control::Shortcut))
        .map(|other| {
            let keys = context
                .value(other.key)
                .as_str()
                .unwrap_or_default()
                .to_owned();
            (other, keys)
        })
        .collect();
    let modifier = context
        .value("bindings.modifier")
        .as_str()
        .unwrap_or("SUPER")
        .to_owned();
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed({
        let (dialog, pressed, chosen) = (dialog.clone(), pressed.clone(), chosen.clone());
        move |_, keyval, keycode, modifiers| {
            if let Some(text) = combo(keycode, keyval, modifiers) {
                let taken = taken_by(&text, row, &shortcuts, &modifier);
                match &taken {
                    Some(other) => {
                        pressed.set_label(&format!("{text}\n{} {other}", tr("Already used by:")))
                    }
                    None => pressed.set_label(&text),
                }
                dialog.set_response_enabled(CONFIRMED, taken.is_none());
                chosen.replace(text);
            }
            gtk::glib::Propagation::Stop
        }
    });
    dialog.add_controller(keys);
    submap("fuze-capture");
    let context = context.clone();
    dialog.connect_response(None, move |_, response| {
        submap("reset");
        if response == CONFIRMED && context.store(row.key, &chosen.borrow()) {
            show(&chosen.borrow());
        }
    });
    dialog.present(Some(widget));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_in_use_are_refused() {
        let rows: Vec<&'static Row> = PAGES
            .iter()
            .flat_map(|page| page.groups)
            .flat_map(|group| group.rows)
            .filter(|row| {
                row.key.starts_with("bindings.close") || row.key.starts_with("bindings.lock")
            })
            .collect();
        let (close, lock) = (rows[0], rows[1]);
        let shortcuts = [
            (close, "SUPER + BackSpace".to_owned()),
            (lock, "SUPER + L".to_owned()),
        ];
        assert_eq!(
            taken_by("SUPER + L", close, &shortcuts, "SUPER"),
            Some(tr(lock.title))
        );
        assert_eq!(
            taken_by("SUPER + BackSpace", close, &shortcuts, "SUPER"),
            None
        );
        assert!(taken_by("SUPER + SHIFT + 3", close, &shortcuts, "SUPER").is_some());
        assert_eq!(taken_by("SUPER + K", close, &shortcuts, "SUPER"), None);
    }

    #[test]
    fn presses_read_as_the_settings_write_them() {
        let super_shift = gdk::ModifierType::SUPER_MASK | gdk::ModifierType::SHIFT_MASK;
        // The physical W key, whatever letter the layout prints on it.
        assert_eq!(
            combo(25, gdk::Key::z, super_shift).as_deref(),
            Some("SUPER + SHIFT + W")
        );
        assert_eq!(
            combo(65, gdk::Key::space, gdk::ModifierType::SUPER_MASK).as_deref(),
            Some("SUPER + Space")
        );
        assert_eq!(
            combo(133, gdk::Key::Super_L, gdk::ModifierType::SUPER_MASK),
            None
        );
        assert_eq!(combo(38, gdk::Key::a, gdk::ModifierType::empty()), None);
        assert_eq!(
            combo(67, gdk::Key::F1, gdk::ModifierType::empty()).as_deref(),
            Some("F1")
        );
        assert_eq!(
            combo(107, gdk::Key::Print, gdk::ModifierType::empty()).as_deref(),
            Some("Print")
        );
    }

    #[test]
    fn letters_and_digits_keep_their_us_keycodes() {
        let named: Vec<String> = (0..256)
            .filter_map(|code| {
                // A modifier keyval names nothing, so only the table answers.
                let text = combo(code, gdk::Key::Shift_L, gdk::ModifierType::SUPER_MASK)?;
                Some(format!("{code}{}", text.strip_prefix("SUPER + ")?))
            })
            .collect();
        assert_eq!(
            named.join(" "),
            "101 112 123 134 145 156 167 178 189 190 \
             24Q 25W 26E 27R 28T 29Y 30U 31I 32O 33P \
             38A 39S 40D 41F 42G 43H 44J 45K 46L \
             52Z 53X 54C 55V 56B 57N 58M"
        );
    }
}
