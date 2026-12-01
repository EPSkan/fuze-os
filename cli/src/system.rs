//! The machine as a whole: its name, clock, language, keyboard layouts, power profile.
//! What belongs to the system goes through systemd's own services (hostnamectl, timedatectl),
//! which ask for an administrator's password through the desktop's polkit prompt when needed.

use fuze::tr as trf;
use std::path::PathBuf;
use std::process::Command as Process;

use clap::Subcommand;

use crate::installer::catalog;
use serde_json::{Value as Json, json};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Subcommand)]
pub enum SystemAction {
    /// Name, clock, language and power profile of this computer, as JSON.
    Info,
    /// Rename the computer, as it shows on the network.
    Hostname { name: String },
    /// Every time zone, as JSON.
    Timezones,
    /// Set the time zone (`Europe/Brussels`).
    Timezone { zone: String },
    /// Keep the clock set from the network, or not.
    NetworkTime {
        #[arg(action = clap::ArgAction::Set)]
        on: bool,
    },
    /// The languages the desktop speaks, and the keyboard layouts, as JSON.
    Languages,
    /// Available UTF-8 regional formats, as JSON.
    Locales,
    /// Set regional formats independently of the Fuze interface language.
    Locale { locale: String },
    /// Pick the power profile: `power-saver`, `balanced` or `performance`.
    PowerProfile { profile: String },
}

pub fn run(action: SystemAction) -> Result {
    match action {
        SystemAction::Info => {
            println!("{}", serde_json::to_string_pretty(&info())?);
            Ok(())
        }
        SystemAction::Hostname { name } => {
            valid_hostname(&name)?;
            tool("hostnamectl", &["set-hostname", &name])
        }
        SystemAction::Timezones => {
            let zones = crate::output("timedatectl", &["list-timezones"])?;
            println!("{}", json!(zones.lines().collect::<Vec<_>>()));
            Ok(())
        }
        SystemAction::Timezone { zone } => {
            let zones = crate::output("timedatectl", &["list-timezones"])?;
            if !zones.lines().any(|known| known == zone) {
                return Err(trf!("unknown time zone '{zone}'", zone).into());
            }
            tool("timedatectl", &["set-timezone", &zone])
        }
        SystemAction::NetworkTime { on } => tool("timedatectl", &["set-ntp", &on.to_string()]),
        SystemAction::Languages => {
            let layouts =
                std::fs::read_to_string("/usr/share/X11/xkb/rules/evdev.lst").unwrap_or_default();
            let languages = fuze::i18n::languages()?;
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "language": crate::config::Store::from_env().get("datetime.language")?,
                    "languages": languages,
                    "layouts": keyboard_layouts(&layouts),
                }))?
            );
            Ok(())
        }
        SystemAction::Locales => {
            println!(
                "{}",
                json!({
                    "locale": current_locale(),
                    "locales": catalog::locale_names(&catalog::supported_locales()?)?,
                })
            );
            Ok(())
        }
        SystemAction::Locale { locale } => set_locale(&locale),
        SystemAction::PowerProfile { profile } => {
            if !power_profiles(&profiles_json()).contains(&profile) {
                return Err(trf!("this computer has no power profile '{profile}'", profile).into());
            }
            tool(
                "busctl",
                &[
                    "set-property",
                    POWER,
                    POWER_PATH,
                    POWER,
                    "ActiveProfile",
                    "s",
                    &profile,
                ],
            )?;
            if profile == "performance" {
                crate::sound::hear(crate::sound::Event::Performance);
            }
            Ok(())
        }
    }
}

fn info() -> Json {
    let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
    let timedate = crate::output("timedatectl", &["show"]).unwrap_or_default();
    let field = |name: &str| {
        timedate
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .unwrap_or_default()
            .to_owned()
    };
    let active = crate::output(
        "busctl",
        &["get-property", POWER, POWER_PATH, POWER, "ActiveProfile"],
    )
    .unwrap_or_default();
    json!({
        "hostname": hostname.trim(),
        "timezone": field("Timezone"),
        "network_time": field("NTP") == "yes",
        "language": current_locale(),
        "power_profiles": power_profiles(&profiles_json()),
        // `s "balanced"`
        "power_profile": active.split('"').nth(1).unwrap_or_default(),
    })
}

