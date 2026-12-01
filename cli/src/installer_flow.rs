use super::{Result, catalog, inventory, partitions};
use fuze::i18n::tr;
use serde_json::{Map, Value as Json, json};
use std::io::Read;

pub const PHASES: &[&str] = &[
    "verify",
    "partition",
    "encrypt",
    "filesystem",
    "packages",
    "account",
    "configure",
    "boot",
    "check",
];
const MAX_REQUEST_BYTES: u64 = 65536;

pub fn read_request() -> Result<Json> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take(MAX_REQUEST_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_REQUEST_BYTES {
        return Err(tr("installation request is too large").into());
    }
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn login_error(login: &str) -> Option<&'static str> {
    (crate::users::valid_login(login).is_err() || ["root", "greeter", "nobody"].contains(&login))
        .then_some("invalid_login")
}

pub fn password_error(password: &str, encrypted: bool) -> Option<&'static str> {
    (password.chars().any(|c| c.is_control()) || (encrypted && password.is_empty()))
        .then_some("invalid_password")
}

pub fn validate(settings: &Json) -> Map<String, Json> {
    let mut errors = Map::new();
    let field = |key: &str| settings[key].as_str().unwrap_or_default();
    if let Some(code) = login_error(field("login")) {
        errors.insert("login".into(), json!(code));
    }
    if crate::system::valid_hostname(field("hostname")).is_err() {
        errors.insert("hostname".into(), json!("invalid_hostname"));
    }
    let data = match catalog::get() {
        Ok(data) => data,
        Err(_) => {
            errors.insert("catalog".into(), json!("catalog_unavailable"));
            return errors;
        }
    };
    if !data["locales"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|l| l["code"] == field("locale"))
    {
        errors.insert("locale".into(), json!("invalid_locale"));
    }
    let keyboard = data["keyboards"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|l| l["code"] == field("keyboard"));
    if settings["variant"].as_str().is_none()
        || !keyboard.is_some_and(|l| {
            field("variant").is_empty()
                || l["variants"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|v| v["code"] == field("variant"))
        })
    {
        errors.insert("keyboard".into(), json!("invalid_keyboard"));
    }
    let console = keyboard.and_then(|layout| {
        if field("variant").is_empty() {
            Some(&layout["console"])
        } else {
            layout["variants"]
                .as_array()?
                .iter()
                .find(|variant| variant["code"] == field("variant"))
                .map(|variant| &variant["console"])
        }
    });
    if console != Some(&settings["console_keymap"]) {
        errors.insert("console_keymap".into(), json!("invalid_keyboard"));
    }
    let zone = field("timezone");
    let zone_root = std::path::Path::new("/usr/share/zoneinfo");
    if !data["timezones"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|value| value == zone)
        || zone.is_empty()
        || zone.contains("..")
        || zone.starts_with('/')
        || !zone_root
            .join(zone)
            .canonicalize()
            .is_ok_and(|p| p.starts_with(zone_root) && p.is_file())
    {
        errors.insert("timezone".into(), json!("invalid_timezone"));
    }
    let password = field("password");
    if settings["password"].as_str().is_none()
        || settings["encrypted"].as_bool().is_none()
        || password_error(password, settings["encrypted"] != false).is_some()
    {
        errors.insert("password".into(), json!("invalid_password"));
    }
    if settings["password_confirmation"].as_str().is_none()
        || password != field("password_confirmation")
    {
        errors.insert("password_confirmation".into(), json!("password_mismatch"));
    }
    errors
}

