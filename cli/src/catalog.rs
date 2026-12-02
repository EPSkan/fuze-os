//! The optional apps (ADR 0047): the catalog lists them, `fuze apps install` and `remove` add
//! and take them away. A packaged app goes through pacman, as root by pkexec (fuze-root), which
//! installs only what the system's catalog lists for it. An app that updates itself is an AppImage
//! in the user's home (ADR 0051): its own updater can replace a file the user owns. A web app is
//! only an entry in the user's home. Removing an app also takes away its pads, its place in the
//! dock, its opening at login, its settings, and gives back the roles it was the default app of.

use fuze::{i18n::tr, tr as trf};
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command as Process;
use std::time::Duration;

use clap::Subcommand;
use serde_json::{Value as Json, json};
use toml_edit::{DocumentMut, Item};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Subcommand)]
pub enum AppsAction {
    /// The optional apps this computer can install, and whether each is installed.
    Catalog {
        #[arg(long)]
        json: bool,
    },
    /// Install an optional app (its desktop entry id, as the catalog names it).
    Install { app: String },
    /// Remove an optional app.
    Remove { app: String },
    /// The packages the catalog installs for an app on this computer, one per line.
    Packages { app: String },
}

#[derive(Debug, PartialEq)]
enum Source {
    Packages(Vec<String>),
    /// The address of the latest AppImage, the same for every release.
    AppImage(String),
    /// The address Brave opens as an app.
    WebApp(String),
}

#[derive(Debug)]
struct Entry {
    app: String,
    name: String,
    class: String,
    /// The pad made for the app when it is installed.
    pad: Option<String>,
    /// A user service run at install, until it ends: the app's own first-launch work.
    service: Option<String>,
    /// The folder of its settings in the user's config directory, removed with it.
    config: Option<String>,
    /// The path of its settings in dconf, reset when it is removed.
    dconf: Option<String>,
    source: Source,
}

pub fn run(action: AppsAction) -> Result {
    let catalog = read(&fuze::i18n::share_path().join("catalog.toml"))?;
    let entries = entries(&catalog, std::env::consts::ARCH);
    let data = fuze::xdg_dir("XDG_DATA_HOME", ".local/share");
    let find = |app: &str| {
        entries
            .iter()
            .find(|entry| entry.app == app)
            .ok_or_else(|| trf!("'{app}' is not an optional app of this computer", app))
    };
    match action {
        AppsAction::Catalog { json } => {
            let listed: Vec<Json> = entries
                .iter()
                .map(|entry| {
                    let installed = match &entry.source {
                        Source::Packages(packages) => installed(packages),
                        Source::AppImage(_) => appimage(&data, &entry.app).exists(),
                        Source::WebApp(_) => desktop_file(&data, &entry.app).exists(),
                    };
                    json!({ "app": entry.app, "name": entry.name, "installed": installed })
                })
                .collect();
            if json {
                println!("{}", Json::Array(listed));
            } else {
                for entry in listed {
                    let mark = if entry["installed"] == true {
                        "installed"
                    } else {
                        ""
                    };
                    println!(
                        "{}\t{}\t{mark}",
                        entry["app"].as_str().unwrap_or_default(),
                        entry["name"].as_str().unwrap_or_default()
                    );
                }
            }
            Ok(())
        }
        AppsAction::Install { app } => {
            let entry = find(&app)?;
            let mut activity =
                crate::activity::Activity::start(&trf!("Installing {name}", name = entry.name));
            match &entry.source {
                // Already there, only the pad is missing: no password asked for nothing.
                Source::Packages(packages) if installed(packages) => {}
                Source::Packages(_) => root("apps-install", &app)?,
                Source::AppImage(url) => {
                    if !install_appimage(&data, entry, url, &mut activity)? {
                        return Ok(());
                    }
                }
                Source::WebApp(url) => write_entry(&data, entry, &format!("brave --app={url}"))?,
            }
            if let Some(service) = &entry.service {
                start(service)?;
            }
            if let Some(name) = &entry.pad {
                add_pad(name, entry)?;
            }
            // The island has said the app is ready before Fuze cheers it.
            drop(activity);
            crate::sound::hear(crate::sound::Event::Installed);
            Ok(())
        }
        AppsAction::Remove { app } => {
            let entry = find(&app)?;
            let activity =
                crate::activity::Activity::start(&trf!("Removing {name}", name = entry.name));
            let mut files = match &entry.source {
                Source::Packages(_) => {
                    root("apps-remove", &app)?;
                    vec![]
                }
                Source::AppImage(_) => vec![appimage(&data, &app), desktop_file(&data, &app)],
                Source::WebApp(_) => vec![desktop_file(&data, &app)],
            };
            files.push(crate::autostart::folder().join(format!("{app}.desktop")));
            for path in files {
                match fs::remove_file(path) {
                    Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                        return Err(error.into());
                    }
                    _ => {}
                }
            }
            forget(&app)?;
            // One folder name, never a path: "" or ".." would name the whole config directory.
            if let Some(folder) = entry
                .config
                .as_deref()
                .filter(|folder| Path::new(folder).file_name() == Some(folder.as_ref()))
            {
                match fs::remove_dir_all(fuze::xdg_dir("XDG_CONFIG_HOME", ".config").join(folder)) {
                    Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                        return Err(error.into());
                    }
                    _ => {}
                }
            }
            // A path of its own: "/" would reset every setting the user has in dconf.
            if let Some(path) = &entry.dconf
                && path.starts_with('/')
                && !path.trim_matches('/').is_empty()
                && !crate::run(&["dconf", "reset", "-f", path])
            {
                return Err(trf!("{program} failed", program = "dconf").into());
            }
            drop(activity);
            crate::sound::hear(crate::sound::Event::Removed);
            Ok(())
        }
        AppsAction::Packages { app } => match &find(&app)?.source {
            Source::Packages(packages) => {
                println!("{}", packages.join("\n"));
                Ok(())
            }
            _ => Err(trf!("'{app}' is not installed with packages", app).into()),
        },
    }
}

