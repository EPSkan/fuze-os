use super::Result;
use fuze::i18n::tr;
use serde_json::{Value as Json, json};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn directory() -> Result<PathBuf> {
    let dir = fuze::xdg_dir("XDG_CACHE_HOME", ".cache").join("fuze/accounts");
    fs::create_dir_all(&dir)?;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
    Ok(dir)
}
pub fn lock(dir: &Path) -> Result<fs::File> {
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(dir.join("lock"))?;
    file.try_lock()
        .map_err(|_| tr("An account operation is already running"))?;
    Ok(file)
}
pub fn path(dir: &Path, id: &str) -> Result<PathBuf> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        return Err(tr("Invalid account identifier").into());
    }
    Ok(dir.join(format!("{id}.json")))
}
pub fn read(dir: &Path, id: &str) -> Result<Json> {
    match fs::read(path(dir, id)?) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Ok(json!({"calendars":[],"events":[],"contacts":[]}))
        }
        Err(e) => Err(e.into()),
    }
}
pub fn write(dir: &Path, id: &str, value: &Json) -> Result<()> {
    Ok(fuze::write_atomic(
        &path(dir, id)?,
        &serde_json::to_vec(value)?,
        true,
    )?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caches_are_private_and_path_traversal_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "test", &json!({"events":[1]})).unwrap();
        assert_eq!(
            fs::metadata(path(dir.path(), "test").unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        assert!(path(dir.path(), "../secret").is_err());
        write(dir.path(), "test", &json!({"events":[2]})).unwrap();
        assert_eq!(read(dir.path(), "test").unwrap()["events"][0], 2);
        let _guard = lock(dir.path()).unwrap();
        assert!(lock(dir.path()).is_err());
    }
}
