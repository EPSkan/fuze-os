use super::*;

fn device(path: &str, kind: &str) -> Json {
    json!({
        "name": path, "path": path, "type": kind, "size": 64 * 1024 * MIB,
        "model": "Test disk", "serial": "disk-1", "wwn": null, "tran": "nvme",
        "rm": false, "ro": false, "mountpoints": [null], "fstype": null,
        "maj:min": "259:0"
    })
}

fn inspect(disk: Json) -> Json {
    inventory(&json!({ "blockdevices": [disk] }))
        .unwrap()
        .remove(0)
}

#[test]
fn a_live_usb_is_blocked_even_when_its_root_runs_in_ram() {
    let mut usb = device("/dev/sda", "disk");
    usb["rm"] = json!(true);
    usb["tran"] = json!("usb");
    let mut partition = device("/dev/sda1", "part");
    partition["mountpoints"] = json!(["/run/archiso/bootmnt"]);
    usb["children"] = json!([partition]);
    let disk = inspect(usb);
    assert_eq!(disk["available"], false);
    assert_eq!(disk["blocked_reasons"], json!(["in_use"]));
    assert!(partitions::selected(&[disk], &json!({"disk": "/dev/sda"}), "x86_64", true).is_err());
}

#[test]
fn root_swap_and_secondary_mounts_block_the_entire_disk() {
    for mounts in [json!(["/"]), json!(["[SWAP]"]), json!([null, "/home"])] {
        let mut disk = device("/dev/nvme0n1", "disk");
        let mut partition = device("/dev/nvme0n1p1", "part");
        partition["mountpoints"] = mounts;
        disk["children"] = json!([partition]);
        assert_eq!(inspect(disk)["blocked_reasons"], json!(["in_use"]));
    }
}

#[test]
fn open_mappings_block_the_disk_before_any_filesystem_is_mounted() {
    for kind in ["crypt", "lvm", "raid1"] {
        let mut disk = device("/dev/sda", "disk");
        let mut partition = device("/dev/sda1", "part");
        partition["children"] = json!([device("/dev/mapper/data", kind)]);
        disk["children"] = json!([partition]);
        assert_eq!(inspect(disk)["blocked_reasons"], json!(["active_mapping"]));
    }
}

#[test]
fn read_only_small_and_virtual_disks_are_unavailable() {
    let mut readonly = device("/dev/sda", "disk");
    readonly["ro"] = json!(true);
    assert_eq!(inspect(readonly)["blocked_reasons"], json!(["read_only"]));
    let mut small = device("/dev/sda", "disk");
    small["size"] = json!(MIN_DISK_BYTES - 1);
    assert_eq!(inspect(small)["blocked_reasons"], json!(["too_small"]));
    assert!(tui::error_text("no_targets").contains(" 32 GiB "));
    for path in ["/dev/zram0", "/dev/ram0", "/dev/nbd0"] {
        assert_eq!(
            inspect(device(path, "disk"))["blocked_reasons"],
            json!(["virtual_device"])
        );
    }
}

#[test]
fn a_detached_usb_ssd_is_a_valid_explicit_target() {
    let mut usb = device("/dev/sda", "disk");
    usb["rm"] = json!(true);
    usb["tran"] = json!("usb");
    assert_eq!(inspect(usb)["available"], true);
}

#[test]
fn malformed_discovery_cannot_make_a_disk_available() {
    for field in ["path", "type", "maj:min", "size", "ro", "rm", "mountpoints"] {
        let mut disk = device("/dev/sda", "disk");
        disk.as_object_mut().unwrap().remove(field);
        assert!(
            inventory(&json!({ "blockdevices": [disk] })).is_err(),
            "{field}"
        );
    }
    for mounts in [json!("/"), json!([false])] {
        let mut disk = device("/dev/sda", "disk");
        disk["mountpoints"] = mounts;
        assert!(inventory(&json!({ "blockdevices": [disk] })).is_err());
    }
    let mut disk = device("/dev/sda", "disk");
    disk["children"] = json!([{"type": "part"}]);
    assert!(inventory(&json!({ "blockdevices": [disk] })).is_err());
    assert!(inventory(&json!({})).is_err());
    assert_eq!(
        inventory(&json!({"blockdevices": []})).unwrap(),
        Vec::<Json>::new()
    );
}

