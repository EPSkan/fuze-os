//! Wallpapers: a library of pictures and looping videos the user added, and which one shows on the
//! desktop (one for every mode or one per mode, the same on every screen or one per screen) and on
//! the lock screen. The library is the user's own folder, so a file stays when its original moves.
//! Fuze's own wallpapers come in pairs, a folder holding `light.jpg` and `dark.jpg`: one choice
//! that follows the mode, as macOS's dynamic wallpapers.

use fuze::{i18n::tr, tr as trf};
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use clap::Subcommand;
use serde_json::{Value as Json, json};

use crate::config;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp"];
const VIDEOS: &[&str] = &["mp4", "webm", "mkv", "mov"];

/// Where a wallpaper shows, and the setting that holds it.
const SLOTS: &[(&str, &str)] = &[
    ("desktop", "appearance.wallpaper"),
    ("dark", "appearance.wallpaper_dark"),
    ("lock", "lock.wallpaper"),
];

/// The slot a setting holds the wallpaper of, if it holds one.
pub fn slot(key: &str) -> Option<&'static str> {
    SLOTS
        .iter()
        .find(|(_, slot_key)| *slot_key == key)
        .map(|(name, _)| *name)
}

#[derive(Subcommand)]
pub enum WallpaperAction {
    /// The library and what shows where, as JSON.
    List,
    /// Copy a picture or a video into the library; prints the copy's path.
    Add { file: PathBuf },
    /// Show a library file in a slot (`desktop`, `dark`, `lock`).
    Set {
        slot: String,
        path: String,
        /// Only on this screen (its key in `fuze displays list`), for wallpaper_per_screen.
        #[arg(long)]
        screen: Option<String>,
    },
    /// Delete a file from the library; a slot that showed it goes back to its default.
    Remove { path: String },
}

/// Each screen's own wallpapers: `{ output, wallpaper, wallpaper_dark }`, one per screen.
const SCREENS: &str = "appearance.wallpaper_screens";

/// The screen list with `field` of `output` set to `path`, the screen added if new.
pub fn with_screen(screens: &[Json], output: &str, field: &str, path: &str) -> Vec<Json> {
    let mut screens = screens.to_vec();
    match screens.iter_mut().find(|screen| screen["output"] == output) {
        Some(screen) => screen[field] = json!(path),
        None => {
            let mut screen = json!({ "output": output, "wallpaper": "", "wallpaper_dark": "" });
            screen[field] = json!(path);
            screens.push(screen);
        }
    }
    screens
}

pub fn library() -> PathBuf {
    fuze::xdg_dir("XDG_DATA_HOME", ".local/share").join("fuze/wallpapers")
}

/// Fuze's own wallpapers: folders of a light and a dark picture, shipped with the system.
pub fn shipped() -> Vec<PathBuf> {
    pairs(&fuze::i18n::share_path().join("wallpapers"))
}

/// The folders of `dir` that hold a light and a dark picture, by name.
pub fn pairs(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.join("light.jpg").is_file() && path.join("dark.jpg").is_file())
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

/// "picture", "video", or None for a file that is neither.
pub fn kind(path: &Path) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?.to_lowercase();
    if PICTURES.contains(&extension.as_str()) {
        Some("picture")
    } else if VIDEOS.contains(&extension.as_str()) {
        Some("video")
    } else {
        None
    }
}

/// A video's still, shown in Settings: the file's name with `.thumb.jpg` after it.
pub fn thumbnail(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".thumb.jpg");
    path.with_file_name(name)
}

/// The library's wallpapers, newest first (their names start with the time they were added).
pub fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| !path.to_string_lossy().ends_with(".thumb.jpg"))
                .filter(|path| kind(path).is_some())
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files.reverse();
    files
}