/// A host name the network accepts (RFC 1123): letters, digits and inner hyphens, 63 at most.
pub fn valid_hostname(name: &str) -> Result {
    let ok = !name.is_empty()
        && name.len() <= 63
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if ok {
        Ok(())
    } else {
        Err(trf!(
            "'{name}' is not a computer name: use letters, digits and - (63 at most)",
            name
        )
        .into())
    }
}

// power-profiles-daemon, over D-Bus: its own tool needs Python modules the base system lacks.
const POWER: &str = "net.hadess.PowerProfiles";
const POWER_PATH: &str = "/net/hadess/PowerProfiles";

fn profiles_json() -> String {
    crate::output(
        "busctl",
        &[
            "--json=short",
            "get-property",
            POWER,
            POWER_PATH,
            POWER,
            "Profiles",
        ],
    )
    .unwrap_or_default()
}

/// The `Profiles` property (`aa{sv}`, as busctl prints it in JSON) -> the profiles this machine
/// offers: a laptop without the driver has no "performance".
pub fn power_profiles(json: &str) -> Vec<String> {
    serde_json::from_str::<Json>(json)
        .ok()
        .and_then(|value| value["data"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|profile| profile["Profile"]["data"].as_str().map(str::to_owned))
        .collect()
}

/// Reload Hyprland, on the layout the keyboard is typing on: a changed keyboard option makes it
/// compile the keymap again, from the first layout.
pub fn reload_hyprland() -> bool {
    let typing = Process::new("hyprctl")
        .args(["devices", "-j"])
        .output()
        .ok()
        .and_then(|output| serde_json::from_slice::<Json>(&output.stdout).ok())
        .and_then(|devices| {
            let keyboards = devices["keyboards"].as_array()?;
            let main = keyboards.iter().find(|keyboard| keyboard["main"] == true)?;
            main["active_layout_index"].as_u64()
        });
    let reloaded = crate::run(&["hyprctl", "reload"]);
    if let Some(index) = typing {
        crate::run(&["hyprctl", "switchxkblayout", "all", &index.to_string()]);
    }
    reloaded
}

/// XKB's evdev.lst -> every keyboard layout with its English name and its variants:
/// `! layout` lines are "code  Name", `! variant` lines "code  layout: Name".
pub fn keyboard_layouts(list: &str) -> Json {
    let mut section = "";
    let mut layouts: Vec<Json> = Vec::new();
    for line in list.lines() {
        if let Some(name) = line.strip_prefix("! ") {
            section = match name.trim() {
                "layout" => "layout",
                "variant" => "variant",
                _ => "",
            };
            continue;
        }
        let line = line.trim();
        let Some((code, rest)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let rest = rest.trim();
        match section {
            "layout" => layouts.push(json!({ "code": code, "name": rest, "variants": [] })),
            "variant" => {
                if let Some((layout, name)) = rest.split_once(": ")
                    && let Some(entry) = layouts.iter_mut().find(|entry| entry["code"] == layout)
                    && let Some(variants) = entry["variants"].as_array_mut()
                {
                    variants.push(json!({ "code": code, "name": name }));
                }
            }
            _ => {}
        }
    }
    Json::Array(layouts)
}

/// Regional formats of the next sessions: this user's choice, else the system's.
fn current_locale() -> String {
    let read = |path: PathBuf| std::fs::read_to_string(path).unwrap_or_default();
    [user_locale_file(), PathBuf::from("/etc/locale.conf")]
        .into_iter()
        .find_map(|path| {
            read(path).lines().find_map(|line| {
                line.strip_prefix("LANG=")
                    .map(|value| value.trim_matches('"').to_owned())
            })
        })
        .unwrap_or_else(|| "en_US.UTF-8".into())
}

/// systemd hands this to every program of the user's sessions (environment.d).
fn user_locale_file() -> PathBuf {
    fuze::xdg_dir("XDG_CONFIG_HOME", ".config")
        .join("environment.d")
        .join("50-fuze-language.conf")
}

/// A setting stored: what reads its domain is told, and the interface language reaches every app.
pub fn saved(store: &crate::config::Store, domain: &str) -> Result {
    if domain == "datetime" {
        share_language(store)?;
    }
    crate::notify(&[domain]);
    Ok(())
}

/// The interface language (datetime.language) for every app, not only Fuze's own surfaces:
/// gettext, Qt and Chromium read LANGUAGE before the locale. Written for the sessions to come
/// (environment.d), and given to the running one for the apps opened from now on.
fn share_language(store: &crate::config::Store) -> Result {
    let language = store.get("datetime.language")?;
    let language = language.as_str().filter(|language| *language != "system");
    let file = user_language_file();
    match language {
        Some(language) => {
            std::fs::create_dir_all(file.parent().expect("a directory"))?;
            std::fs::write(&file, format!("LANGUAGE={language}\n"))?;
            let _ = crate::output(
                "systemctl",
                &["--user", "set-environment", &format!("LANGUAGE={language}")],
            );
        }
        None => {
            match std::fs::remove_file(&file) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(error.into());
                }
                _ => {}
            }
            let _ = crate::output("systemctl", &["--user", "unset-environment", "LANGUAGE"]);
        }
    }
    Ok(())
}