pub fn simulate(request: &Json) -> Result<Json> {
    let scenario = request["scenario"].as_str().unwrap_or("normal");
    if ![
        "normal",
        "no_disks",
        "legacy",
        "secure_boot",
        "disk_removed",
        "package_failure",
    ]
    .contains(&scenario)
    {
        return Err(tr("unknown installation scenario").into());
    }
    let disks = inventory(&fixtures(scenario))?;
    let operation = request["operation"].as_str().unwrap_or("inspect");
    if operation == "inspect" {
        let data = catalog::get()?;
        let blocked = match scenario {
            "legacy" => Some("unsupported_uefi"),
            "secure_boot" => Some("unsupported_secure_boot"),
            "no_disks" => Some("no_targets"),
            "package_failure" => Some("package_verification_failed"),
            _ => None,
        };
        return Ok(
            json!({ "simulation": true, "disks": disks, "phases": PHASES,
                "blocked": blocked, "targets": partitions::targets(&disks),
                "languages": data["locales"], "keyboards": data["keyboards"], "console_keymaps": data["console_keymaps"], "timezones": data["timezones"]
            }),
        );
    }
    if !["review", "run"].contains(&operation) {
        return Err(tr("unknown installation operation").into());
    }
    let mut errors = validate(&request["settings"]);
    let preview =
        partitions::selected(&disks, &request["settings"], "x86_64", scenario != "legacy");
    if preview.is_err() {
        errors.insert("disk".into(), json!("unavailable_disk"));
    }
    if scenario == "secure_boot" || scenario == "package_failure" {
        errors.insert(
            "boot".into(),
            json!(if scenario == "secure_boot" {
                "unsupported_secure_boot"
            } else {
                "package_verification_failed"
            }),
        );
    }
    if operation == "run" && request["confirmed"] != true {
        errors.insert("confirmation".into(), json!("confirmation_required"));
    }
    if operation == "run" && scenario == "disk_removed" {
        errors.insert("disk".into(), json!("disk_changed"));
    }
    if !errors.is_empty() {
        return Ok(json!({ "simulation": true, "errors": errors }));
    }
    let phases = PHASES
        .iter()
        .filter(|phase| **phase != "encrypt" || request["settings"]["encrypted"] == true)
        .collect::<Vec<_>>();
    Ok(json!({ "simulation": true, "errors": {}, "plan": preview?, "phases": phases }))
}

