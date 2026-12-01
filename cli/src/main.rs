mod accounts;
mod activity;
mod appearance;
mod apps;
mod autostart;
mod bluetooth;
mod catalog;
mod clipboard;
mod didier;
mod displays;
mod dock;
mod greeting;
mod i18n_cli;
mod icon_font;
mod installer;
mod launcher;
mod lua;
mod media;
mod modes;
mod network;
mod pads;
mod schedule;
mod session;
mod sound;
mod system;
mod tool;
mod update;
mod users;
mod wallpaper;
mod windows;

use fuze::{config, contrast, glyphs};
use fuze::{i18n::tr, tr as trf};
pub(crate) use tool::{output, status};

use std::env;
use std::process::{Command as Process, ExitCode, Stdio};

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};

const WATCH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Parser)]
#[command(
    name = "fuze",
    version,
    about = "Settings, updates and system tasks for Fuze OS"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum AppearanceAction {
    /// Switch light and dark on their own (appearance.mode_auto): at sunrise and sunset, or at
    /// appearance.light_from and dark_from. A user timer runs it every minute.
    Schedule,
}

#[derive(Subcommand)]
enum Command {
    /// Connected Google, iCloud and Microsoft accounts.
    Accounts {
        #[arg(long, global = true)]
        json: bool,
        #[command(subcommand)]
        action: accounts::AccountsAction,
    },
    /// Cached calendar events.
    Calendar {
        #[arg(long, global = true)]
        json: bool,
        #[command(subcommand)]
        action: accounts::CalendarAction,
    },
    /// Synced contacts and online edits.
    Contacts {
        #[arg(long, global = true)]
        json: bool,
        #[command(subcommand)]
        action: accounts::ContactsAction,
    },
    /// Translation tools shared by the desktop and installer.
    I18n {
        #[command(subcommand)]
        action: i18n_cli::I18nAction,
    },
    /// Open the installer, discover targets or apply a confirmed installation plan.
    Install {
        #[command(subcommand)]
        action: installer::InstallAction,
    },
    /// Read and change settings. Keys look like `<domain>.<path>`, e.g. `windows.gaps`.
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Push the appearance settings (mode, colors, fonts, cursor, icons) to GTK and Qt apps.
    /// Runs at login and after every settings change.
    Appearance {
        #[command(subcommand)]
        action: Option<AppearanceAction>,
    },
    /// Screens: resolution, scale, arrangement and on/off, per screen.
    Displays {
        #[command(subcommand)]
        action: displays::DisplaysAction,
    },
    /// The apps kept in the dock.
    Dock {
        #[command(subcommand)]
        action: dock::DockAction,
    },
    /// Sound outputs and inputs: which one, how loud.
    Sound {
        #[command(subcommand)]
        action: sound::SoundAction,
    },
    /// Wi-Fi and wired networks, through NetworkManager.
    Network {
        #[command(subcommand)]
        action: network::NetworkAction,
    },
    /// Clipboard history: restore, delete or clear previous selections.
    Clipboard {
        #[command(subcommand)]
        action: clipboard::ClipboardAction,
    },
    /// Bluetooth devices, through BlueZ.
    Bluetooth {
        #[command(subcommand)]
        action: bluetooth::BluetoothAction,
    },
    /// The installed apps (shown in menus), as JSON: id, name, window class. Its subcommands
    /// install and remove the optional apps.
    Apps {
        #[command(subcommand)]
        action: Option<catalog::AppsAction>,
    },
    /// Apps that open at login.
    Autostart {
        #[command(subcommand)]
        action: autostart::AutostartAction,
    },
    /// The font families installed, as JSON.
    Fonts,
    /// Make an installed app (desktop entry id) the one the desktop opens for a role, and the
    /// system's default for what that role opens (links, folders).
    DefaultApp {
        #[arg(value_parser = ["terminal", "files", "browser"])]
        role: String,
        app: String,
    },
    /// The computer: name, clock, language, keyboard layouts, power profile.
    System {
        #[command(subcommand)]
        action: system::SystemAction,
    },
    /// Wallpapers: the library, and what shows on the desktop and the lock screen.
    Wallpaper {
        #[command(subcommand)]
        action: wallpaper::WallpaperAction,
    },
    /// The people's accounts on this computer.
    Users {
        #[command(subcommand)]
        action: users::UsersAction,
    },
    /// What the players play: their album art, as a file.
    Media {
        #[command(subcommand)]
        action: media::MediaAction,
    },
    /// Scratchpads: apps kept off the workspaces, summoned over everything.
    Pads {
        #[command(subcommand)]
        action: pads::PadsAction,
    },
    Greeting(greeting::Args),
    #[command(hide = true)]
    Didier,
    /// The session: lock, sleep, log out, restart, shut down.
    Session {
        #[command(subcommand)]
        action: session::SessionAction,
    },
    /// Update the system: a snapshot, the packages, the migrations, then the shell.
    Update,
    /// Work with the active theme.
    Theme {
        #[command(subcommand)]
        action: ThemeAction,
    },
}

