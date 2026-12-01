//! Album art a player gives as a web address, fetched once into the cache for the shell to read as
//! a file (ADR 0046): the shell itself never reaches the network.

use fuze::i18n::tr;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::Subcommand;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A cover is a few hundred kilobytes: anything past this is not one.
const MAX_BYTES: u64 = 4 << 20;
const TIMEOUT: Duration = Duration::from_secs(10);
/// Covers kept, the most recent first: enough for a long playlist, a few megabytes at most.
const KEPT: usize = 64;

#[derive(Subcommand)]
pub enum MediaAction {
    /// Fetch a track's album art from its https address into the cache, and print the file's path.
    Artwork { url: String },
}

pub fn run(action: MediaAction) -> Result {
    match action {
        MediaAction::Artwork { url } => {
            let dir = fuze::xdg_dir("XDG_CACHE_HOME", ".cache").join("fuze/artwork");
            println!("{}", artwork(&dir, &url)?.display());
            Ok(())
        }
    }
}

fn artwork(dir: &Path, url: &str) -> Result<PathBuf> {
    if !url.starts_with("https://") {
        return Err(tr("only https album art is fetched").into());
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut hasher);
    let path = dir.join(format!("{:016x}", hasher.finish()));
    if path.exists() {
        return Ok(path);
    }
    // Redirects stay on https: the player chose a secure address, it does not turn into another.
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .timeout(TIMEOUT)
        .build()?;
    let response = client.get(url).send()?.error_for_status()?;
    let mut bytes = Vec::new();
    response.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(tr("the album art is too large").into());
    }
    fs::create_dir_all(dir)?;
    let partial = path.with_extension("part");
    fs::write(&partial, bytes)?;
    fs::rename(&partial, &path)?;
    prune(dir, KEPT)?;
    Ok(path)
}

fn prune(dir: &Path, kept: usize) -> Result {
    let mut files: Vec<_> = fs::read_dir(dir)?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            Some((entry.metadata().ok()?.modified().ok()?, entry.path()))
        })
        .collect();
    files.sort_by_key(|file| std::cmp::Reverse(file.0));
    for (_, path) in files.into_iter().skip(kept) {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_reaches_the_network_and_a_cached_cover_is_read_again() {
        let dir = tempfile::tempdir().unwrap();
        for url in [
            "http://example.org/a.jpg",
            "file:///etc/passwd",
            "ftp://example.org/a",
        ] {
            assert!(artwork(dir.path(), url).is_err());
        }
        let url = "https://i.scdn.co/image/cover";
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        url.hash(&mut hasher);
        let cached = dir.path().join(format!("{:016x}", hasher.finish()));
        fs::write(&cached, b"cover").unwrap();
        assert_eq!(artwork(dir.path(), url).unwrap(), cached);
    }

    #[test]
    fn the_cache_keeps_the_most_recent_covers() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["old", "middle", "new"] {
            fs::write(dir.path().join(name), b"cover").unwrap();
            std::thread::sleep(Duration::from_millis(20));
        }
        prune(dir.path(), 2).unwrap();
        assert!(!dir.path().join("old").exists());
        assert!(dir.path().join("middle").exists() && dir.path().join("new").exists());
    }
}
