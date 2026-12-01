//! Settings, validation and translations shared by the command and Settings app.

pub mod i18n;
pub mod rules;

pub mod config;
pub mod contrast;
pub mod glyphs;
mod motion;
mod sizes;
pub mod theme;

mod plurals;

use crate::tr as trf;

/// An XDG base directory: `$var`, or `fallback` in the home folder when it is unset or empty.
pub fn xdg_dir(var: &str, fallback: &str) -> std::path::PathBuf {
    std::env::var_os(var)
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(fallback)
        })
}

/// Replaces `path` through a rename: neither a crash nor a reader ever sees half a file. `private`
/// keeps it to its owner.
pub fn write_atomic(path: &std::path::Path, bytes: &[u8], private: bool) -> std::io::Result<()> {
    use std::{fs, io::Write, os::unix::fs::OpenOptionsExt};
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(if private { 0o600 } else { 0o666 })
            .open(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    let _ = fs::remove_file(temporary);
    result
}

pub fn json_str<'a>(value: &'a serde_json::Value, path: &str) -> Result<&'a str, String> {
    value
        .pointer(path)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| trf!("missing setting {path}", path))
}

pub fn json_f64(value: &serde_json::Value, path: &str) -> Result<f64, String> {
    value
        .pointer(path)
        .and_then(serde_json::Value::as_f64)
        .ok_or_else(|| trf!("missing setting {path}", path))
}
