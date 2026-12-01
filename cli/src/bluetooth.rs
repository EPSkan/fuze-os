//! Bluetooth, through BlueZ: `fuze bluetooth`, and the reading of its object tree as
//! `busctl --json=short` prints it.

use fuze::{i18n::tr, tr as trf};
use std::process::Command as Process;

use clap::Subcommand;
use serde_json::{Value as Json, json};

#[path = "bluetooth_pairing.rs"]
mod pairing;
#[path = "bluetooth_reconnect.rs"]
mod reconnect;

// BlueZ can try both bearers before replying; a client timeout leaves that attempt pending.
const CONNECT_TIMEOUT_SECS: u64 = 60;

fn visible_device(device: &Json) -> bool {
    device["paired"] == true
        || device["connected"] == true
        || device["name"].as_str().is_some_and(|name| {
            !name.trim().is_empty() && !valid_address(&name.trim().replace('-', ":"))
        })
}

/// The first adapter and every device it knows, from `GetManagedObjects`. `None` without an
/// adapter: the computer has no Bluetooth, or it is blocked.
pub fn listing(managed: &Json) -> Option<Json> {
    let objects = managed["data"][0].as_object()?;
    let value = |interface: &Json, property: &str| interface[property]["data"].clone();
    let (path, adapter) = objects
        .iter()
        .filter_map(|(path, interfaces)| Some((path, interfaces.get("org.bluez.Adapter1")?)))
        .min_by_key(|(path, _)| path.as_str())?;
    let mut devices: Vec<Json> = objects
        .iter()
        .filter(|(device, _)| device.starts_with(&format!("{path}/")))
        .filter_map(|(_, interfaces)| interfaces.get("org.bluez.Device1"))
        .map(|device| {
            json!({
                "address": value(device, "Address"),
                "name": value(device, "Alias"),
                "icon": glyph(value(device, "Icon").as_str().unwrap_or_default()),
                "paired": value(device, "Paired") == true,
                "connected": value(device, "Connected") == true,
            })
        })
        .collect();
    // Connected first, then the user's own devices, then the ones only in range.
    devices.sort_by_key(|device| {
        (
            device["connected"] != true,
            device["paired"] != true,
            device["name"].as_str().unwrap_or_default().to_lowercase(),
        )
    });
    Some(json!({
        "adapter": path,
        "address": value(adapter, "Address"),
        "powered": value(adapter, "Powered") == true,
        "discovering": value(adapter, "Discovering") == true,
        "devices": devices,
    }))
}

/// The desktop glyph closest to the kind BlueZ names (audio-headset, input-mouse…).
fn glyph(kind: &str) -> &'static str {
    match kind {
        "audio-headset" | "audio-headphones" => "headphones",
        kind if kind.starts_with("audio") => "speaker",
        "phone" => "phone",
        "computer" => "computer",
        "input-gaming" => "gamepad",
        "input-keyboard" => "keyboard",
        "input-mouse" | "input-tablet" => "mouse",
        _ => "bluetooth",
    }
}

/// "AA:BB:CC:DD:EE:FF", the only form `bluetoothctl` takes: refuse anything else before it runs.
pub fn valid_address(address: &str) -> bool {
    let parts: Vec<&str> = address.split(':').collect();
    parts.len() == 6
        && parts
            .iter()
            .all(|part| part.len() == 2 && part.chars().all(|c| c.is_ascii_hexdigit()))
}

#[derive(Subcommand)]
pub enum BluetoothAction {
    /// The adapter, whether it is on, and the devices it knows or sees, as JSON.
    List,
    /// Turn Bluetooth on or off.
    Power {
        #[arg(action = clap::ArgAction::Set)]
        on: bool,
    },
    /// Like `list`, now and at each change, one line each, searching for devices meanwhile, until
    /// stdin closes.
    Watch,
    /// Pair with a device if needed, trust it so it reconnects by itself, and connect.
    Connect {
        address: String,
        /// Pairing requests and stdin replies are JSON lines.
        #[arg(long)]
        json: bool,
    },
    /// Disconnect a device, keeping it paired.
    Disconnect { address: String },
    /// Unpair a device.
    Forget { address: String },
    /// Reconnect paired, trusted devices. The system service watches power and resume events.
    Reconnect {
        #[arg(long)]
        watch: bool,
    },
}

