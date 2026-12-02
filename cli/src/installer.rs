use fuze::i18n::tr;
use fuze::tr as trf;
use std::process::Command;

use clap::Subcommand;
use serde_json::{Value as Json, json};

#[path = "installer_catalog.rs"]
pub(crate) mod catalog;
#[path = "installer_execute.rs"]
mod execute;
#[path = "installer_flow.rs"]
mod flow;
#[path = "installer_partitions.rs"]
mod partitions;
#[path = "installer_tui.rs"]
mod tui;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const MIB: u64 = 1024 * 1024;
const EFI_BYTES: u64 = 1024 * MIB;
const MIN_DISK_BYTES: u64 = 32 * 1024 * MIB;
const DISK_COLUMNS: &str = "NAME,PATH,TYPE,SIZE,MODEL,SERIAL,WWN,TRAN,RM,RO,MOUNTPOINTS,FSTYPE,MAJ:MIN,PARTTYPE,DISK-SEQ,PTTYPE,UUID";

#[derive(Subcommand)]
pub enum InstallAction {
    /// Open the keyboard-operated installer; simulation never modifies a real disk.
    Tui {
        #[arg(long)]
        simulate: bool,
        #[arg(long, default_value = "normal", hide = true)]
        scenario: String,
        #[arg(long)]
        source: Option<std::path::PathBuf>,
        #[arg(long)]
        repo: Option<String>,
        #[arg(long)]
        update_repo: Option<String>,
    },
    /// Exercise the installer with fictional disks; accepts one JSON request on stdin.
    Simulate,
    /// Install on a confirmed disk or existing partitions. Settings and secrets arrive only on stdin.
    Apply {
        #[arg(long)]
        source: std::path::PathBuf,
        #[arg(long)]
        repo: String,
        #[arg(long)]
        update_repo: String,
    },
    /// List disks, their partitions and reasons a disk cannot be selected, as JSON.
    Disks,
    /// Preview a whole-disk or existing-partition installation without writes, as JSON.
    Plan {
        #[arg(long, conflicts_with = "root", required_unless_present = "root")]
        disk: Option<String>,
        #[arg(long, requires = "efi")]
        root: Option<String>,
        #[arg(long, requires = "root")]
        efi: Option<String>,
        #[arg(long)]
        no_encryption: bool,
    },
}

pub fn run(action: InstallAction) -> Result {
    match action {
        InstallAction::Tui {
            simulate,
            scenario,
            source,
            repo,
            update_repo,
        } => {
            return tui::run(
                simulate,
                &scenario,
                source.as_deref(),
                repo.as_deref(),
                update_repo.as_deref(),
            );
        }
        InstallAction::Simulate => {
            println!("{}", flow::simulate(&flow::read_request()?)?);
            return Ok(());
        }
        InstallAction::Apply {
            source,
            repo,
            update_repo,
        } => {
            return execute::apply(&source, &repo, &update_repo, &flow::read_request()?);
        }
        _ => {}
    }
    let disks = inventory(&read_disks()?)?;
    let value = match action {
        InstallAction::Disks => json!({ "targets": partitions::targets(&disks), "disks": disks }),
        InstallAction::Plan {
            disk,
            root,
            efi,
            no_encryption,
        } => partitions::selected(
            &disks,
            &json!({"mode": if disk.is_some() {"whole_disk"} else {"existing_partitions"}, "disk":disk,"root":root,"efi":efi,"encrypted":!no_encryption}),
            std::env::consts::ARCH,
            uefi_boot()?,
        )?,
        InstallAction::Simulate | InstallAction::Apply { .. } | InstallAction::Tui { .. } => {
            unreachable!()
        }
    };
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

fn uefi_boot() -> Result<bool> {
    match Command::new("fuze-hw-uefi").status()?.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(tr("UEFI detection failed").into()),
    }
}

fn check_repository(repository: &str) -> Result {
    if !repository.starts_with("https://") && !repository.starts_with("file:///")
        || repository.contains(['\n', '\r'])
    {
        return Err(tr("use a signed HTTPS or local package repository").into());
    }
    Ok(())
}

