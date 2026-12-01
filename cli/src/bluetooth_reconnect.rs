//! System-wide Bluetooth reconnection, independent of the greeter and the user's session.
use fuze::{i18n::tr, tr as trf};
use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::Value as Json;

const CALL_TIMEOUT_SECS: u64 = 5;
const RETRY_DELAYS_SECS: [u64; 5] = [0, 1, 3, 7, 30];

fn eligible(device: &Json) -> bool {
    device["Paired"]["data"] == true
        && device["Trusted"]["data"] == true
        && device["Blocked"]["data"] != true
}

fn targets(managed: &Json, excluded: &HashSet<String>) -> Vec<String> {
    let Some(objects) = managed["data"][0].as_object() else {
        return Vec::new();
    };
    objects
        .iter()
        .filter(|(path, interfaces)| {
            let adapter = path
                .rsplit_once('/')
                .map(|(adapter, _)| adapter)
                .unwrap_or("");
            let device = &interfaces["org.bluez.Device1"];
            objects.get(adapter).is_some_and(|interfaces| {
                interfaces["org.bluez.Adapter1"]["Powered"]["data"] == true
            }) && eligible(device)
                && !excluded.contains(*path)
                && device["Connected"]["data"] != true
        })
        .map(|(path, _)| path.clone())
        .collect()
}

#[derive(Debug, PartialEq)]
enum Event {
    Suspend,
    Resume,
    RadioOn,
    DevicesChanged,
    Disconnect(String),
}

