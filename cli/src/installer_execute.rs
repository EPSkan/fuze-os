use super::{Result, flow, inventory, partitions, read_disks, uefi_boot};
use fuze::i18n::tr;
use fuze::tr as trf;
use serde_json::{Value as Json, json};
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[path = "installer_configure.rs"]
pub(super) mod configure;
const LIVE_CACHE: &str = "/var/cache/pacman/pkg";

pub fn apply(source: &Path, repository: &str, update_repo: &str, request: &Json) -> Result {
    if std::env::consts::ARCH != "x86_64" || !uefi_boot()? {
        return Err(tr("installation requires x86_64 UEFI").into());
    }
    if crate::output("id", &["-u"])?.trim() != "0" {
        return Err(tr("run the installer as root").into());
    }
    if Command::new("fuze-hw-secure-boot").status()?.code() != Some(1) {
        return Err(tr("Secure Boot must be disabled for this installer").into());
    }
    let source = source.canonicalize()?;
    if !repository.starts_with("https://") && !repository.starts_with("file:///")
        || repository.contains(['\n', '\r'])
    {
        return Err(tr("use a signed HTTPS or local package repository").into());
    }
    if !update_repo.starts_with("https://") || update_repo.contains(['\n', '\r']) {
        return Err(tr("installed updates require a signed HTTPS repository").into());
    }
    if request["confirmed"] != true {
        return Err(tr("explicit disk-erasure confirmation is required").into());
    }
    let errors = flow::validate(&request["settings"]);
    if !errors.is_empty() {
        return Err(trf!(
            "invalid installation settings: {errors}",
            errors = json!(errors)
        )
        .into());
    }
    let current = partitions::selected(
        &inventory(&read_disks()?)?,
        &request["settings"],
        "x86_64",
        true,
    )?;
    if current != request["plan"] {
        return Err(tr("the selected disk changed; review it again").into());
    }
    match Command::new("getent")
        .args([
            "passwd",
            request["settings"]["login"]
                .as_str()
                .expect("validated login"),
        ])
        .output()?
        .status
        .code()
    {
        Some(2) => {}
        Some(0) => {
            return Err(tr("the username is reserved by the installation environment").into());
        }
        _ => return Err(tr("account lookup failed").into()),
    }
    prerequisites(&source)?;
    let work = PathBuf::from(format!("/run/fuze-installer-{}", std::process::id()));
    fs::create_dir(&work)?;
    fs::set_permissions(&work, fs::Permissions::from_mode(0o700))?;
    let target = work.join("target");
    fs::create_dir(&target)?;
    let mapper = format!("fuze-install-{}", std::process::id());
    let mut mounted = false;
    let mut opened = false;
    let result = (|| {
        event("verify", "running");
        let cache = cache(repository);
        download(&source, repository, &work, &cache)?;
        let config = work.join("pacman.conf");
        let fresh = partitions::selected(
            &inventory(&read_disks()?)?,
            &request["settings"],
            "x86_64",
            uefi_boot()?,
        )?;
        if fresh != current {
            return Err(tr("the disk changed during package verification").into());
        }
        event("verify", "done");
        event("partition", "running");
        let (efi, root) = prepare_partitions(&current, &work)?;
        event("partition", "done");
        let secret = request["settings"]["password"]
            .as_str()
            .expect("validated password")
            .as_bytes();
        if current["encrypted"] == true {
            event("encrypt", "running");
            tool(
                "cryptsetup",
                &[
                    "luksFormat",
                    "--type",
                    "luks2",
                    "--batch-mode",
                    "--key-file",
                    "-",
                    &root,
                ],
                Some(secret),
            )?;
            tool(
                "cryptsetup",
                &["open", "--key-file", "-", &root, &mapper],
                Some(secret),
            )?;
            opened = true;
            event("encrypt", "done");
        }
        event("filesystem", "running");
        let mapped = if opened {
            format!("/dev/mapper/{mapper}")
        } else {
            root.clone()
        };
        tool("mkfs.btrfs", &["--force", &mapped], None)?;
        tool("mount", &[&mapped, &string(&target)], None)?;
        mounted = true;
        for name in ["@", "@home"] {
            tool(
                "btrfs",
                &["subvolume", "create", &string(&target.join(name))],
                None,
            )?;
        }
        tool("umount", &[&string(&target)], None)?;
        mounted = false;
        tool(
            "mount",
            &["-o", "subvol=@,compress=zstd", &mapped, &string(&target)],
            None,
        )?;
        mounted = true;
        fs::create_dir_all(target.join("home"))?;
        fs::create_dir_all(target.join("boot"))?;
        tool(
            "mount",
            &[
                "-o",
                "subvol=@home,compress=zstd",
                &mapped,
                &string(&target.join("home")),
            ],
            None,
        )?;
        if current["mode"] == "whole_disk" {
            tool("mkfs.fat", &["-F", "32", &efi], None)?;
        }
        tool(
            "mount",
            &["-t", "vfat", &efi, &string(&target.join("boot"))],
            None,
        )?;
        event("filesystem", "done");
        event("packages", "running");
        let native = fs::read_to_string(source.join("packaging/packages.native.x86_64"))?;
        let mut args =
            Vec::from(["-C", &string(&config), "-c", "-M", &string(&target)].map(str::to_owned));
        args.extend(list(&native));
        tool("pacstrap", &args, None)?;
        // Repository and cache bind mounts belong to the installer, never to the installed fstab.
        let fstab = crate::output("genfstab", &["-U", &string(&target)])?;
        write(&target, "etc/fstab", &format!("{}\n", fstab.trim()), 0o644)?;
        write(
            &target,
            "etc/pacman.conf",
            &format!(
                "[options]\nArchitecture = auto\nSigLevel = Required DatabaseOptional\n[fuze]\nServer = {repository}\n"
            ),
            0o644,
        )?;
        if let Some(local) = repository.strip_prefix("file://") {
            let destination = target.join(local.trim_start_matches('/'));
            fs::create_dir_all(&destination)?;
            tool(
                "mount",
                &["--bind", "-o", "ro", local, &string(&destination)],
                None,
            )?;
        }
        let pkg_cache = target.join("var/cache/pacman/pkg");
        fs::create_dir_all(&pkg_cache)?;
        tool(
            "mount",
            &["--bind", &string(&cache), &string(&pkg_cache)],
            None,
        )?;
        configure::configure(
            &target,
            &request["settings"],
            &root,
            &source,
            repository,
            update_repo,
        )?;
        event("check", "running");
        for file in [
            "boot/vmlinuz-linux",
            "boot/initramfs-linux.img",
            "boot/EFI/BOOT/BOOTX64.EFI",
            "etc/snapper/configs/root",
            "etc/pam.d/fuze-greetd",
        ] {
            if fs::metadata(target.join(file))?.len() == 0 {
                return Err(trf!("installation verification failed: {file}", file).into());
            }
        }
        tool(
            "arch-chroot",
            &[
                &string(&target),
                "snapper",
                "--no-dbus",
                "-c",
                "root",
                "get-config",
            ],
            None,
        )?;
        event("check", "done");
        Ok(())
    })();
    let cleanup = (|| {
        if mounted {
            tool("umount", &["-R", &string(&target)], None)?;
        }
        if opened {
            tool("cryptsetup", &["close", &mapper], None)?;
        }
        fs::remove_dir_all(&work)?;
        Ok(())
    })();
    match (result, cleanup) {
        (Ok(()), Ok(())) => {
            println!("{}", json!({"state":"complete","reboot_required":true}));
            Ok(())
        }
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
        (Err(error), Err(cleanup)) => {
            Err(trf!("{error}; cleanup failed: {cleanup}", error, cleanup).into())
        }
    }
}

