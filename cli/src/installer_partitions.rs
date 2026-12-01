use super::{EFI_BYTES, MIB, MIN_DISK_BYTES, Result, children, has_mapping, has_mount};
use fuze::i18n::tr;
use fuze::tr as trf;
use serde_json::{Value as Json, json};

pub const EFI_TYPE: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";
const MIN_EXISTING_EFI_BYTES: u64 = 256 * 1024 * 1024;

pub fn targets(disks: &[Json]) -> Vec<Json> {
    let mut result = Vec::new();
    for disk in disks {
        let protected = disk["ro"] == true
            || disk["blocked_reasons"]
                .as_array()
                .is_some_and(|r| r.iter().any(|v| v == "virtual_device"))
            || live_media(disk);
        for part in children(disk).filter(|p| p["type"] == "part") {
            let mut entry = part.clone();
            let size = part["size"].as_u64().unwrap_or_default();
            let free = !protected && part["ro"] == false && !has_mount(part) && !has_mapping(part);
            let efi = part["parttype"]
                .as_str()
                .is_some_and(|t| t.eq_ignore_ascii_case(EFI_TYPE));
            entry["disk"] = disk["path"].clone();
            entry["root_available"] = json!(free && !efi && size >= MIN_DISK_BYTES);
            entry["efi_available"] = json!(
                free && efi
                    && disk["pttype"] == "gpt"
                    && part["fstype"] == "vfat"
                    && size >= MIN_EXISTING_EFI_BYTES
            );
            entry["protected"] = json!(protected || has_mount(part) || has_mapping(part));
            result.push(entry);
        }
    }
    result
}

fn live_media(device: &Json) -> bool {
    device["mountpoints"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|p| p.as_str().is_some_and(|s| s.starts_with("/run/archiso/")))
        || children(device).any(live_media)
}

pub fn selected(disks: &[Json], settings: &Json, arch: &str, uefi: bool) -> Result<Json> {
    let encrypted = settings["encrypted"].as_bool().unwrap_or(true);
    let path = settings["disk"].as_str().unwrap_or_default();
    if settings["mode"].as_str().unwrap_or("whole_disk") == "whole_disk" {
        if arch != "x86_64" {
            return Err(tr("the live installer currently supports x86_64 only").into());
        }
        if !uefi {
            return Err(tr("the live installer requires UEFI boot").into());
        }
        let disk = disks
            .iter()
            .find(|disk| disk["path"] == path)
            .ok_or_else(|| format!("no whole disk '{path}' in the current inventory"))?;
        if disk["available"] != true {
            return Err(trf!(
                "disk '{path}' cannot be selected: {reasons}",
                path = path,
                reasons = disk["blocked_reasons"]
            )
            .into());
        }
        let size = disk["size"].as_u64().expect("validated size");
        let mut result = json!({
            "mode": "whole_disk",
            "disk": disk,
            "erases_existing_data": true,
            "partition_table": "gpt",
            "partitions": [
                { "number": 1, "role": "efi", "filesystem": "vfat",
                  "start_bytes": MIB, "end_bytes": MIB + EFI_BYTES, "mountpoint": "/boot" },
                { "number": 2, "role": "root", "encryption": "luks2", "filesystem": "btrfs",
                  "start_bytes": MIB + EFI_BYTES, "end_bytes": size / MIB * MIB - MIB }
            ],
            "subvolumes": [
                { "name": "@", "mountpoint": "/" },
                { "name": "@home", "mountpoint": "/home" }
            ],
            "snapshots": { "manager": "snapper", "mountpoint": "/.snapshots",
                           "created_by": "install/snapper.sh" },
            "bootloader": "systemd-boot"
        });
        result["encrypted"] = json!(encrypted);
        if !encrypted {
            result["partitions"][1]
                .as_object_mut()
                .expect("root partition")
                .remove("encryption");
        }
        return Ok(result);
    }
    if settings["mode"] != "existing_partitions" || arch != "x86_64" || !uefi {
        return Err(tr("unsupported partition installation mode").into());
    }
    let targets = targets(disks);
    let root = targets
        .iter()
        .find(|p| p["path"] == settings["root"] && p["root_available"] == true)
        .ok_or_else(|| tr("selected root partition is unavailable"))?;
    let efi = targets
        .iter()
        .find(|p| p["path"] == settings["efi"] && p["efi_available"] == true)
        .ok_or_else(|| tr("select a free GPT EFI FAT32 partition of at least 256 MiB"))?;
    let parent = |part: &Json| {
        disks
            .iter()
            .find(|d| d["path"] == part["disk"])
            .expect("known parent")
            .clone()
    };
    let mut result = json!({
        "subvolumes": [{"name":"@","mountpoint":"/"},{"name":"@home","mountpoint":"/home"}],
        "snapshots": {"manager":"snapper","mountpoint":"/.snapshots","created_by":"install/snapper.sh"},
        "bootloader":"systemd-boot"
    });
    result["mode"] = json!("existing_partitions");
    result["disk"] = parent(root);
    result["efi_disk"] = parent(efi);
    result["root"] = root.clone();
    result["efi"] = efi.clone();
    result["encrypted"] = json!(encrypted);
    result["partitions"] = json!([
        {"role":"efi","path":efi["path"],"filesystem":"vfat","format":false,"mountpoint":"/boot"},
        {"role":"root","path":root["path"],"filesystem":"btrfs","format":true}
    ]);
    if encrypted {
        result["partitions"][1]["encryption"] = json!("luks2");
    }
    result["erases_existing_data"] = json!(true);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn disks() -> Vec<Json> {
        vec![
            json!({"path":"/dev/sda","size":500_000_000_000u64,"pttype":"gpt","available":true,"ro":false,"mountpoints":[],"children":[
                {"path":"/dev/sda1","type":"part","parttype":EFI_TYPE,"fstype":"vfat","ro":false,"size":512_000_000,"mountpoints":[]},
                {"path":"/dev/sda2","type":"part","fstype":"ntfs","ro":false,"size":100_000_000_000u64,"mountpoints":[]},
                {"path":"/dev/sda3","type":"part","fstype":"ext4","ro":false,"size":100_000_000_000u64,"mountpoints":[]}
            ]}),
        ]
    }
    #[test]
    fn existing_partitions_preserve_efi_and_do_not_repartition_the_disk() {
        let plan = selected(&disks(), &json!({"mode":"existing_partitions","root":"/dev/sda3","efi":"/dev/sda1","encrypted":false}), "x86_64", true).unwrap();
        assert_eq!(plan["root"]["path"], "/dev/sda3");
        assert_eq!(plan["partitions"][0]["format"], false);
        assert!(plan["partitions"][1].get("encryption").is_none());
        assert!(plan["partitions"][0].get("start_bytes").is_none());
    }
    #[test]
    fn mounted_root_and_every_partition_of_the_live_usb_are_protected() {
        let mut disks = disks();
        disks[0]["children"][2]["mountpoints"] = json!(["/"]);
        assert_eq!(targets(&disks)[2]["root_available"], false);
        disks[0]["children"][0]["mountpoints"] = json!(["/run/archiso/bootmnt"]);
        assert!(
            targets(&disks)
                .iter()
                .all(|p| p["root_available"] == false && p["efi_available"] == false)
        );
    }
}
