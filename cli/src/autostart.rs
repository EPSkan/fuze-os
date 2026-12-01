//! Apps that open with the session: desktop entries in the user's XDG autostart folder, which the
//! session starts by itself (uwsm runs systemd's XDG autostart generator).

use fuze::tr as trf;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::json;

use crate::apps;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Subcommand)]
pub enum AutostartAction {
    /// The apps that open at login, as JSON.
    List,
    /// Open this installed app (desktop entry id) at every login.
    Add { app: String },
    /// Stop opening it at login.
    Remove { app: String },
}

pub fn folder() -> PathBuf {
    fuze::xdg_dir("XDG_CONFIG_HOME", ".config").join("autostart")
}

/// The ids in an autostart folder that are not turned off (`Hidden=true` is how a user disables a
/// system-wide one).
pub fn listed(dir: &Path) -> Vec<String> {
    let mut ids: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "desktop"))
                .filter(|path| {
                    !std::fs::read_to_string(path)
                        .unwrap_or_default()
                        .lines()
                        .any(|line| line.trim() == "Hidden=true")
                })
                .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
                .collect()
        })
        .unwrap_or_default();
    ids.sort();
    ids
}

pub fn run(action: AutostartAction, dirs: &[PathBuf]) -> Result {
    let dir = folder();
    match action {
        AutostartAction::List => {
            let installed = apps::installed(dirs);
            let list: Vec<_> = listed(&dir)
                .into_iter()
                .map(|id| {
                    let name = installed
                        .iter()
                        .find(|app| app.id == id)
                        .map_or(id.clone(), |app| app.name.clone());
                    json!({ "id": id, "name": name })
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&list)?);
        }
        AutostartAction::Add { app } => {
            // The app's own entry, copied: it opens exactly as from the launcher.
            let source = dirs
                .iter()
                .map(|data| data.join("applications").join(format!("{app}.desktop")))
                .find(|path| path.is_file())
                .ok_or_else(|| trf!("no installed app '{app}'", app))?;
            std::fs::create_dir_all(&dir)?;
            std::fs::copy(source, dir.join(format!("{app}.desktop")))?;
        }
        AutostartAction::Remove { app } => {
            let path = dir.join(format!("{app}.desktop"));
            if !path.is_file() {
                return Err(trf!("'{app}' does not open at login", app).into());
            }
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turned_off_entries_are_not_listed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("foot.desktop"),
            "[Desktop Entry]\nName=Foot\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("spotify.desktop"),
            "[Desktop Entry]\nHidden=true\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("notes.txt"), "").unwrap();
        assert_eq!(listed(dir.path()), ["foot"]);
        assert!(listed(&dir.path().join("missing")).is_empty());
    }
}