pub fn run(action: BluetoothAction) -> Result<(), Box<dyn std::error::Error>> {
    if let BluetoothAction::Reconnect { watch } = action {
        return reconnect::run(watch);
    }
    if let BluetoothAction::Watch = action {
        return watch();
    }
    let listing = current();
    let address = match &action {
        BluetoothAction::Connect { address, .. }
        | BluetoothAction::Disconnect { address }
        | BluetoothAction::Forget { address } => {
            if !valid_address(address) {
                return Err(trf!("'{address}' is not a Bluetooth address", address).into());
            }
            address.as_str()
        }
        _ => "",
    };
    let Some(listing) = listing else {
        if matches!(action, BluetoothAction::List) {
            println!("{}", shown(None));
            return Ok(());
        }
        return Err(tr("this computer has no Bluetooth").into());
    };
    let adapter = listing["adapter"].as_str().unwrap_or_default().to_owned();
    let device = format!("{adapter}/dev_{}", address.replace(':', "_"));
    // busctl, not bluetoothctl: bluetoothctl exits 0 even when pairing failed.
    let busctl = |args: &[&str]| -> Result<(), Box<dyn std::error::Error>> {
        let timeout = if args.get(4) == Some(&"Connect") {
            CONNECT_TIMEOUT_SECS
        } else {
            30
        };
        crate::output(
            "busctl",
            &[&[&*format!("--timeout={timeout}")], args].concat(),
        )
        .map(drop)
        .map_err(|message| message.trim_start_matches("Call failed: ").into())
    };
    let call = |path: &str, interface: &str, method: &str, extra: &[&str]| {
        busctl(&[&["call", "org.bluez", path, interface, method], extra].concat())
    };
    match action {
        BluetoothAction::List => {
            println!("{}", serde_json::to_string_pretty(&shown(Some(listing)))?);
            Ok(())
        }
        BluetoothAction::Power { on } => {
            // BlueZ never keeps Powered and powers every adapter up when it starts, at each boot.
            // The soft block is the state instead: systemd-rfkill saves and restores it, and BlueZ
            // powers the adapter up by itself when it lifts.
            let name = adapter.rsplit('/').next().unwrap_or_default();
            let switch = std::fs::read_dir(format!("/sys/class/bluetooth/{name}"))?
                .flatten()
                .find(|entry| entry.file_name().to_string_lossy().starts_with("rfkill"))
                .ok_or_else(|| trf!("{name} has no rfkill switch", name))?;
            let index = std::fs::read_to_string(switch.path().join("index"))?;
            let verb = if on { "unblock" } else { "block" };
            if !crate::run(&["rfkill", verb, index.trim()]) {
                return Err(trf!("rfkill could not {verb} {name}", verb, name).into());
            }
            if !on {
                crate::sound::hear(crate::sound::Event::Blocked);
            }
            Ok(())
        }
        BluetoothAction::Connect { json, .. } => {
            let known = listing["devices"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|known| known["address"] == address)
                .ok_or_else(|| trf!("no device {address} in range, scan first", address))?;
            if known["paired"] != true {
                pairing::pair(&adapter, &device)?;
            }
            // An existing pairing may come from another tool without Trusted being set.
            busctl(&[
                "set-property",
                "org.bluez",
                &device,
                "org.bluez.Device1",
                "Trusted",
                "b",
                "true",
            ])?;
            call(&device, "org.bluez.Device1", "Connect", &[])?;
            if json {
                println!("{}", serde_json::json!({"event":"connected"}));
            }
            crate::sound::hear(crate::sound::Event::Bluetooth);
            Ok(())
        }
        BluetoothAction::Disconnect { .. } => call(&device, "org.bluez.Device1", "Disconnect", &[]),
        BluetoothAction::Forget { .. } => call(
            &adapter,
            "org.bluez.Adapter1",
            "RemoveDevice",
            &["o", &device],
        ),
        BluetoothAction::Reconnect { .. } | BluetoothAction::Watch => {
            unreachable!("handled before listing")
        }
    }
}

