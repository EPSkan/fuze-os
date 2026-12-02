//! The installed apps, from their desktop entries: what the Settings app offers to pick from
//! (scratchpads, default apps).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fuze::tr as trf;
use serde_json::{Value as Json, json};

/// One app: its desktop entry id and file, its name, and the window class its windows carry.
#[derive(Debug, PartialEq)]
pub struct App {
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub class: String,
}

/// The `[Desktop Entry]` keys of one file; `None` for anything not shown in menus.
fn read(path: &Path) -> Option<App> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut keys = BTreeMap::new();
    let mut in_entry = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry && let Some((key, value)) = line.split_once('=') {
            keys.entry(key.trim()).or_insert(value.trim());
        }
    }
    let hidden = |key: &str| keys.get(key).is_some_and(|value| *value == "true");
    if keys.get("Type") != Some(&"Application") || hidden("NoDisplay") || hidden("Hidden") {
        return None;
    }
    let id = path.file_stem()?.to_str()?.to_owned();
    Some(App {
        name: localized_name(&keys, fuze::i18n::current_language())?.to_owned(),
        class: keys
            .get("StartupWMClass")
            .map_or_else(|| id.clone(), |class| class.to_string()),
        id,
        path: path.to_owned(),
    })
}

fn localized_name<'a>(keys: &BTreeMap<&str, &'a str>, language: &str) -> Option<&'a str> {
    let tag = language.replace('-', "_");
    let mut candidate = tag.as_str();
    loop {
        if let Some(name) = keys.get(format!("Name[{candidate}]").as_str()) {
            return Some(name);
        }
        let Some((parent, _)) = candidate.rsplit_once('_') else {
            return keys.get("Name").copied();
        };
        candidate = parent;
    }
}

/// Every app shown in menus, earlier directories winning (XDG_DATA_DIRS order), by name.
pub fn installed(dirs: &[PathBuf]) -> Vec<App> {
    let mut apps: BTreeMap<String, App> = BTreeMap::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir.join("applications")) else {
            continue;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            if path.extension().is_some_and(|ext| ext == "desktop")
                && let Some(app) = read(&path)
            {
                apps.entry(app.id.clone()).or_insert(app);
            }
        }
    }
    let mut list: Vec<App> = apps.into_values().collect();
    list.sort_by_key(|app| app.name.to_lowercase());
    list
}

/// The roles an installed app can be the default for (`apps.<role>`).
pub const ROLES: [&str; 3] = ["terminal", "files", "browser"];

pub fn set_default(role: &str, app: &str) -> Result<(), Box<dyn std::error::Error>> {
    let app = app.trim_end_matches(".desktop");
    if find(app).is_none() {
        return Err(trf!("no installed app '{app}'", app).into());
    }
    let entry = format!("{app}.desktop");
    open_with(role, &entry)?;
    crate::notify(&[crate::config::Store::from_env().set(&format!("apps.{role}"), &entry)?]);
    Ok(())
}

/// Make a desktop entry the system's default for what a role opens.
pub fn open_with(role: &str, entry: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mimes: &[&str] = match role {
        "files" => &["inode/directory"],
        "browser" => &[
            "x-scheme-handler/http",
            "x-scheme-handler/https",
            "text/html",
        ],
        _ => &[],
    };
    if !mimes.is_empty() && !crate::run(&[&["xdg-mime", "default", entry], mimes].concat()) {
        return Err(trf!("xdg-mime could not make {entry} the default", entry).into());
    }
    Ok(())
}

/// What the compositor needs from the desktop entries, which it never reads: the pads' apps, and
/// the class of the default browser's windows, which a link shows.
pub fn resolve(settings: &mut Json, apps: &[App]) {
    if let Some(list) = settings
        .pointer_mut("/scratchpads/pads")
        .and_then(Json::as_array_mut)
    {
        crate::pads::resolve(list, apps);
    }
    let browser = settings["apps"]["browser"].as_str().unwrap_or_default();
    if let Some(app) = apps
        .iter()
        .find(|app| app.id == browser.trim_end_matches(".desktop"))
    {
        settings["apps"]["browser_class"] = json!(app.class);
    }
}

pub fn find(id: &str) -> Option<App> {
    installed(&crate::data_dirs())
        .into_iter()
        .find(|app| app.id == id)
}

