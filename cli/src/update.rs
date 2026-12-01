//! `fuze update`, the one update command (AGENTS.md): a snapshot it checks, the packages, the
//! migrations, then the shell restarted. It runs in a terminal, so root steps go through sudo.

use fuze::{i18n::tr, tr as trf};
use std::fs;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// The package servers of the last update: when they change, the databases are fetched again.
const SERVERS_FILE: &str = "/var/lib/fuze/servers";

pub fn run() -> Result {
    use crate::sound::{Event, hear};
    // Fuze's line plays over the first steps instead of holding them up, and ends before the last.
    let line = std::thread::spawn(|| hear(Event::Updating));
    let updated = update();
    let _ = line.join();
    // Over SSH there is no sound to hear: the update is done all the same.
    hear(if updated.is_ok() {
        Event::Update
    } else {
        Event::Failed
    });
    updated
}

fn update() -> Result {
    snapshot()?;
    packages()?;
    migrate(&migrations_dir(), &migrations_done())?;
    // The compositor reads its config once (disable_autoreload): a new one applies now. Outside a
    // session (SSH) there is none to tell, and the next login reads it.
    crate::system::reload_hyprland();
    crate::status("systemctl", &["--user", "try-restart", "fuze-shell"])?;
    println!("{}", tr("The system is up to date."));
    Ok(())
}

/// Snapper with no configuration takes nothing and still exits 0: the snapshot is looked up in
/// the list before any package moves.
fn snapshot() -> Result {
    if crate::output("findmnt", &["-no", "FSTYPE", "/"])?.trim() != "btrfs" {
        println!("{}", tr("No snapshot: / is not on btrfs."));
        return Ok(());
    }
    let number = crate::output(
        "sudo",
        &[
            "snapper",
            "-c",
            "root",
            "create",
            "--description",
            "fuze update",
            "--print-number",
        ],
    )?;
    let number = number.trim();
    let list = crate::output(
        "sudo",
        &["snapper", "-c", "root", "list", "--columns", "number"],
    )?;
    if number.is_empty() || !list.lines().any(|line| line.trim() == number) {
        return Err(tr("no snapshot was taken, nothing was updated").into());
    }
    println!("{}", trf!("Snapshot {number} taken.", number));
    Ok(())
}

/// pacman runs in a system scope: updating systemd re-executes the session's manager, which
/// would kill a pacman left in the terminal's scope halfway through.
fn packages() -> Result {
    // Nobody at a terminal (SSH with a script, a panel) answers pacman's question: it would refuse.
    let unattended: &[&str] = if std::io::stdin().is_terminal() {
        &[]
    } else {
        &["--noconfirm"]
    };
    let pacman = |args: &[&str]| {
        crate::status(
            "sudo",
            &[
                &["systemd-run", "--scope", "--quiet", "pacman"],
                unattended,
                args,
            ]
            .concat(),
        )
    };
    let servers = servers()?;
    if fs::read_to_string(SERVERS_FILE).unwrap_or_default() == servers {
        return pacman(&["-Syu"]);
    }
    // A new server whose databases are not newer would keep the old ones, and every rebuilt
    // package would then fail its checksum: fetch them again, the keyrings first.
    pacman(&["-Syy"])?;
    // The packages that sign others own pacman's keyrings (gnome-keyring is not one).
    let owners = crate::output("pacman", &["-Qqo", "/usr/share/pacman/keyrings"])?;
    let keyrings: Vec<&str> = owners.lines().collect();
    pacman(&[&["-S", "--needed"], keyrings.as_slice()].concat())?;
    pacman(&["-Su"])?;
    let mut tee = Command::new("sudo")
        .args(["install", "-Dm644", "/dev/stdin", SERVERS_FILE])
        .stdin(Stdio::piped())
        .spawn()?;
    tee.stdin
        .take()
        .ok_or(tr("sudo has no stdin"))?
        .write_all(servers.as_bytes())?;
    if !tee.wait()?.success() {
        return Err(trf!("could not write {SERVERS_FILE}", SERVERS_FILE).into());
    }
    Ok(())
}

/// Every repository and its servers, one line each, in pacman.conf's order.
fn servers() -> Result<String> {
    let mut lines = String::new();
    for repo in crate::output("pacman-conf", &["--repo-list"])?.lines() {
        for server in crate::output("pacman-conf", &["--repo", repo, "Server"])?.lines() {
            lines += &format!("{repo} {server}\n");
        }
    }
    Ok(lines)
}

/// Run each migration not run yet, in name order (unix timestamps). One that fails stops the
/// queue and is not marked done: the next update tries it again.
pub fn migrate(dir: &Path, done: &Path) -> Result {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "sh"))
        .collect();
    files.sort();
    fs::create_dir_all(done)?;
    for file in files {
        let name = file.file_name().ok_or(tr("migration without a name"))?;
        if done.join(name).exists() {
            continue;
        }
        // FUZE_PATH comes from environment.d, so only the graphical session has it: an update
        // run over SSH or from a console gives the migrations the path it reads itself.
        let path = format!("FUZE_PATH={}", fuze::i18n::share_path().display());
        let file = file.to_string_lossy();
        crate::status("env", &[&path, "bash", "-euo", "pipefail", &file]).map_err(|_| {
            trf!(
                "migration {name} failed, the ones after it wait",
                name = name.to_string_lossy()
            )
        })?;
        fs::write(done.join(name), "")?;
    }
    Ok(())
}

fn migrations_dir() -> PathBuf {
    fuze::i18n::share_path().join("migrations")
}

fn migrations_done() -> PathBuf {
    fuze::xdg_dir("XDG_STATE_HOME", ".local/state").join("fuze/migrations")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_migration_blocks_the_queue_and_runs_again() {
        let root = std::env::temp_dir().join(format!("fuze-migrate-{}", std::process::id()));
        let (dir, done, log) = (root.join("m"), root.join("done"), root.join("log"));
        fs::create_dir_all(&dir).unwrap();
        let step = |name: &str, body: &str| {
            fs::write(
                dir.join(name),
                format!("echo {name} >> {}\n{body}\n", log.display()),
            )
            .unwrap()
        };
        step(
            "1000000001.sh",
            &format!("echo \"$FUZE_PATH\" >> {}", log.display()),
        );
        step("1000000002.sh", "false");
        step("1000000003.sh", "");

        assert!(migrate(&dir, &done).is_err());
        assert!(migrate(&dir, &done).is_err());
        let ran = fs::read_to_string(&log).unwrap();
        let path = fuze::i18n::share_path();
        assert_eq!(
            ran,
            format!(
                "1000000001.sh\n{}\n1000000002.sh\n1000000002.sh\n",
                path.display()
            )
        );

        step("1000000002.sh", "");
        migrate(&dir, &done).unwrap();
        let ran = fs::read_to_string(&log).unwrap();
        assert!(ran.ends_with("1000000002.sh\n1000000003.sh\n"));
        fs::remove_dir_all(root).unwrap();
    }
}