fn read(path: &Path) -> Result<DocumentMut> {
    Ok(fs::read_to_string(path)?.parse()?)
}

/// Each app the catalog offers on `arch`. An app is offered on an architecture when it has
/// `packages` for all, a list under that architecture's name, or an `appimage` or a `webapp` for it.
fn entries(catalog: &DocumentMut, arch: &str) -> Vec<Entry> {
    let Some(apps) = catalog.get("apps").and_then(Item::as_array_of_tables) else {
        return Vec::new();
    };
    apps.iter()
        .filter_map(|app| {
            let url = |field| {
                app.get(field)
                    .and_then(|table| table.get(arch))
                    .and_then(Item::as_str)
                    .map(str::to_owned)
            };
            let source = if let Some(url) = url("appimage") {
                Source::AppImage(url)
            } else if let Some(url) = url("webapp") {
                Source::WebApp(url)
            } else {
                let list = app.get("packages").or_else(|| app.get(arch))?.as_array()?;
                Source::Packages(
                    list.iter()
                        .filter_map(|package| package.as_str().map(str::to_owned))
                        .collect(),
                )
            };
            let text = |field| app.get(field).and_then(Item::as_str).map(str::to_owned);
            let id = app.get("app")?.as_str()?.to_owned();
            Some(Entry {
                class: app
                    .get("class")
                    .and_then(Item::as_str)
                    .unwrap_or(&id)
                    .to_owned(),
                name: app.get("name")?.as_str()?.to_owned(),
                pad: text("pad"),
                service: text("service"),
                config: text("config"),
                dconf: text("dconf"),
                app: id,
                source,
            })
        })
        .collect()
}

fn appimage(data: &Path, app: &str) -> PathBuf {
    data.join("fuze/apps").join(format!("{app}.AppImage"))
}

/// Its own entry, under the app's id: it replaces the one of a system package of the same id.
fn desktop_file(data: &Path, app: &str) -> PathBuf {
    data.join("applications").join(format!("{app}.desktop"))
}

fn desktop_entry(entry: &Entry, exec: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={exec}\nIcon={}\nStartupWMClass={}\n",
        entry.name, entry.app, entry.class
    )
}

fn write_entry(data: &Path, entry: &Entry, exec: &str) -> Result {
    let desktop = desktop_file(data, &entry.app);
    fs::create_dir_all(desktop.parent().expect("an applications directory"))?;
    fs::write(desktop, desktop_entry(entry, exec))?;
    Ok(())
}

fn installed(packages: &[String]) -> bool {
    Process::new("pacman")
        .arg("-Q")
        .args(packages)
        .output()
        .is_ok_and(|output| output.status.success())
}

fn add_pad(name: &str, entry: &Entry) -> Result {
    let store = crate::config::Store::from_env();
    let pads = store.list("scratchpads.pads")?;
    if pads.iter().any(|pad| pad["app"] == entry.app.as_str()) {
        return Ok(());
    }
    let class = crate::apps::find(&entry.app).map_or_else(|| entry.class.clone(), |app| app.class);
    let name = crate::pads::name_for(&pads, name);
    let list = crate::pads::add(&pads, &name, &entry.app, &class)?;
    crate::notify(&[store.set_tables("scratchpads.pads", &list)?]);
    Ok(())
}

/// What Fuze keeps of an app outside its own files: its pads, its place in the dock, and the
/// roles it was the default app of, which go back to the system's.
fn forget(app: &str) -> Result {
    let store = crate::config::Store::from_env();
    let mut changed = Vec::new();
    for role in crate::apps::ROLES {
        let key = format!("apps.{role}");
        if store.get(&key)? == format!("{app}.desktop") {
            store.reset(&key)?;
            crate::apps::open_with(role, store.get(&key)?.as_str().unwrap_or_default())?;
            changed.push("apps");
        }
    }
    let pads = store.list("scratchpads.pads")?;
    let kept = without(&pads, |pad| pad["app"] == app);
    if kept.len() < pads.len() {
        changed.push(store.set_tables("scratchpads.pads", &kept)?);
    }
    let pinned = store.list("dock.pinned")?;
    let kept = without(&pinned, |id| id == app);
    if kept.len() < pinned.len() {
        changed.push(store.set("dock.pinned", &Json::Array(kept).to_string())?);
    }
    crate::notify(&changed);
    Ok(())
}

