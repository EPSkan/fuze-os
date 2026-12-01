//! Networks, through NetworkManager: `fuze network`, and the reading of its terse output (`nmcli -t`).

use std::process::{Command as Process, Stdio};

use clap::Subcommand;
use fuze::tr as trf;
use serde_json::{Value as Json, json};

// Watch turns between two scans.
const RESCAN_EVERY: u32 = 5;

/// One line of `nmcli -t`: fields split on ':', where a field's own ':' and '\' come escaped.
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => fields.last_mut().expect("never empty").extend(chars.next()),
            ':' => fields.push(String::new()),
            c => fields.last_mut().expect("never empty").push(c),
        }
    }
    fields
}

/// `nmcli -t -f IN-USE,SSID,SIGNAL,SECURITY device wifi list`, plus the names of the saved
/// connections: one entry per network name, its strongest access point, strongest first. Each
/// says which glyph shows its signal and what a click on it does, the same in the bar and in
/// Settings: leave the joined one, join a saved or open one, ask the password of a new secured one.
pub fn wifi(list: &str, saved: &[String]) -> Vec<Json> {
    let mut networks: Vec<Json> = Vec::new();
    for line in list.lines() {
        let [in_use, ssid, signal, security] = &fields(line)[..] else {
            continue;
        };
        if ssid.is_empty() {
            continue;
        }
        let signal: i64 = signal.parse().unwrap_or(0);
        let active = in_use == "*";
        if let Some(known) = networks
            .iter_mut()
            .find(|network| network["ssid"] == **ssid)
        {
            known["active"] = json!(known["active"] == true || active);
            if signal > known["signal"].as_i64().unwrap_or(0) {
                known["signal"] = json!(signal);
            }
            continue;
        }
        networks.push(json!({
            "ssid": ssid,
            "signal": signal,
            "secure": !security.is_empty() && security != "--",
            "active": active,
            "saved": saved.contains(ssid),
        }));
    }
    networks.sort_by_key(|network| {
        (
            network["active"] != true,
            -network["signal"].as_i64().unwrap_or(0),
        )
    });
    for network in &mut networks {
        let signal = network["signal"].as_i64().unwrap_or(0);
        network["icon"] = json!(match signal {
            67.. => "wifi",
            34.. => "wifi-mid",
            _ => "wifi-low",
        });
        network["action"] = json!(if network["active"] == true {
            "disconnect"
        } else if network["saved"] == true || network["secure"] != true {
            "connect"
        } else {
            "password"
        });
    }
    networks
}

/// `nmcli -t -f NAME,TYPE connection show` -> the names of the saved Wi-Fi connections.
pub fn saved_wifi(list: &str) -> Vec<String> {
    list.lines()
        .map(fields)
        .filter(|fields| fields.get(1).is_some_and(|kind| kind == "802-11-wireless"))
        .map(|mut fields| fields.swap_remove(0))
        .collect()
}

/// `nmcli -t -f DEVICE,TYPE,STATE,CONNECTION device` -> the wired ports and whether one is up.
pub fn wired(list: &str) -> Vec<Json> {
    list.lines()
        .map(fields)
        .filter(|fields| fields.get(1).is_some_and(|kind| kind == "ethernet"))
        .map(|fields| {
            let state = fields.get(2).cloned().unwrap_or_default();
            json!({
                "device": fields[0],
                "connected": state == "connected",
                // "unavailable" without a cable; "disconnected" with one, the link down.
                "state": state,
                "connection": fields.get(3).cloned().unwrap_or_default(),
            })
        })
        .collect()
}

#[derive(Subcommand)]
pub enum NetworkAction {
    /// Wi-Fi on or off, the networks in range and the wired ports, as JSON.
    List,
    /// Like `list`, now and at each change, one line each, scanning meanwhile, until stdin closes.
    Watch,
    /// Turn Wi-Fi on or off.
    Wifi {
        #[arg(action = clap::ArgAction::Set)]
        on: bool,
    },
    /// Join a Wi-Fi network. A new secured one reads its password from stdin, never from the
    /// command line, where other users could see it.
    Connect { ssid: String },
    /// Leave a Wi-Fi network, keeping it saved.
    Disconnect { ssid: String },
    /// Forget a saved Wi-Fi network and its password.
    Forget { ssid: String },
    /// Bring a wired port up or down (its device, as `list` names it).
    Wired {
        device: String,
        #[arg(action = clap::ArgAction::Set)]
        on: bool,
    },
}