#[derive(Subcommand)]
enum ThemeAction {
    /// Check the duotone and contrast rules (themes/contrast.toml) in dark and light.
    Check,
    /// Build the terminal's icon font from glyphs.js, strokes as thick as theme.icon.stroke, and
    /// a list of each glyph's name and character. Used when packaging.
    Icons {
        glyphs: std::path::PathBuf,
        font: std::path::PathBuf,
        map: std::path::PathBuf,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Print the effective value (user override, else default). A bare domain prints the whole domain.
    Get {
        key: String,
        /// Print JSON instead of plain text.
        #[arg(long)]
        json: bool,
    },
    /// Store a user override. The key must exist in the defaults and the value must keep its type.
    Set { key: String, value: String },
    /// Drop a user override so the default applies again.
    Reset { key: String },
    /// Print every domain, merged. Never fails on a broken user file: it is skipped with a warning.
    Export {
        #[arg(long, value_enum, default_value_t = Format::Json)]
        format: Format,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Json,
    Lua,
    // JSON with the theme's colors in Qt's order: what the shell reads.
    Qml,
}

fn main() -> ExitCode {
    if env::args().nth(1).as_deref() == Some("--list-strings") {
        println!("{}", serde_json::json!(i18n_cli::strings()));
        return ExitCode::SUCCESS;
    }
    let matches = match i18n_cli::localized(Cli::command()).try_get_matches() {
        Ok(matches) => matches,
        Err(error) => return i18n_cli::report(error),
    };
    let cli = Cli::from_arg_matches(&matches).expect("clap validated its arguments");
    let result = match cli.command {
        Command::Accounts { action, .. } => accounts::run(action),
        Command::Calendar { action, .. } => accounts::calendar(action),
        Command::Contacts { action, .. } => accounts::contacts(action),
        Command::I18n { action } => i18n_cli::run(action),
        Command::Install { action } => installer::run(action),
        Command::Config { action } => run_config(action),
        Command::Appearance { action: None } => apply_appearance(),
        Command::Appearance {
            action: Some(AppearanceAction::Schedule),
        } => schedule::run(),
        Command::Theme {
            action: ThemeAction::Check,
        } => check_theme(),
        Command::Theme {
            action: ThemeAction::Icons { glyphs, font, map },
        } => build_icons(&glyphs, &font, &map),
        Command::Media { action } => media::run(action),
        Command::Pads { action } => pads::run(action),
        Command::System { action } => system::run(action),
        Command::Clipboard { action } => clipboard::run(action),
        Command::Wallpaper { action } => wallpaper::run(action),
        Command::Users { action } => users::run(action),
        Command::Autostart { action } => autostart::run(action, &data_dirs()),
        Command::Fonts => print_fonts(),
        Command::DefaultApp { role, app } => set_default_app(&role, &app),
        Command::Apps {
            action: Some(action),
        } => catalog::run(action),
        Command::Apps { action: None } => {
            println!("{}", apps::to_json(&apps::installed(&data_dirs())));
            Ok(())
        }
        Command::Displays { action } => displays::run(action),
        Command::Dock { action } => dock::run(action),
        Command::Sound { action } => sound::run(action),
        Command::Network { action } => network::run(action),
        Command::Bluetooth { action } => bluetooth::run(action),
        Command::Greeting(args) => return greeting::run(args),
        Command::Didier => didier::run(),
        Command::Session { action } => session::run(action),
        Command::Update => update::run(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("fuze: {error}");
            ExitCode::FAILURE
        }
    }
}

fn set_default_app(role: &str, app: &str) -> Result<(), Box<dyn std::error::Error>> {
    let app = app.trim_end_matches(".desktop");
    if apps::find(app).is_none() {
        return Err(trf!("no installed app '{app}'", app).into());
    }
    let entry = format!("{app}.desktop");
    let mimes: &[&str] = match role {
        "files" => &["inode/directory"],
        "browser" => &[
            "x-scheme-handler/http",
            "x-scheme-handler/https",
            "text/html",
        ],
        _ => &[],
    };
    if !mimes.is_empty() && !run(&[&["xdg-mime", "default", &entry], mimes].concat()) {
        return Err(trf!("xdg-mime could not make {entry} the default", entry).into());
    }
    notify(&[config::Store::from_env().set(&format!("apps.{role}"), &entry)?]);
    Ok(())
}

fn print_fonts() -> Result<(), Box<dyn std::error::Error>> {
    let output = Process::new("fc-list").args([":", "family"]).output()?;
    let mut families: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        // "Inter,Inter Display" lists one family under several names: the first is it.
        .filter_map(|line| line.split(',').next())
        .map(|family| family.trim().to_owned())
        .filter(|family| !family.is_empty())
        .collect();
    families.sort_by_key(|family| family.to_lowercase());
    families.dedup();
    println!("{}", serde_json::json!(families));
    Ok(())
}

// Where desktop entries live, most specific first (XDG base directory spec).
pub(crate) fn data_dirs() -> Vec<std::path::PathBuf> {
    let home = fuze::xdg_dir("XDG_DATA_HOME", ".local/share");
    let system = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    std::iter::once(home)
        .chain(
            system
                .split(':')
                .filter(|dir| !dir.is_empty())
                .map(std::path::PathBuf::from),
        )
        .collect()
}

pub(crate) fn run(command: &[&str]) -> bool {
    Process::new(command[0])
        .args(&command[1..])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn check_theme() -> Result<(), Box<dyn std::error::Error>> {
    let store = config::Store::from_env();
    let problems = contrast::check_theme(&store.get("theme")?, &store.contrast_rules()?);
    if problems.is_empty() {
        println!(
            "{}",
            tr("theme ok: duotone and contrast hold in dark and light")
        );
        return Ok(());
    }
    for problem in &problems {
        println!("{problem}");
    }
    Err(fuze::i18n::trn(
        "{count} theme rule broken",
        "{count} theme rules broken",
        problems.len(),
    )
    .into())
}

fn build_icons(
    glyphs: &std::path::Path,
    font: &std::path::Path,
    map: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let stroke = config::Store::from_env().number("theme.icon.stroke")?;
    let built = icon_font::build(&glyphs::parse(&std::fs::read_to_string(glyphs)?), stroke)?;
    std::fs::write(font, built.data)?;
    let lines: String = built
        .map
        .iter()
        .map(|(name, character)| format!("{name}\t{character}\n"))
        .collect();
    std::fs::write(map, lines)?;
    Ok(())
}

fn apply_appearance() -> Result<(), Box<dyn std::error::Error>> {
    let store = config::Store::from_env();
    let (all, warnings) = store.export()?;
    for warning in warnings {
        eprintln!(
            "fuze: {}",
            trf!("Ignoring user settings: {warning}", warning)
        );
    }
    appearance::apply(&all, &store.get("theme")?)?;
    Ok(())
}

fn run_config(action: ConfigAction) -> Result<(), Box<dyn std::error::Error>> {
    let store = config::Store::from_env();
    match action {
        ConfigAction::Get { key, json } => {
            let value = store.get(&key)?;
            match (&value, json) {
                (serde_json::Value::String(text), false) => println!("{text}"),
                (_, false) if !value.is_object() && !value.is_array() => println!("{value}"),
                _ => println!(
                    "{}",
                    serde_json::to_string_pretty(&value).expect("JSON values always serialize")
                ),
            }
        }
        ConfigAction::Set { key, value } => {
            // A wallpaper must be in the library first: only `fuze wallpaper set` checks that.
            if let Some(slot) = wallpaper::slot(&key) {
                return Err(trf!(
                    "set '{key}' with `fuze wallpaper set {slot} <path>`",
                    key,
                    slot
                )
                .into());
            }
            system::saved(&store, store.set(&key, &value)?)?;
        }
        ConfigAction::Reset { key } => {
            system::saved(&store, store.reset(&key)?)?;
        }
        ConfigAction::Export { format } => {
            let (mut all, warnings) = store.export()?;
            apps::resolve(&mut all, &apps::installed(&data_dirs()));
            for warning in warnings {
                eprintln!(
                    "fuze: {}",
                    trf!("Ignoring user settings: {warning}", warning)
                );
            }
            // Converted whatever the format: an invalid color fails every consumer alike.
            let mut qt = all["theme"].clone();
            fuze::theme::to_qt(&mut qt)?;
            match format {
                Format::Json => println!("{all}"),
                Format::Lua => print!("{}", lua::chunk(&all)),
                Format::Qml => {
                    all["theme"] = qt;
                    println!("{all}")
                }
            }
        }
    }
    Ok(())
}

// The settings domains the compositor's config reads (rootfs/usr/share/fuze/hypr, checked by a
// test), and those `fuze appearance` turns into app styles. `appearance` picks the palette.
const HYPRLAND_DOMAINS: &[&str] = &[
    "appearance",
    "apps",
    "bindings",
    "displays",
    "hyprland",
    "input",
    "power",
    "scratchpads",
    "theme",
];
const APP_STYLE_DOMAINS: &[&str] = &["appearance", "datetime", "theme"];

// The compositor, the shell and app styles read settings once: tell those that read a changed
// domain to read them again. Reloading Hyprland lays every window out again, which shows as a jolt
// for a setting it does not even read (the dock). Outside a session (a TTY, the installer) there is
// nothing to tell.
pub(crate) fn notify(domains: &[&str]) {
    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() {
        return;
    }
    for (reload, failed) in readers::<(fn() -> bool, _)>(
        domains,
        (
            || run(&["fuze-shell", "ipc", "call", "settings", "reload"]),
            tr("fuze: saved, but the shell did not reload"),
        ),
        (
            || run(&["fuze", "appearance"]),
            tr("fuze: saved, but GTK apps did not reload"),
        ),
        (
            system::reload_hyprland,
            tr("fuze: saved, but Hyprland did not reload"),
        ),
    ) {
        if !reload() {
            eprintln!("{failed}");
        }
    }
}

// Those of the shell, app styles and Hyprland that read one of `domains`. The shell reads them all.
fn readers<R>(domains: &[&str], shell: R, app_styles: R, hyprland: R) -> Vec<R> {
    let read = |list: &[&str]| domains.iter().any(|domain| list.contains(domain));
    [
        (shell, !domains.is_empty()),
        (app_styles, read(APP_STYLE_DOMAINS)),
        (hyprland, read(HYPRLAND_DOMAINS)),
    ]
    .into_iter()
    .filter_map(|(reader, reads)| reads.then_some(reader))
    .collect()
}

/// `watch` of a page or menu that shows the system live: print `listing` now and each time it
/// changes, one JSON line each, until stdin closes. The reader holds stdin: we stop with it, even
/// when it dies without telling us. `tick` runs before each reading (a scan to keep going).
pub(crate) fn watch(
    mut tick: impl FnMut(u32),
    listing: impl Fn() -> Result<serde_json::Value, Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::Write;
    use std::sync::mpsc::{RecvTimeoutError, channel};
    let (closed, stdin_closed) = channel::<()>();
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
        let _ = closed.send(());
    });
    let mut stdout = std::io::stdout();
    let mut shown = serde_json::Value::Null;
    for count in 0.. {
        tick(count);
        let now = listing()?;
        if now != shown {
            writeln!(stdout, "{now}")?;
            stdout.flush()?;
            shown = now;
        }
        if stdin_closed.recv_timeout(WATCH_INTERVAL) != Err(RecvTimeoutError::Timeout) {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