pub fn run(action: WallpaperAction) -> Result {
    let store = config::Store::from_env();
    let dir = library();
    match action {
        WallpaperAction::List => {
            let shipped = shipped().into_iter().map(|path| {
                json!({
                    "path": path,
                    "kind": "pair",
                    "thumbnail": path.join("light.jpg"),
                    "thumbnail_dark": path.join("dark.jpg"),
                })
            });
            let library: Vec<Json> = shipped
                .chain(entries(&dir).iter().map(|path| {
                    let video = kind(path) == Some("video");
                    json!({
                        "path": path,
                        "kind": kind(path),
                        "thumbnail": if video { thumbnail(path) } else { path.clone() },
                    })
                }))
                .collect();
            let mut shown = serde_json::Map::new();
            for (slot, key) in SLOTS {
                shown.insert((*slot).into(), store.get(key)?);
            }
            let screens = store.get(SCREENS)?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &json!({ "library": library, "shown": shown, "screens": screens })
                )?
            );
        }
        WallpaperAction::Add { file } => {
            let kind = kind(&file).ok_or(tr(
                "a wallpaper is a picture (PNG, JPEG, WebP) or a video (MP4, WebM, MKV, MOV)",
            ))?;
            std::fs::create_dir_all(&dir)?;
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis();
            let name = file
                .file_name()
                .ok_or(tr("no file name"))?
                .to_string_lossy();
            let copy = dir.join(format!("{stamp}-{name}"));
            std::fs::copy(&file, &copy).map_err(|error| format!("{}: {error}", file.display()))?;
            if kind == "video" {
                // One frame a second in, for Settings: it never plays videos itself.
                let made = Process::new("ffmpeg")
                    .args(["-loglevel", "error", "-y", "-ss", "1", "-i"])
                    .arg(&copy)
                    .args(["-frames:v", "1", "-vf", "scale=640:-2"])
                    .arg(thumbnail(&copy))
                    .status();
                if !made.is_ok_and(|status| status.success()) {
                    std::fs::remove_file(&copy)?;
                    return Err(
                        trf!("{path}: not a video Fuze can play", path = file.display()).into(),
                    );
                }
            }
            println!("{}", copy.display());
        }
        WallpaperAction::Set { slot, path, screen } => {
            let key = SLOTS
                .iter()
                .find(|(name, _)| *name == slot)
                .map(|(_, key)| *key)
                .ok_or_else(|| trf!("no wallpaper slot '{slot}': desktop, dark or lock", slot))?;
            let known = entries(&dir).contains(&PathBuf::from(&path))
                || shipped().contains(&PathBuf::from(&path));
            if !known {
                return Err(trf!("'{path}' is not in the wallpaper library", path).into());
            }
            let changed = match screen {
                Some(output) => {
                    let field = match slot.as_str() {
                        "desktop" => "wallpaper",
                        "dark" => "wallpaper_dark",
                        _ => {
                            return Err(
                                tr("the lock screen has one wallpaper for every screen").into()
                            );
                        }
                    };
                    let screens = with_screen(&store.list(SCREENS)?, &output, field, &path);
                    store.set_tables(SCREENS, &screens)?
                }
                None => store.set(key, &path)?,
            };
            crate::notify(&[changed]);
        }
        WallpaperAction::Remove { path } => {
            let path = PathBuf::from(path);
            if !entries(&dir).contains(&path) {
                return Err(trf!(
                    "'{path}' is not in the wallpaper library",
                    path = path.display()
                )
                .into());
            }
            let gone = path.to_string_lossy().into_owned();
            let mut changed = Vec::new();
            for (_, key) in SLOTS {
                if store.get(key)?.as_str() == Some(&gone) {
                    changed.push(store.reset(key)?);
                }
            }
            let mut screens = store.list(SCREENS)?;
            if screens.iter().any(|screen| {
                screen["wallpaper"] == gone.as_str() || screen["wallpaper_dark"] == gone.as_str()
            }) {
                for screen in &mut screens {
                    for field in ["wallpaper", "wallpaper_dark"] {
                        if screen[field] == gone.as_str() {
                            screen[field] = json!("");
                        }
                    }
                }
                changed.push(store.set_tables(SCREENS, &screens)?);
            }
            std::fs::remove_file(&path)?;
            let _ = std::fs::remove_file(thumbnail(&path));
            crate::notify(&changed);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_wallpapers_are_folders_of_a_light_and_a_dark_picture() {
        let dir = tempfile::tempdir().unwrap();
        for (folder, files) in [
            ("stairs", &["light.jpg", "dark.jpg"][..]),
            ("half", &["light.jpg"][..]),
        ] {
            std::fs::create_dir(dir.path().join(folder)).unwrap();
            for file in files {
                std::fs::write(dir.path().join(folder).join(file), "").unwrap();
            }
        }
        assert_eq!(pairs(dir.path()), [dir.path().join("stairs")]);
    }

    #[test]
    fn a_screen_keeps_its_own_wallpaper() {
        let screens = with_screen(&[], "DP-1", "wallpaper", "/w/sea.jpg");
        assert_eq!(
            screens,
            [json!({ "output": "DP-1", "wallpaper": "/w/sea.jpg", "wallpaper_dark": "" })]
        );
        let screens = with_screen(&screens, "DP-1", "wallpaper_dark", "/w/night.mp4");
        let screens = with_screen(&screens, "HDMI-A-1", "wallpaper", "");
        assert_eq!(screens.len(), 2);
        assert_eq!(screens[0]["wallpaper"], "/w/sea.jpg");
        assert_eq!(screens[0]["wallpaper_dark"], "/w/night.mp4");
    }

    #[test]
    fn the_library_lists_pictures_and_videos_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        for name in [
            "1-sea.jpg",
            "2-loop.mp4",
            "2-loop.mp4.thumb.jpg",
            "3-notes.txt",
        ] {
            std::fs::write(dir.path().join(name), "").unwrap();
        }
        let names: Vec<String> = entries(dir.path())
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["2-loop.mp4", "1-sea.jpg"]);
        assert_eq!(kind(Path::new("a.MOV")), Some("video"));
        assert_eq!(kind(Path::new("a.webp")), Some("picture"));
        assert_eq!(
            thumbnail(Path::new("/w/2-loop.mp4")),
            Path::new("/w/2-loop.mp4.thumb.jpg")
        );
    }
}