fn without(list: &[Json], gone: impl Fn(&Json) -> bool) -> Vec<Json> {
    list.iter().filter(|item| !gone(item)).cloned().collect()
}

/// False once the user cancelled the download in the island: nothing of it is left.
fn install_appimage(
    data: &Path,
    entry: &Entry,
    url: &str,
    activity: &mut crate::activity::Activity,
) -> Result<bool> {
    let path = appimage(data, &entry.app);
    fs::create_dir_all(path.parent().expect("an apps directory"))?;
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(None)
        .build()?;
    let mut response = client.get(url).send()?.error_for_status()?;
    let total = response.content_length();
    let partial = path.with_extension("part");
    let mut file = fs::File::create(&partial)?;
    let (mut buffer, mut done) = (vec![0; 64 * 1024], 0);
    loop {
        let read = response.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        done += read as u64;
        if total.is_some_and(|total| activity.progress(done, total)) {
            fs::remove_file(&partial)?;
            return Ok(false);
        }
    }
    file.flush()?;
    fs::set_permissions(&partial, fs::Permissions::from_mode(0o755))?;
    fs::rename(&partial, &path)?;
    write_entry(data, entry, &format!("\"{}\" %U", path.display()))?;
    Ok(true)
}

fn start(service: &str) -> Result {
    if Process::new("systemctl")
        .args(["--user", "start", service])
        .status()?
        .success()
    {
        Ok(())
    } else {
        Err(trf!("{program} failed", program = service).into())
    }
}

fn root(action: &str, app: &str) -> Result {
    if Process::new("pkexec")
        .args(["/usr/lib/fuze/fuze-root", action, app])
        .status()?
        .success()
    {
        Ok(())
    } else {
        Err(tr("pacman failed, or the password was refused").into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOG: &str = r#"
[[apps]]
app = "orca-ide"
name = "Orca"
class = "orca"
appimage = { x86_64 = "https://example.org/orca.AppImage" }

[[apps]]
app = "discord"
name = "Discord"
pad = "discord"
class = "brave-discord.com__app-Default"
x86_64 = ["discord"]
webapp = { aarch64 = "https://discord.com/app" }
service = "discord-setup.service"

[[apps]]
app = "example"
name = "Example"
packages = ["example"]
config = "example"
dconf = "/org/example/"
"#;

    #[test]
    fn an_app_is_offered_where_it_has_packages_an_appimage_or_a_web_app() {
        let catalog: DocumentMut = CATALOG.parse().unwrap();
        let ids = |arch| {
            entries(&catalog, arch)
                .into_iter()
                .map(|entry| entry.app)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("x86_64"), ["orca-ide", "discord", "example"]);
        assert_eq!(ids("aarch64"), ["discord", "example"]);
        let all = entries(&catalog, "x86_64");
        assert_eq!(
            all[0].source,
            Source::AppImage("https://example.org/orca.AppImage".into())
        );
        assert_eq!(all[1].source, Source::Packages(vec!["discord".into()]));
        assert_eq!(all[1].pad.as_deref(), Some("discord"));
        assert_eq!(all[1].service.as_deref(), Some("discord-setup.service"));
        assert_eq!((all[2].class.as_str(), &all[2].pad), ("example", &None));
        assert_eq!(all[2].service, None);
        assert_eq!(all[2].config.as_deref(), Some("example"));
        assert_eq!(all[2].dconf.as_deref(), Some("/org/example/"));
        assert_eq!((&all[1].config, &all[1].dconf), (&None, &None));
        assert_eq!(
            entries(&catalog, "aarch64")[0].source,
            Source::WebApp("https://discord.com/app".into())
        );
    }

    #[test]
    fn an_appimage_gets_its_own_entry_under_the_app_id() {
        let catalog: DocumentMut = CATALOG.parse().unwrap();
        let orca = entries(&catalog, "x86_64").remove(0);
        let data = Path::new("/home/a/.local/share");
        assert_eq!(
            desktop_file(data, "orca-ide"),
            Path::new("/home/a/.local/share/applications/orca-ide.desktop")
        );
        let text = desktop_entry(
            &orca,
            &format!("\"{}\" %U", appimage(data, "orca-ide").display()),
        );
        assert!(text.contains("Exec=\"/home/a/.local/share/fuze/apps/orca-ide.AppImage\" %U\n"));
        assert!(text.contains("StartupWMClass=orca\n") && text.contains("Icon=orca-ide\n"));
    }
}