pub fn run(action: NetworkAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        NetworkAction::List => {
            println!("{}", serde_json::to_string_pretty(&listing()?)?);
        }
        NetworkAction::Watch => crate::watch(
            |count| {
                // NetworkManager refuses a scan soon after another, and any with Wi-Fi off: the
                // next turn asks again.
                if count % RESCAN_EVERY == 0 {
                    let _ = nmcli(&["device", "wifi", "rescan"]);
                }
            },
            listing,
        )?,
        NetworkAction::Wifi { on } => {
            nmcli(&["radio", "wifi", if on { "on" } else { "off" }])?;
            if !on {
                crate::sound::hear(crate::sound::Event::Offline);
            }
        }
        NetworkAction::Connect { ssid } => {
            let saved = saved_wifi(&nmcli(&["-t", "-f", "NAME,TYPE", "connection", "show"])?);
            if saved.contains(&ssid) {
                nmcli(&["connection", "up", "id", &ssid])?;
            } else {
                // --ask makes nmcli read the password from our stdin when the network needs one.
                // A wrong password only fails when --wait runs out: 30 s instead of 90 is still
                // plenty for a handshake and an address.
                let output = Process::new("nmcli")
                    .args(["--ask", "--wait", "30", "device", "wifi", "connect", &ssid])
                    .stdin(Stdio::inherit())
                    .output()?;
                if !output.status.success() {
                    // nmcli keeps the new connection even when joining failed: a wrong password
                    // would stay saved, and the next try would not ask again.
                    let _ = nmcli(&["connection", "delete", "id", &ssid]);
                    crate::sound::hear(crate::sound::Event::Refused);
                    return Err(nmcli_error(&output.stderr).into());
                }
            }
            crate::sound::hear(crate::sound::Event::Connected);
        }
        NetworkAction::Disconnect { ssid } => {
            nmcli(&["connection", "down", "id", &ssid])?;
        }
        NetworkAction::Forget { ssid } => {
            nmcli(&["connection", "delete", "id", &ssid])?;
        }
        NetworkAction::Wired { device, on } => {
            let devices = nmcli(&["-t", "-f", "DEVICE,TYPE,STATE,CONNECTION", "device"])?;
            if !wired(&devices).iter().any(|port| port["device"] == device) {
                return Err(trf!("'{device}' is not a wired port", device).into());
            }
            nmcli(&["device", if on { "connect" } else { "disconnect" }, &device])?;
        }
    }
    Ok(())
}

fn listing() -> Result<Json, Box<dyn std::error::Error>> {
    let saved = saved_wifi(&nmcli(&["-t", "-f", "NAME,TYPE", "connection", "show"])?);
    let radio = nmcli(&["-t", "-f", "WIFI", "radio"])?;
    let devices = nmcli(&["-t", "-f", "DEVICE,TYPE,STATE,CONNECTION", "device"])?;
    let has_wifi = devices
        .lines()
        .any(|line| fields(line).get(1).is_some_and(|kind| kind == "wifi"));
    let in_range = nmcli(&[
        "-t",
        "-f",
        "IN-USE,SSID,SIGNAL,SECURITY",
        "device",
        "wifi",
        "list",
        "--rescan",
        "no",
    ])
    .unwrap_or_default();
    Ok(json!({
        "wifi": {
            "present": has_wifi,
            "on": radio.trim() == "enabled",
            "networks": wifi(&in_range, &saved),
        },
        "wired": wired(&devices),
    }))
}

fn nmcli(args: &[&str]) -> Result<String, String> {
    crate::output("nmcli", args).map_err(|message| nmcli_error(message.as_bytes()))
}

fn nmcli_error(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .trim()
        .trim_start_matches("Error: ")
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terse_fields_unescape() {
        assert_eq!(
            fields(r"*:Cafe\: Wi-Fi:70:WPA2"),
            ["*", "Cafe: Wi-Fi", "70", "WPA2"]
        );
        assert_eq!(fields(r"a\\b:"), [r"a\b", ""]);
    }

    #[test]
    fn wifi_merges_access_points_and_puts_the_active_one_first() {
        let list = "\
 :Home:40:WPA2
*:Office:55:WPA2 WPA3
 :Home:80:WPA2
 ::90:WPA2
 :Cafe:60:
";
        let networks = wifi(list, &["Home".to_owned()]);
        let names: Vec<&str> = networks
            .iter()
            .map(|network| network["ssid"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["Office", "Home", "Cafe"]);
        assert_eq!(networks[1]["signal"], 80);
        assert_eq!(networks[1]["saved"], true);
        assert_eq!(networks[2]["secure"], false);
    }

    #[test]
    fn each_network_says_its_glyph_and_what_a_click_does() {
        let list = "*:Office:70:WPA2
 :Home:66:WPA2
 :Cafe:34:
 :Lab:33:WPA2
";
        let networks = wifi(list, &["Home".to_owned()]);
        let shown: Vec<(&str, &str)> = networks
            .iter()
            .map(|network| {
                (
                    network["icon"].as_str().unwrap(),
                    network["action"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("wifi", "disconnect"),
                ("wifi-mid", "connect"),
                ("wifi-mid", "connect"),
                ("wifi-low", "password"),
            ]
        );
    }

    #[test]
    fn saved_and_wired_come_from_their_lists() {
        assert_eq!(
            saved_wifi("Home:802-11-wireless\nWired connection 1:802-3-ethernet\n"),
            ["Home"]
        );
        let ports =
            wired("enp0s1:ethernet:connected:Wired connection 1\nwlan0:wifi:disconnected:\n");
        assert_eq!(ports.len(), 1);
        assert_eq!(ports[0]["connected"], true);
        assert_eq!(ports[0]["state"], "connected");
    }
}