/// The app a window of this class belongs to (ADR 0017): the one whose id is the class, else the
/// one app declaring it (its id when it declares none), case ignored as Hyprland does. A class two
/// apps declare is no one's. The shell applies the same rule (dock.js, app-cases.json).
pub fn for_class<'a>(apps: &'a [App], class: &str) -> Option<&'a App> {
    if let Some(app) = apps.iter().find(|app| app.id == class) {
        return Some(app);
    }
    let mut declared = apps
        .iter()
        .filter(|app| app.class.eq_ignore_ascii_case(class));
    match (declared.next(), declared.next()) {
        (Some(app), None) => Some(app),
        _ => None,
    }
}

pub fn to_json(apps: &[App]) -> Json {
    Json::Array(
        apps.iter()
            .map(|app| json!({ "id": app.id, "name": app.name, "class": app.class }))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_names_keep_regional_variants_and_native_fallback() {
        let keys = BTreeMap::from([
            ("Name", "Settings"),
            ("Name[fr]", "Réglages"),
            ("Name[pt_BR]", "Configurações"),
        ]);
        assert_eq!(localized_name(&keys, "fr-BE"), Some("Réglages"));
        assert_eq!(localized_name(&keys, "pt-BR"), Some("Configurações"));
        assert_eq!(localized_name(&keys, "pt-PT"), Some("Settings"));
        assert_eq!(localized_name(&keys, "en"), Some("Settings"));
    }

    #[test]
    fn the_default_browser_carries_the_class_its_entry_declares() {
        let app = |id: &str, class: &str| App {
            id: id.into(),
            path: PathBuf::new(),
            name: id.into(),
            class: class.into(),
        };
        let apps = [
            app("org.mozilla.firefox", "firefox"),
            app("brave-browser", "brave-browser"),
        ];
        let mut settings = json!({ "apps": { "browser": "org.mozilla.firefox.desktop" } });
        resolve(&mut settings, &apps);
        assert_eq!(settings["apps"]["browser_class"], "firefox");
        let mut settings = json!({ "apps": { "browser": "missing.desktop" } });
        resolve(&mut settings, &apps);
        assert!(settings["apps"].get("browser_class").is_none());
    }

    #[test]
    fn windows_find_their_app_as_the_shell_finds_it() {
        let cases: Json =
            serde_json::from_str(include_str!("../../test/unit.d/shell/app-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let dir = tempfile::tempdir().unwrap();
            std::fs::create_dir(dir.path().join("applications")).unwrap();
            for app in case["apps"].as_array().unwrap() {
                let id = app["id"].as_str().unwrap();
                let mut text = format!("[Desktop Entry]\nType=Application\nName={id}\n");
                if let Some(class) = app["class"].as_str() {
                    text += &format!("StartupWMClass={class}\n");
                }
                if let Some(class) = app["elsewhere"].as_str() {
                    text += &format!("[Desktop Action new]\nName=New\nStartupWMClass={class}\n");
                }
                let path = dir.path().join(format!("applications/{id}.desktop"));
                std::fs::write(path, text).unwrap();
            }
            let apps = installed(&[dir.path().to_path_buf()]);
            let found =
                for_class(&apps, case["window"].as_str().unwrap()).map(|app| app.id.as_str());
            assert_eq!(found, case["expected"].as_str(), "{}", case["case"]);
        }
    }

    #[test]
    fn lists_menu_apps_with_their_class() {
        let home = tempfile::tempdir().unwrap();
        let system = tempfile::tempdir().unwrap();
        for dir in [home.path(), system.path()] {
            std::fs::create_dir(dir.join("applications")).unwrap();
        }
        let write = |dir: &Path, name: &str, text: &str| {
            std::fs::write(dir.join("applications").join(name), text).unwrap()
        };
        write(
            system.path(),
            "foot.desktop",
            "[Desktop Entry]\nType=Application\nName=Foot\n",
        );
        write(
            system.path(),
            "brave-browser.desktop",
            "[Desktop Entry]\nType=Application\nName=Brave\nStartupWMClass=Brave-browser\n[Desktop Action new]\nName=New window\n",
        );
        write(
            system.path(),
            "hidden.desktop",
            "[Desktop Entry]\nType=Application\nName=Hidden\nNoDisplay=true\n",
        );
        // The user's own entry hides the system one.
        write(
            home.path(),
            "foot.desktop",
            "[Desktop Entry]\nType=Application\nName=My terminal\n",
        );
        let apps = installed(&[home.path().to_path_buf(), system.path().to_path_buf()]);
        let names: Vec<&str> = apps.iter().map(|app| app.name.as_str()).collect();
        assert_eq!(names, ["Brave", "My terminal"]);
        assert_eq!(apps[0].class, "Brave-browser");
        assert_eq!(apps[1].class, "foot");
    }
}