fn parse_event(message: &Json) -> Option<Event> {
    let data = &message["payload"]["data"];
    match (message["interface"].as_str(), message["member"].as_str()) {
        (Some("org.freedesktop.login1.Manager"), Some("PrepareForSleep")) => data[0]
            .as_bool()
            .map(|sleep| if sleep { Event::Suspend } else { Event::Resume }),
        (Some("org.bluez.Device1"), Some("Disconnect")) => message["path"]
            .as_str()
            .map(|path| Event::Disconnect(path.to_owned())),
        (Some("org.freedesktop.DBus.Properties"), Some("PropertiesChanged")) => {
            if data[0] == "org.bluez.Adapter1" && data[1]["Powered"]["data"] == true {
                Some(Event::RadioOn)
            } else if data[0] == "org.bluez.Device1" && data[1]["Connected"]["data"] == false {
                Some(Event::DevicesChanged)
            } else {
                None
            }
        }
        (Some("org.freedesktop.DBus.ObjectManager"), Some("InterfacesAdded")) => {
            if data[1]["org.bluez.Adapter1"]["Powered"]["data"] == true {
                Some(Event::RadioOn)
            } else if eligible(&data[1]["org.bluez.Device1"]) {
                Some(Event::DevicesChanged)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn attempt(excluded: &HashSet<String>) -> Result<bool, Box<dyn std::error::Error>> {
    let output = crate::output(
        "busctl",
        &[
            &format!("--timeout={CALL_TIMEOUT_SECS}"),
            "--json=short",
            "call",
            "org.bluez",
            "/",
            "org.freedesktop.DBus.ObjectManager",
            "GetManagedObjects",
        ],
    )?;
    let managed: Json = serde_json::from_str(&output)?;
    let targets = targets(&managed, excluded);
    // An unavailable device must not hold up connections on another adapter.
    let connected = std::thread::scope(|scope| {
        let workers: Vec<_> = targets
            .iter()
            .map(|path| {
                scope.spawn(move || {
                    let result = Command::new("busctl")
                        .arg(format!("--timeout={}", super::CONNECT_TIMEOUT_SECS))
                        .args(["call", "org.bluez", path, "org.bluez.Device1", "Connect"])
                        .stdout(Stdio::null())
                        .status();
                    let connected = result.is_ok_and(|status| status.success());
                    if !connected {
                        eprintln!("{}", trf!("Bluetooth reconnect failed: {path}", path));
                    }
                    connected
                })
            })
            .collect();
        workers
            .into_iter()
            .all(|worker| worker.join().is_ok_and(|connected| connected))
    });
    Ok(connected)
}

pub fn run(watch: bool) -> Result<(), Box<dyn std::error::Error>> {
    if !watch {
        return if attempt(&HashSet::new())? {
            Ok(())
        } else {
            Err(tr("Bluetooth reconnection failed").into())
        };
    }
    let mut monitor = Command::new("busctl")
        .args([
            "--system",
            "--json=short",
            "monitor",
            "org.bluez",
            "org.freedesktop.login1",
        ])
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = monitor
        .stdout
        .take()
        .ok_or(tr("Bluetooth monitor has no stdout"))?;
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let event = line.map_err(|error| error.to_string()).and_then(|line| {
                serde_json::from_str::<Json>(&line).map_err(|error| error.to_string())
            });
            match event {
                Ok(message) => {
                    if let Some(event) = parse_event(&message)
                        && send.send(Ok(event)).is_err()
                    {
                        break;
                    }
                }
                Err(error) => {
                    let _ = send.send(Err(error));
                    break;
                }
            }
        }
    });
    let mut excluded = HashSet::new();
    let mut sleeping = false;
    let mut retry = 0;
    let mut deadline = Some(Instant::now());
    loop {
        let event = match deadline {
            Some(deadline) => {
                receive.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            }
            None => receive
                .recv()
                .map_err(|_| mpsc::RecvTimeoutError::Disconnected),
        };
        match event {
            Ok(Ok(event)) => match event {
                Event::Suspend => {
                    sleeping = true;
                    deadline = None;
                }
                Event::Resume | Event::RadioOn => {
                    if event == Event::Resume {
                        sleeping = false;
                    }
                    excluded.clear();
                    retry = 0;
                    if !sleeping {
                        deadline = Some(Instant::now());
                    }
                }
                Event::Disconnect(path) => {
                    excluded.insert(path);
                }
                Event::DevicesChanged if !sleeping && deadline.is_none() => {
                    retry = 0;
                    deadline = Some(Instant::now());
                }
                Event::DevicesChanged => {}
            },
            Ok(Err(error)) => return Err(error.into()),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(trf!(
                    "Bluetooth event monitor stopped: {status}",
                    status = monitor.wait()?
                )
                .into());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let done = attempt(&excluded)?;
                retry = (retry + 1).min(RETRY_DELAYS_SECS.len() - 1);
                deadline = if done {
                    None
                } else {
                    Some(Instant::now() + Duration::from_secs(RETRY_DELAYS_SECS[retry]))
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn keyboard() -> Json {
        json!({"Paired":{"data":true},"Trusted":{"data":true},"UUIDs":{"data":["00001812-0000-1000-8000-00805f9b34fb"]}})
    }

    #[test]
    fn only_trusted_paired_devices_on_powered_adapters_reconnect() {
        let mut objects = serde_json::Map::new();
        for adapter in ["hci0", "hci1"] {
            let path = format!("/org/bluez/{adapter}");
            objects.insert(
                path.clone(),
                json!({"org.bluez.Adapter1":{"Powered":{"data":true}}}),
            );
            objects.insert(
                format!("{path}/dev_keyboard"),
                json!({"org.bluez.Device1":keyboard()}),
            );
        }
        let mut managed = json!({"data":[objects]});
        assert_eq!(targets(&managed, &HashSet::new()).len(), 2);
        managed["data"][0]["/org/bluez/hci1"]["org.bluez.Adapter1"]["Powered"]["data"] =
            json!(false);
        assert_eq!(
            targets(&managed, &HashSet::new()),
            ["/org/bluez/hci0/dev_keyboard"]
        );
        for field in ["Paired", "Trusted", "Blocked", "Connected"] {
            let mut changed = managed.clone();
            changed["data"][0]["/org/bluez/hci0/dev_keyboard"]["org.bluez.Device1"][field]["data"] =
                json!(field == "Blocked" || field == "Connected");
            assert!(targets(&changed, &HashSet::new()).is_empty(), "{field}");
        }
        managed["data"][0]["/org/bluez/hci0/dev_keyboard"]["org.bluez.Device1"]["UUIDs"]["data"] =
            json!(["0000110b-0000-1000-8000-00805f9b34fb"]);
        assert_eq!(
            targets(&managed, &HashSet::new()),
            ["/org/bluez/hci0/dev_keyboard"]
        );
        assert!(
            targets(
                &managed,
                &HashSet::from(["/org/bluez/hci0/dev_keyboard".to_owned()])
            )
            .is_empty()
        );
        assert!(targets(&json!({}), &HashSet::new()).is_empty());
    }

    #[test]
    fn sleep_radio_link_loss_and_manual_disconnect_have_distinct_events() {
        let mut message = json!({"interface":"org.freedesktop.login1.Manager","member":"PrepareForSleep","payload":{"data":[false]}});
        assert_eq!(parse_event(&message), Some(Event::Resume));
        message["payload"]["data"][0] = json!(true);
        assert_eq!(parse_event(&message), Some(Event::Suspend));
        let mut message = json!({"interface":"org.freedesktop.DBus.Properties","member":"PropertiesChanged","payload":{"data":["org.bluez.Adapter1",{"Powered":{"data":true}},[]]}});
        assert_eq!(parse_event(&message), Some(Event::RadioOn));
        message["payload"]["data"][1]["Powered"]["data"] = json!(false);
        assert_eq!(parse_event(&message), None);
        message["payload"]["data"] = json!(["org.bluez.Device1",{"Connected":{"data":false}},[]]);
        assert_eq!(parse_event(&message), Some(Event::DevicesChanged));
        let message = json!({"interface":"org.bluez.Device1","member":"Disconnect","path":"/org/bluez/hci0/dev_keyboard"});
        assert_eq!(
            parse_event(&message),
            Some(Event::Disconnect("/org/bluez/hci0/dev_keyboard".to_owned()))
        );
    }
}
