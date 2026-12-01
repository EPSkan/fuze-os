//! The scratchpad list (`scratchpads.pads`): adding, removing, and turning a window into a pad.
//! Pure functions over the list; reading and writing it is the store's job.

use fuze::{i18n::tr, tr as trf};
use std::process::Command as Process;

use clap::Subcommand;

use serde_json::{Value as Json, json};

fn name_of(pad: &Json) -> &str {
    pad.get("name").and_then(Json::as_str).unwrap_or_default()
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The list with one more pad. `class` is the exact window class, compared without case.
pub fn add(pads: &[Json], name: &str, app: &str, class: &str) -> Result<Vec<Json>, String> {
    if !valid_name(name) {
        return Err(trf!(
            "pad name '{name}': use lowercase letters, digits and -",
            name
        ));
    }
    if app.is_empty() || class.is_empty() {
        return Err(tr("a pad needs an app and a window class"));
    }
    if pads.iter().any(|pad| name_of(pad) == name) {
        return Err(trf!("there is already a pad named '{name}'", name));
    }
    let mut list = pads.to_vec();
    list.push(json!({ "name": name, "app": app, "class": class }));
    Ok(list)
}

pub fn remove(pads: &[Json], name: &str) -> Result<Vec<Json>, String> {
    let list: Vec<Json> = pads
        .iter()
        .filter(|pad| name_of(pad) != name)
        .cloned()
        .collect();
    if list.len() == pads.len() {
        return Err(trf!("no pad named '{name}'", name));
    }
    Ok(list)
}

/// A pad name for a window class, unused in the list: "org.gnome.Nautilus" -> "nautilus".
pub fn name_for(pads: &[Json], class: &str) -> String {
    let base: String = class
        .rsplit('.')
        .next()
        .unwrap_or(class)
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let base = base.trim_matches('-');
    let base = if base.is_empty() { "pad" } else { base };
    let taken = |candidate: &str| pads.iter().any(|pad| name_of(pad) == candidate);
    (1..)
        .map(|n| {
            if n == 1 {
                base.to_owned()
            } else {
                format!("{base}-{n}")
            }
        })
        .find(|candidate| !taken(candidate))
        .expect("an unused name always exists")
}

/// The pads as the compositor needs them, worked out on every load and never written: whether
/// their app is installed, and the class its entry declares (a web app's browser window) in place
/// of the stored one.
pub fn resolve(pads: &mut [Json], apps: &[crate::apps::App]) {
    for pad in pads {
        let app = apps.iter().find(|app| pad["app"] == app.id.as_str());
        pad["installed"] = json!(app.is_some());
        if let Some(app) = app.filter(|app| app.class != app.id) {
            pad["class"] = json!(app.class);
        }
    }
}

#[derive(Subcommand)]
pub enum PadsAction {
    /// Print the pads as JSON.
    List,
    /// Add a pad for an installed app, by its desktop entry id: name and class come from it.
    AddApp { app: String },
    /// Remove a pad.
    Remove { name: String },
    /// Turn the focused window's app into a pad, and send the window into it.
    Attach,
}

pub fn run(action: PadsAction) -> Result<(), Box<dyn std::error::Error>> {
    let store = crate::config::Store::from_env();
    let current = store.list("scratchpads.pads")?;
    let updated = match action {
        PadsAction::List => {
            println!("{}", serde_json::to_string_pretty(&current)?);
            return Ok(());
        }
        PadsAction::AddApp { app } => {
            let found =
                crate::apps::find(&app).ok_or_else(|| trf!("no installed app '{app}'", app))?;
            let name = name_for(&current, &found.class);
            add(&current, &name, &found.id, &found.class)?
        }
        PadsAction::Remove { name } => remove(&current, &name)?,
        PadsAction::Attach => {
            let (class, address) = active_window()?;
            let apps = crate::apps::installed(&crate::data_dirs());
            let app = crate::apps::for_class(&apps, &class)
                .map_or_else(|| class.clone(), |app| app.id.clone());
            let name = name_for(&current, &class);
            let list = add(&current, &name, &app, &class)?;
            crate::notify(&[store.set_tables("scratchpads.pads", &list)?]);
            // Reload can change focus and replies before the new pad rules have been applied.
            let attach = format!(
                "fuze.pads.float_or_detach({}, {})",
                serde_json::to_string(&format!("address:{address}"))?,
                serde_json::to_string(&name)?
            );
            crate::run(&["hyprctl", "eval", &attach]);
            return Ok(());
        }
    };
    crate::notify(&[store.set_tables("scratchpads.pads", &updated)?]);
    Ok(())
}

fn active_window() -> Result<(String, String), Box<dyn std::error::Error>> {
    let output = Process::new("hyprctl")
        .args(["activewindow", "-j"])
        .output()?;
    let window: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let class = window
        .get("class")
        .and_then(serde_json::Value::as_str)
        .filter(|class| !class.is_empty())
        .ok_or(tr("no focused window to attach"))?;
    let address = window
        .get("address")
        .and_then(serde_json::Value::as_str)
        .filter(|address| !address.is_empty())
        .ok_or(tr("no focused window address to attach"))?;
    Ok((class.to_owned(), address.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pads() -> Vec<Json> {
        vec![json!({ "name": "music", "app": "spotify", "class": "spotify" })]
    }

    #[test]
    fn add_validates_and_appends() {
        let list = add(&pads(), "files", "org.gnome.Nautilus", "org.gnome.Nautilus").unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[1]["class"], "org.gnome.Nautilus");
        assert!(add(&pads(), "music", "x", "x").is_err());
        assert!(add(&pads(), "Bad Name", "x", "x").is_err());
        assert!(add(&pads(), "ok", "", "x").is_err());
    }

    #[test]
    fn remove_drops_one_pad_or_says_it_is_unknown() {
        assert!(remove(&pads(), "music").unwrap().is_empty());
        assert!(remove(&pads(), "nope").is_err());
    }

    #[test]
    fn names_come_from_the_class_and_never_collide() {
        assert_eq!(name_for(&[], "org.gnome.Nautilus"), "nautilus");
        assert_eq!(name_for(&pads(), "Music"), "music-2");
        assert_eq!(name_for(&[], "..."), "pad");
    }

    #[test]
    fn a_pad_takes_the_class_its_app_declares_and_says_whether_it_is_installed() {
        let app = |id: &str, class: &str| crate::apps::App {
            id: id.into(),
            path: Default::default(),
            name: id.into(),
            class: class.into(),
        };
        let apps = [
            app("spotify-launcher", "brave-open.spotify.com__-Default"),
            app("discord", "discord"),
        ];
        let mut list = vec![
            json!({ "name": "spotify", "app": "spotify-launcher", "class": "spotify" }),
            json!({ "name": "discord", "app": "discord", "class": "Discord" }),
            json!({ "name": "gone", "app": "gone", "class": "gone" }),
        ];
        resolve(&mut list, &apps);
        let got: Vec<_> = list
            .iter()
            .map(|pad| (pad["class"].clone(), pad["installed"].clone()))
            .collect();
        assert_eq!(
            got,
            [
                (json!("brave-open.spotify.com__-Default"), json!(true)),
                (json!("Discord"), json!(true)),
                (json!("gone"), json!(false)),
            ]
        );
    }
}
