use super::{Result, event, string, tool, write};
use fuze::i18n::tr;
use serde_json::Value as Json;
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

pub fn configure(
    target: &Path,
    settings: &Json,
    root: &str,
    source: &Path,
    repository: &str,
    update_repo: &str,
) -> Result {
    event("packages", "done");
    event("account", "running");
    let text = |key: &str| settings[key].as_str().expect("validated settings");
    tool(
        "arch-chroot",
        &[
            &string(target),
            "useradd",
            "-m",
            "-G",
            "wheel",
            "-s",
            "/bin/bash",
            "-c",
            text("login"),
            text("login"),
        ],
        None,
    )?;
    if text("password").is_empty() {
        tool(
            "arch-chroot",
            &[&string(target), "passwd", "--delete", text("login")],
            None,
        )?;
        // Without a password PAM opens no login keyring, and the first app wanting a secret
        // (Brave) asks for a new keyring's password. An empty-password keyring is plain text,
        // which an unencrypted disk already is, and opens without asking.
        let keyrings = format!("home/{}/.local/share/keyrings", text("login"));
        fs::create_dir_all(target.join(&keyrings))?;
        fs::set_permissions(target.join(&keyrings), fs::Permissions::from_mode(0o700))?;
        write(
            target,
            &format!("{keyrings}/login.keyring"),
            "[keyring]\ndisplay-name=Login\nctime=0\nmtime=0\nlock-on-idle=false\nlock-after=false\n",
            0o600,
        )?;
        write(target, &format!("{keyrings}/default"), "login", 0o600)?;
        tool(
            "arch-chroot",
            &[
                &string(target),
                "chown",
                "-R",
                &format!("{}:", text("login")),
                &format!("/home/{}/.local", text("login")),
            ],
            None,
        )?;
    } else {
        tool(
            "arch-chroot",
            &[&string(target), "chpasswd"],
            Some(format!("{}:{}\n", text("login"), text("password")).as_bytes()),
        )?;
    }
    fs::create_dir_all(target.join("etc/sudoers.d"))?;
    write(
        target,
        "etc/sudoers.d/10-fuze-admin",
        "%wheel ALL=(ALL:ALL) ALL\n",
        0o440,
    )?;
    tool(
        "arch-chroot",
        &[&string(target), "visudo", "-cf", "/etc/sudoers"],
        None,
    )?;
    event("account", "done");
    event("configure", "running");
    write(
        target,
        "etc/hostname",
        &format!("{}\n", text("hostname")),
        0o644,
    )?;
    write(
        target,
        "etc/locale.conf",
        &format!("LANG={}\n", text("locale")),
        0o644,
    )?;
    write(
        target,
        "etc/vconsole.conf",
        &super::super::catalog::vconsole(settings),
        0o644,
    )?;
    tool(
        "arch-chroot",
        &[
            &string(target),
            "ln",
            "-sf",
            &format!("/usr/share/zoneinfo/{}", text("timezone")),
            "/etc/localtime",
        ],
        None,
    )?;
    let locale_gen = target.join("etc/locale.gen");
    let mut locales = fs::read_to_string(&locale_gen)?;
    locales.push_str(&format!("\n{} UTF-8\n", text("locale")));
    fs::write(locale_gen, locales)?;
    let uuid = crate::output("blkid", &["-s", "UUID", "-o", "value", root])?
        .trim()
        .to_owned();
    if uuid.is_empty() || !uuid.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-') {
        return Err(tr("invalid encrypted root UUID").into());
    }
    let root_option = if settings["encrypted"] == true {
        format!("rd.luks.name={uuid}=root root=/dev/mapper/root")
    } else {
        format!("root=UUID={uuid}")
    };
    fs::create_dir_all(target.join("boot/loader/entries"))?;
    write(
        target,
        "boot/loader/loader.conf",
        "default fuze.conf\ntimeout 0\n",
        0o644,
    )?;
    write(
        target,
        "boot/loader/entries/fuze.conf",
        &format!(
            "title Fuze OS\nlinux /vmlinuz-linux\ninitrd /initramfs-linux.img\noptions {root_option} rootflags=subvol=@ rw\n"
        ),
        0o644,
    )?;
    tool(
        "bash",
        &[
            &string(&source.join("install/run")),
            "--root",
            &string(target),
            "--repo",
            repository,
        ],
        None,
    )?;
    write(
        target,
        "etc/pacman.conf.d/10-fuze.conf",
        &format!("[fuze]\nSigLevel = Required DatabaseOptional\nServer = {update_repo}\n"),
        0o644,
    )?;
    arch_repositories(target)?;
    event("configure", "done");
    event("boot", "running");
    // Not in arch-chroot: its empty /run hides the udev database, and bootctl then writes EFI
    // entries pointing at a null partition that the firmware cannot boot.
    tool(
        "bootctl",
        &["--root", &string(target), "--variables=yes", "install"],
        None,
    )?;
    event("boot", "done");

    Ok(())
}
pub fn mounted_btrfs() -> super::Result<bool> {
    let output = std::process::Command::new("btrfs")
        .args(["filesystem", "show", "--mounted"])
        .output()?;
    if !output.status.success()
        && !(output.status.code() == Some(1)
            && output.stdout.is_empty()
            && output.stderr.is_empty())
    {
        return Err(fuze::tr!("{program} failed", program = "btrfs").into());
    }
    Ok(!output.stdout.is_empty())
}

/// The installation reads only the offline repository: the installed system updates from ours
/// first, then from Arch's own, which the Apps menu installs from too.
pub fn arch_repositories(target: &Path) -> Result {
    let config = fs::read_to_string(target.join("etc/pacman.conf"))?;
    let mirrors = "Include = /etc/pacman.d/mirrorlist";
    write(
        target,
        "etc/pacman.conf",
        &format!("{config}[core]\n{mirrors}\n[extra]\n{mirrors}\n"),
        0o644,
    )?;
    write(
        target,
        "etc/pacman.d/mirrorlist",
        "Server = https://geo.mirror.pkgbuild.com/$repo/os/$arch\n",
        0o644,
    )?;
    // The offline index and its signature are newer than the update repository's: the first sync
    // would fetch one of the pair and not the other, and pacman refuses the database.
    for index in ["fuze.db", "fuze.db.sig"] {
        fs::remove_file(target.join("var/lib/pacman/sync").join(index))?;
    }
    Ok(())
}