fn fixtures(scenario: &str) -> Json {
    let disk = |path: &str, size: u64, model: &str, serial: &str, mounts: Json| {
        json!({
            "path":path,"name":path,"type":"disk","size":size,"model":model,"serial":serial,
            "wwn":null,"tran":"nvme","ro":false,"rm":false,"maj:min":serial,"mountpoints":mounts
        })
    };
    let mut devices = vec![disk(
        "/dev/sda",
        32 * 1024 * 1024 * 1024,
        "Fuze USB",
        "8:0",
        json!(["/run/archiso/bootmnt"]),
    )];
    if scenario != "no_disks" {
        devices.push(disk(
            "/dev/nvme0n1",
            512 * 1024 * 1024 * 1024,
            "Samsung SSD 980",
            "259:0",
            json!([]),
        ));
        devices.push(disk(
            "/dev/nvme1n1",
            1024 * 1024 * 1024 * 1024,
            "WD Blue SN580",
            "259:1",
            json!([]),
        ));
    }
    if let Some(target) = devices.get_mut(1) {
        target["pttype"] = json!("gpt");
        let mut efi = disk(
            "/dev/nvme0n1p1",
            1024 * 1024 * 1024,
            "EFI",
            "259:2",
            json!([]),
        );
        efi["type"] = json!("part");
        efi["fstype"] = json!("vfat");
        efi["parttype"] = json!(partitions::EFI_TYPE);
        let mut windows = disk(
            "/dev/nvme0n1p2",
            128 * 1024 * 1024 * 1024,
            "Windows",
            "259:3",
            json!([]),
        );
        windows["type"] = json!("part");
        windows["fstype"] = json!("ntfs");
        let mut root = disk(
            "/dev/nvme0n1p3",
            383 * 1024 * 1024 * 1024,
            "Linux",
            "259:4",
            json!([]),
        );
        root["type"] = json!("part");
        root["fstype"] = json!("ext4");
        target["children"] = json!([efi, windows, root]);
    }
    json!({"blockdevices":devices})
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> Json {
        json!({"disk":"/dev/nvme0n1","login":"alex","hostname":"fuze-pc","locale":"fr_FR.UTF-8","keyboard":"fr","variant":"","console_keymap":"fr","encrypted":true,"timezone":"UTC","password":"test password 123","password_confirmation":"test password 123"})
    }
    #[test]
    fn unmapped_xkb_variant_needs_no_second_keyboard_choice() {
        let mut input = settings();
        input["keyboard"] = json!("be");
        input["variant"] = json!("oss");
        input["console_keymap"] = Json::Null;
        assert!(validate(&input).is_empty());
        input["console_keymap"] = json!("us");
        assert_eq!(validate(&input)["console_keymap"], "invalid_keyboard");
    }
    #[test]
    fn field_validation_rejects_missing_users_and_keeps_passwords_optional() {
        for login in ["", " ", "root", "greeter", "nobody", "Alex", "2alex", "a b"] {
            assert_eq!(login_error(login), Some("invalid_login"));
        }
        for login in ["alex", "alex-2", "_user"] {
            assert_eq!(login_error(login), None);
        }
        assert_eq!(password_error("", false), None);
        assert_eq!(password_error("é", true), None);
        assert_eq!(password_error("", true), Some("invalid_password"));
        assert_eq!(
            password_error("secret\nline", false),
            Some("invalid_password")
        );
    }
    #[test]
    fn invalid_settings_are_reported_without_echoing_secrets() {
        let mut input = settings();
        input["login"] = json!("root");
        input["hostname"] = json!("--bad");
        input["password"] = json!("secret\nline");
        input["timezone"] = json!("../../etc/passwd");
        let errors = validate(&input);
        assert_eq!(errors.len(), 5);
        assert!(!json!(errors).to_string().contains("secret"));
    }
    #[test]
    fn missing_secret_fields_are_rejected_before_any_installation() {
        let mut input = settings();
        input["encrypted"] = json!(false);
        for password in [Json::Null, json!(123), json!(false)] {
            input["password"] = password;
            assert_eq!(validate(&input)["password"], "invalid_password");
        }
        input["password"] = json!("");
        input["password_confirmation"] = Json::Null;
        assert_eq!(
            validate(&input)["password_confirmation"],
            "password_mismatch"
        );
    }
    #[test]
    fn simulation_rechecks_confirmation_media_and_disappearing_targets() {
        let request = json!({"operation":"run","settings":settings(),"confirmed":false});
        assert_eq!(
            simulate(&request).unwrap()["errors"]["confirmation"],
            "confirmation_required"
        );
        let mut request = request;
        request["confirmed"] = json!(true);
        request["scenario"] = json!("disk_removed");
        assert_eq!(
            simulate(&request).unwrap()["errors"]["disk"],
            "disk_changed"
        );
        request["scenario"] = json!("normal");
        request["settings"]["disk"] = json!("/dev/sda");
        assert_eq!(
            simulate(&request).unwrap()["errors"]["disk"],
            "unavailable_disk"
        );
    }
    #[test]
    fn passwords_have_no_length_or_ascii_policy_and_empty_requires_plain_disk() {
        let mut input = settings();
        for password in ["x", "é à § русский"] {
            input["password"] = json!(password);
            input["password_confirmation"] = json!(password);
            assert!(validate(&input).is_empty());
        }
        input["password"] = json!("");
        input["password_confirmation"] = json!("");
        input["encrypted"] = json!(false);
        assert!(validate(&input).is_empty());
        input["encrypted"] = json!(true);
        assert_eq!(validate(&input)["password"], "invalid_password");
    }
    #[test]
    fn known_package_failure_is_blocked_before_the_wizard() {
        let mut request = json!({"operation":"run","settings":settings(),"confirmed":true});
        let success = simulate(&request).unwrap();
        assert!(success["failure_phase"].is_null());
        request["scenario"] = json!("package_failure");
        let failure = simulate(&request).unwrap();
        assert_eq!(failure["errors"]["boot"], "package_verification_failed");
        assert!(!success.to_string().contains("test password"));
    }
}