#[test]
fn partitions_and_loop_devices_are_never_whole_disk_targets() {
    let devices = json!({ "blockdevices": [
        device("/dev/sda1", "part"), device("/dev/loop0", "loop")
    ] });
    assert!(inventory(&devices).unwrap().is_empty());
}

#[test]
fn plan_requires_an_explicit_available_disk_and_supported_boot() {
    let disk = inspect(device("/dev/nvme0n1", "disk"));
    let disks = [disk];
    for path in ["", "/dev/sda", "/dev/nvme0n1p1"] {
        assert!(partitions::selected(&disks, &json!({"disk": path}), "x86_64", true).is_err());
    }
    assert!(
        partitions::selected(&disks, &json!({"disk": "/dev/nvme0n1"}), "aarch64", true).is_err()
    );
    assert!(
        partitions::selected(&disks, &json!({"disk": "/dev/nvme0n1"}), "x86_64", false).is_err()
    );
}

#[test]
fn plan_keeps_the_disk_identity_and_fits_aligned_partitions_within_gpt() {
    let mut device = device("/dev/nvme0n1", "disk");
    device["size"] = json!(MIN_DISK_BYTES + 123);
    let disk = inspect(device);
    let plan = partitions::selected(
        std::slice::from_ref(&disk),
        &json!({"disk": "/dev/nvme0n1"}),
        "x86_64",
        true,
    )
    .unwrap();
    assert_eq!(plan["disk"], disk);
    assert_eq!(plan["erases_existing_data"], true);
    let partitions = plan["partitions"].as_array().unwrap();
    assert_eq!(partitions[0]["end_bytes"], partitions[1]["start_bytes"]);
    assert_eq!(partitions[1]["encryption"], "luks2");
    assert_eq!(partitions[1]["filesystem"], "btrfs");
    for partition in partitions {
        let start = partition["start_bytes"].as_u64().unwrap();
        let end = partition["end_bytes"].as_u64().unwrap();
        assert!(start < end);
        assert!(end < disk["size"].as_u64().unwrap());
        assert_eq!(start % MIB, 0);
        assert_eq!(end % MIB, 0);
    }
    assert_eq!(plan["snapshots"]["created_by"], "install/snapper.sh");
    assert_eq!(plan["bootloader"], "systemd-boot");
}

#[test]
fn a_local_repository_is_its_own_package_cache() {
    use std::path::Path;
    assert_eq!(
        super::execute::cache("file:///srv/repo"),
        Path::new("/srv/repo")
    );
    assert_eq!(
        super::execute::cache("https://example.org/repo"),
        Path::new("/var/cache/pacman/pkg")
    );
}

#[test]
fn an_installed_system_updates_from_fuze_then_from_arch() {
    use std::{fs, process::Command};
    let root = tempfile::tempdir().unwrap();
    let local = |text: &str| text.replace("/etc/", &format!("{}/etc/", root.path().display()));
    fs::create_dir_all(root.path().join("etc/pacman.conf.d")).unwrap();
    fs::create_dir_all(root.path().join("etc/pacman.d")).unwrap();
    // As configure-repository leaves it once the offline installation is done.
    fs::write(
        root.path().join("etc/pacman.conf"),
        "[options]\nArchitecture = auto\nInclude = /etc/pacman.conf.d/10-fuze.conf\n",
    )
    .unwrap();
    fs::write(
        root.path().join("etc/pacman.conf.d/10-fuze.conf"),
        "[fuze]\nServer = https://updates.example.test\n",
    )
    .unwrap();
    let sync = root.path().join("var/lib/pacman/sync");
    fs::create_dir_all(&sync).unwrap();
    fs::write(sync.join("fuze.db"), "offline index").unwrap();
    fs::write(sync.join("fuze.db.sig"), "offline signature").unwrap();
    super::execute::configure::arch_repositories(root.path()).unwrap();
    assert_eq!(fs::read_dir(&sync).unwrap().count(), 0);
    let config = root.path().join("check.conf");
    fs::write(
        &config,
        local(&fs::read_to_string(root.path().join("etc/pacman.conf")).unwrap()),
    )
    .unwrap();
    let pacman = |args: &[&str]| {
        let output = Command::new("pacman-conf")
            .arg("--config")
            .arg(&config)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    };
    assert_eq!(pacman(&["--repo-list"]), "fuze\ncore\nextra\n");
    assert!(pacman(&["--repo", "core", "Server"]).starts_with("https://"));
}