fn event(phase: &str, state: &str) {
    println!("{}", json!({"phase":phase,"state":state}));
}
fn string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
fn list(contents: &str) -> Vec<String> {
    contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}
fn packages(source: &Path) -> Result<Vec<String>> {
    let mut packages = vec!["fuze".into()];
    for name in [
        "packages.common",
        "packages.x86_64",
        "packages.native.x86_64",
    ] {
        packages.extend(list(&fs::read_to_string(
            source.join("packaging").join(name),
        )?));
    }
    packages.sort();
    packages.dedup();
    Ok(packages)
}
fn write(root: &Path, path: &str, content: &str, mode: u32) -> Result {
    let path = root.join(path);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(mode)
        .open(&path)?;
    file.set_permissions(fs::Permissions::from_mode(mode))?;
    file.write_all(content.as_bytes())?;
    Ok(())
}
fn tool(program: &str, args: &[impl AsRef<OsStr>], input: Option<&[u8]>) -> Result {
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .spawn()?;
    let written = if let Some(input) = input {
        child.stdin.take().expect("piped stdin").write_all(input)
    } else {
        Ok(())
    };
    let status = child.wait()?;
    written?;
    if status.success() {
        Ok(())
    } else {
        Err(trf!("{program} failed", program).into())
    }
}