fn check_update_repo(update_repo: &str) -> Result {
    if !update_repo.starts_with("https://") || update_repo.contains(['\n', '\r']) {
        return Err(tr("installed updates require a signed HTTPS repository").into());
    }
    Ok(())
}

fn login_taken(login: &str) -> Result<bool> {
    match Command::new("getent")
        .args(["passwd", login])
        .output()?
        .status
        .code()
    {
        Some(2) => Ok(false),
        Some(0) => Ok(true),
        _ => Err(tr("account lookup failed").into()),
    }
}

fn read_disks() -> Result<Json> {
    let output = Command::new("lsblk")
        .args([
            "--json",
            "--bytes",
            "--paths",
            "--tree",
            "--output",
            DISK_COLUMNS,
        ])
        .output()?;
    if !output.status.success() {
        return Err(trf!(
            "lsblk failed: {error}",
            error = String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

fn inventory(value: &Json) -> Result<Vec<Json>> {
    let devices = value["blockdevices"]
        .as_array()
        .ok_or_else(|| tr("lsblk did not return blockdevices"))?;
    let mut disks = Vec::new();
    for device in devices {
        validate(device)?;
        if device["type"] != "disk" {
            continue;
        }
        let mut reasons = Vec::new();
        let path = device["path"].as_str().expect("validated path");
        if ["/dev/zram", "/dev/ram", "/dev/nbd"]
            .iter()
            .any(|prefix| path.starts_with(prefix))
        {
            reasons.push("virtual_device");
        }
        if device["ro"] == true {
            reasons.push("read_only");
        }
        if device["size"].as_u64().expect("validated size") < MIN_DISK_BYTES {
            reasons.push("too_small");
        }
        if has_mount(device) {
            reasons.push("in_use");
        }
        if has_mapping(device) {
            reasons.push("active_mapping");
        }
        let mut disk = device.clone();
        disk["available"] = json!(reasons.is_empty());
        disk["blocked_reasons"] = json!(reasons);
        disks.push(disk);
    }
    Ok(disks)
}

// Missing safety fields must stop discovery, rather than make a busy disk look empty.
fn validate(device: &Json) -> Result {
    for field in ["path", "type", "maj:min"] {
        if device[field].as_str().is_none_or(str::is_empty) {
            return Err(trf!("lsblk is missing {field}", field).into());
        }
    }
    if !device["path"]
        .as_str()
        .expect("validated path")
        .starts_with("/dev/")
        || device["size"].as_u64().is_none()
        || device["ro"].as_bool().is_none()
        || device["rm"].as_bool().is_none()
    {
        return Err(tr("lsblk returned invalid disk properties").into());
    }
    let mounts = device["mountpoints"]
        .as_array()
        .ok_or_else(|| tr("lsblk is missing mountpoints"))?;
    if mounts
        .iter()
        .any(|mount| !mount.is_null() && !mount.is_string())
    {
        return Err(tr("lsblk returned invalid mountpoints").into());
    }
    if let Some(children) = device.get("children") {
        for child in children
            .as_array()
            .ok_or_else(|| tr("lsblk returned invalid children"))?
        {
            validate(child)?;
        }
    }
    Ok(())
}

fn children(device: &Json) -> impl Iterator<Item = &Json> {
    device["children"].as_array().into_iter().flatten()
}

fn has_mount(device: &Json) -> bool {
    device["mountpoints"]
        .as_array()
        .expect("validated mountpoints")
        .iter()
        .any(|mount| mount.as_str().is_some_and(|mount| !mount.is_empty()))
        || children(device).any(has_mount)
}

// An open LUKS, LVM or RAID holder remains in use even if no filesystem is mounted.
fn has_mapping(device: &Json) -> bool {
    children(device).any(|child| child["type"] != "part" || has_mapping(child))
}

#[cfg(test)]
#[path = "installer_tests.rs"]
mod tests;