fn user_language_file() -> PathBuf {
    fuze::xdg_dir("XDG_CONFIG_HOME", ".config")
        .join("environment.d")
        .join("50-fuze-interface.conf")
}

fn set_locale(locale: &str) -> Result {
    if !catalog::supported_locales()?
        .iter()
        .any(|known| known == locale)
    {
        return Err(trf!("Unknown regional format '{locale}'", locale).into());
    }
    // Generated once for the whole system, by an administrator (polkit asks).
    let generated = crate::output("locale", &["-a"]).unwrap_or_default();
    let short = locale.replace(".UTF-8", ".utf8");
    if !generated.lines().any(|known| known == short) {
        tool("pkexec", &["/usr/lib/fuze/fuze-root", "locale", locale])?;
    }
    let file = user_locale_file();
    std::fs::create_dir_all(file.parent().expect("a directory"))?;
    std::fs::write(&file, format!("LANG={locale}\n"))?;
    Ok(())
}

/// Run a system tool; its own message is the error.
fn tool(program: &str, args: &[&str]) -> Result {
    crate::output(program, args)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_names_follow_the_network_rules() {
        assert!(valid_hostname("studio-2").is_ok());
        assert!(valid_hostname("").is_err());
        assert!(valid_hostname("-studio").is_err());
        assert!(valid_hostname("le studio").is_err());
        assert!(valid_hostname(&"a".repeat(64)).is_err());
    }

    #[test]
    fn power_profiles_are_read_from_the_daemon() {
        let json = r#"{"type":"aa{sv}","data":[{"Profile":{"type":"s","data":"power-saver"}},{"Profile":{"type":"s","data":"balanced"}}]}"#;
        assert_eq!(power_profiles(json), ["power-saver", "balanced"]);
        assert!(power_profiles("").is_empty());
    }

    #[test]
    fn keyboard_layouts_come_from_their_section() {
        let list = "! model\n  pc105  Generic 105-key PC\n\n! layout\n  us              English (US)\n  fr              French\n\n! variant\n  azerty          fr: French (AZERTY)\n  intl            us: English (US, intl.)\n";
        assert_eq!(
            keyboard_layouts(list),
            json!([
                { "code": "us", "name": "English (US)", "variants": [{ "code": "intl", "name": "English (US, intl.)" }] },
                { "code": "fr", "name": "French", "variants": [{ "code": "azerty", "name": "French (AZERTY)" }] },
            ])
        );
    }
}