fn prepare_partitions(plan: &Json, work: &Path) -> Result<(String, String)> {
    if plan["mode"] == "existing_partitions" {
        let efi = plan["efi"]["path"]
            .as_str()
            .ok_or_else(|| tr("missing EFI partition"))?;
        let root = plan["root"]["path"]
            .as_str()
            .ok_or_else(|| tr("missing root partition"))?;
        let check = work.join("check-efi");
        fs::create_dir(&check)?;
        tool(
            "mount",
            &["--read-only", "-t", "vfat", efi, &string(&check)],
            None,
        )?;
        let conflict = [
            "vmlinuz-linux",
            "initramfs-linux.img",
            "loader/entries/fuze.conf",
            "loader/loader.conf",
            "EFI/BOOT/BOOTX64.EFI",
            "EFI/systemd/systemd-bootx64.efi",
            "EFI/systemd/systemd-boot-fallbackx64.efi",
        ]
        .iter()
        .any(|name| check.join(name).exists());
        tool("umount", &[&string(&check)], None)?;
        if conflict {
            return Err(tr("this EFI partition already contains conflicting boot files; choose another EFI partition").into());
        }
        return Ok((efi.to_owned(), root.to_owned()));
    }
    let path = plan["disk"]["path"]
        .as_str()
        .ok_or_else(|| tr("missing target disk"))?;
    let sectors = crate::output("blockdev", &["--getss", path])?
        .trim()
        .parse::<u64>()?;
    let mut table = String::from("label: gpt\nunit: sectors\n\n");
    for part in plan["partitions"].as_array().expect("a plan") {
        let start = part["start_bytes"].as_u64().expect("a start");
        let end = part["end_bytes"].as_u64().expect("an end");
        if sectors == 0 || start % sectors != 0 || end % sectors != 0 {
            return Err(tr("unsupported disk sector size").into());
        }
        let kind = if part["role"] == "efi" { "U" } else { "L" };
        table.push_str(&format!(
            "start={}, size={}, type={kind}\n",
            start / sectors,
            (end - start) / sectors
        ));
    }
    tool(
        "sfdisk",
        &["--wipe", "always", path],
        Some(table.as_bytes()),
    )?;
    tool("udevadm", &["settle"], None)?;
    let children = read_disks()?;
    let disk = children["blockdevices"]
        .as_array()
        .ok_or_else(|| tr("missing disk tree"))?
        .iter()
        .find(|d| d["path"] == path)
        .ok_or_else(|| tr("disk disappeared"))?;
    let parts = disk["children"]
        .as_array()
        .ok_or_else(|| tr("partitions did not appear"))?;
    if parts.len() != 2 {
        return Err(tr("expected two new partitions").into());
    }
    let partition = |kind: &str| -> Result<&str> {
        let matching: Vec<_> = parts
            .iter()
            .filter(|part| {
                part["type"] == "part"
                    && part["parttype"]
                        .as_str()
                        .is_some_and(|t| t.eq_ignore_ascii_case(kind))
            })
            .collect();
        if matching.len() != 1 {
            return Err(tr("new partition types do not match the plan").into());
        }
        matching[0]["path"]
            .as_str()
            .ok_or_else(|| tr("missing partition path").into())
    };
    let efi = partition(partitions::EFI_TYPE)?.to_owned();
    let root = partition("0fc63daf-8483-4772-8e79-3d69d8477de4")?.to_owned();

    Ok((efi, root))
}

pub fn verify_repository(source: &Path, repository: &str, work: &Path) -> Result {
    if (!repository.starts_with("https://") && !repository.starts_with("file:///"))
        || repository.contains(['\n', '\r'])
    {
        return Err(tr("use a signed HTTPS or local repository").into());
    }
    prerequisites(source)?;
    let verify = work.join("verify");
    fs::create_dir(&verify)?;
    download(source, repository, &verify, &cache(repository))
}

/// A local repository is its own package cache: copied to the live cache, which lives in memory,
/// the packages would not fit.
pub(super) fn cache(repository: &str) -> PathBuf {
    PathBuf::from(repository.strip_prefix("file://").unwrap_or(LIVE_CACHE))
}

fn download(source: &Path, repository: &str, work: &Path, cache: &Path) -> Result {
    let packages = packages(source)?;
    let config = work.join("pacman.conf");
    fs::create_dir_all(cache)?;
    let db = work.join("db");
    fs::create_dir_all(db.join("local"))?;
    fs::write(
        &config,
        format!(
            "[options]\nArchitecture = x86_64\nSigLevel = Required DatabaseOptional\nCacheDir = {}\nGPGDir = /etc/pacman.d/gnupg\n[fuze]\nServer = {repository}\n",
            cache.display()
        ),
    )?;
    let mut args = vec![
        "-Syu".to_owned(),
        "--downloadonly".into(),
        "--noconfirm".into(),
        "--config".into(),
        string(&config),
        "--dbpath".into(),
        string(&db),
    ];
    args.extend(packages);
    tool("pacman", &args, None)?;

    Ok(())
}

fn prerequisites(source: &Path) -> Result {
    if !source.join("install/run").is_file() {
        return Err(tr("installation source is missing install/run").into());
    }
    // The live environment must not conceal members of a mounted multi-device Btrfs volume.
    if configure::mounted_btrfs()? {
        return Err(tr("unmount existing Btrfs filesystems before installing").into());
    }
    tool(
        "bash",
        &[
            "-c",
            "for program; do command -v \"$program\" >/dev/null || exit 1; done",
            "installer",
            "pacman",
            "pacstrap",
            "sfdisk",
            "udevadm",
            "blockdev",
            "cryptsetup",
            "mkfs.btrfs",
            "mkfs.fat",
            "mount",
            "umount",
            "arch-chroot",
            "genfstab",
            "blkid",
        ],
        None,
    )?;
    Ok(())
}