/// The adapter and its devices. No BlueZ (no adapter, so the service did not start) reads the same
/// as no adapter.
fn current() -> Option<Json> {
    Process::new("busctl")
        .args(["--json=short", "call", "org.bluez", "/"])
        .args(["org.freedesktop.DBus.ObjectManager", "GetManagedObjects"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| serde_json::from_slice(&output.stdout).ok())
        .and_then(|managed| listing(&managed))
}

/// What `list` prints: the devices worth a row.
fn shown(listing: Option<Json>) -> Json {
    let Some(mut listing) = listing else {
        return json!({ "present": false });
    };
    if let Some(devices) = listing["devices"].as_array_mut() {
        devices.retain(visible_device);
    }
    listing["present"] = true.into();
    listing
}

fn watch() -> Result<(), Box<dyn std::error::Error>> {
    // BlueZ searches as long as the connection that asked is open: ours, closed when we exit.
    let bus = zbus::blocking::Connection::system()?;
    crate::watch(
        |_| {
            let idle = current().filter(|now| now["powered"] == true && now["discovering"] != true);
            if let Some(adapter) = idle.as_ref().and_then(|now| now["adapter"].as_str()) {
                // Refused while the adapter powers up: the next turn asks again.
                let _ = bus.call_method(
                    Some("org.bluez"),
                    adapter,
                    Some("org.bluez.Adapter1"),
                    "StartDiscovery",
                    &(),
                );
            }
        },
        || Ok(shown(current())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn managed() -> Json {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/bluez-objects.json"
        ))
        .unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn lists_the_adapter_and_its_devices_connected_first() {
        let listing = listing(&managed()).unwrap();
        assert_eq!(listing["adapter"], "/org/bluez/hci0");
        assert_eq!(listing["address"], "00:1A:7D:DA:71:13");
        assert_eq!(listing["powered"], true);
        let names: Vec<&str> = listing["devices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|device| device["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["Headphones", "Keyboard", "Speaker"]);
        let icons: Vec<&str> = listing["devices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|device| device["icon"].as_str().unwrap())
            .collect();
        assert_eq!(icons, ["headphones", "keyboard", "speaker"]);
    }

    #[test]
    fn no_adapter_is_none() {
        let bare = json!({"type": "a{oa{sa{sv}}}", "data": [{"/org/bluez": {"org.bluez.AgentManager1": {}}}]});
        assert!(listing(&bare).is_none());
    }

    #[test]
    fn addresses_are_checked() {
        assert!(valid_address("AA:bb:01:23:45:67"));
        assert!(!valid_address("AA:BB:CC:DD:EE"));
        assert!(!valid_address("AA:BB:CC:DD:EE:F;"));
    }

    #[test]
    fn unknown_addresses_are_hidden_but_known_devices_remain_accessible() {
        for name in [
            "",
            " ",
            "AA:BB:CC:DD:EE:FF",
            "aa-bb-cc-dd-ee-ff",
            " AA:BB:CC:DD:EE:FF ",
        ] {
            let mut device = json!({"name":name,"paired":false,"connected":false});
            assert!(!visible_device(&device), "{name}");
            device["paired"] = json!(true);
            assert!(visible_device(&device));
            device["paired"] = json!(false);
            device["connected"] = json!(true);
            assert!(visible_device(&device));
        }
        assert!(!visible_device(&json!({})));
        assert!(visible_device(&json!({"name":"Bose"})));
        assert!(visible_device(&json!({"name":"Magic Trackpad"})));
    }
}
