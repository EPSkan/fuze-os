//! Exercise the real CLI and agent on a private bus, never the machine's Bluetooth.
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value as Json, json};
use zbus::{blocking::connection::Builder, message::Header, zvariant::ObjectPath};

const DEVICE: &str = "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF";

#[derive(Default)]
struct State {
    agent: Option<(String, String)>,
    calls: Vec<String>,
    paired: bool,
    trusted: bool,
    pairable: bool,
}

struct Manager(Arc<Mutex<State>>);
#[zbus::interface(name = "org.bluez.AgentManager1")]
impl Manager {
    fn register_agent(
        &self,
        path: ObjectPath<'_>,
        capability: &str,
        #[zbus(header)] header: Header<'_>,
    ) {
        assert_eq!(capability, "KeyboardDisplay");
        let mut state = self.0.lock().unwrap();
        state.agent = Some((header.sender().unwrap().to_string(), path.to_string()));
        state.calls.push("Register".into());
    }
    fn unregister_agent(&self, _path: ObjectPath<'_>) {
        let mut state = self.0.lock().unwrap();
        state.agent = None;
        state.calls.push("Unregister".into());
    }
}

struct Adapter(Arc<Mutex<State>>);
#[zbus::interface(name = "org.bluez.Adapter1")]
impl Adapter {
    #[zbus(property)]
    fn address(&self) -> &str {
        "00:00:00:00:00:01"
    }
    #[zbus(property)]
    fn powered(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn pairable(&self) -> bool {
        self.0.lock().unwrap().pairable
    }
    #[zbus(property)]
    fn set_pairable(&self, pairable: bool) {
        self.0.lock().unwrap().pairable = pairable;
    }
}

struct Device {
    state: Arc<Mutex<State>>,
    mode: &'static str,
}
#[zbus::interface(name = "org.bluez.Device1")]
impl Device {
    #[zbus(property)]
    fn address(&self) -> &str {
        "AA:BB:CC:DD:EE:FF"
    }
    #[zbus(property)]
    fn name(&self) -> &str {
        "Test keyboard"
    }
    #[zbus(property)]
    fn paired(&self) -> bool {
        self.state.lock().unwrap().paired
    }
    #[zbus(property)]
    fn connected(&self) -> bool {
        false
    }
    #[zbus(property)]
    fn trusted(&self) -> bool {
        self.state.lock().unwrap().trusted
    }
    #[zbus(property)]
    fn set_trusted(&self, trusted: bool) {
        let mut state = self.state.lock().unwrap();
        state.trusted = trusted;
        state.calls.push("Trusted".into());
    }
    fn connect(&self) {
        self.state.lock().unwrap().calls.push("Connect".into());
    }
    fn cancel_pairing(&self) {
        self.state.lock().unwrap().calls.push("Cancel".into());
    }

    async fn pair(
        &self,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> zbus::fdo::Result<()> {
        assert!(
            self.state.lock().unwrap().pairable,
            "pairing would not retain its key"
        );
        let (destination, path) = self.state.lock().unwrap().agent.clone().unwrap();
        let agent = zbus::Proxy::new(connection, destination, path, "org.bluez.Agent1").await?;
        let device = ObjectPath::try_from(DEVICE).unwrap();
        match self.mode {
            "pin" => {
                let pin: String = agent.call("RequestPinCode", &(device,)).await?;
                if pin != "abcd" {
                    return Err(zbus::fdo::Error::Failed("Wrong PIN".into()));
                }
            }
            "passkey" => {
                let passkey: u32 = agent.call("RequestPasskey", &(device,)).await?;
                assert_eq!(passkey, 42);
            }
            "display" => {
                agent
                    .call::<_, _, ()>("DisplayPasskey", &(device.clone(), 42u32, 0u16))
                    .await?;
                agent
                    .call::<_, _, ()>("DisplayPasskey", &(device.clone(), 42u32, 3u16))
                    .await?;
                agent
                    .call::<_, _, ()>("RequestConfirmation", &(device, 42u32))
                    .await?;
            }
            "confirm" | "cancel" | "client_cancel" | "restart" => {
                agent
                    .call::<_, _, ()>("RequestConfirmation", &(device, 42u32))
                    .await?;
            }
            "foreign" => {
                let other = ObjectPath::try_from("/org/bluez/hci0/dev_FF_FF_FF_FF_FF_FF").unwrap();
                assert!(
                    agent
                        .call::<_, _, ()>("RequestAuthorization", &(other,))
                        .await
                        .is_err()
                );
                agent
                    .call::<_, _, ()>("RequestConfirmation", &(device, 42u32))
                    .await?;
            }
            _ => {
                agent
                    .call::<_, _, ()>("RequestAuthorization", &(device,))
                    .await?;
            }
        }
        let mut state = self.state.lock().unwrap();
        state.paired = true;
        state.calls.push("Pair".into());
        Ok(())
    }
}

struct Bus(Child);
impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn pairing(mode: &'static str, answer: Option<Json>) -> (bool, Vec<Json>, Vec<String>) {
    let mut bus = Bus(Command::new("dbus-daemon")
        .args(["--session", "--nofork", "--print-address=1"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap());
    let mut address = String::new();
    BufReader::new(bus.0.stdout.take().unwrap())
        .read_line(&mut address)
        .unwrap();
    let initially_pairable = mode == "already_pairable";
    let state = Arc::new(Mutex::new(State {
        pairable: initially_pairable,
        ..State::default()
    }));
    let _server = Builder::address(address.trim())
        .unwrap()
        .name("org.bluez")
        .unwrap()
        .serve_at("/", zbus::fdo::ObjectManager)
        .unwrap()
        .serve_at("/org/bluez", Manager(state.clone()))
        .unwrap()
        .serve_at("/org/bluez/hci0", Adapter(state.clone()))
        .unwrap()
        .serve_at(
            DEVICE,
            Device {
                state: state.clone(),
                mode,
            },
        )
        .unwrap()
        .build()
        .unwrap();
    let mut child = Command::new("timeout")
        .args([
            "15",
            env!("CARGO_BIN_EXE_fuze"),
            "bluetooth",
            "connect",
            "AA:BB:CC:DD:EE:FF",
            "--json",
        ])
        .env("DBUS_SYSTEM_BUS_ADDRESS", address.trim())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take();
    if answer.is_none() {
        stdin.take();
    }
    let mut events = Vec::new();
    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        let event: Json = serde_json::from_str(&line.unwrap()).unwrap();
        if event["id"].is_number() && mode == "restart" {
            _server.clone().close().unwrap();
        }
        if event["id"].is_number() && mode == "foreign" {
            let (destination, path) = state.lock().unwrap().agent.clone().unwrap();
            let intruder = Builder::address(address.trim()).unwrap().build().unwrap();
            let proxy =
                zbus::blocking::Proxy::new(&intruder, destination, path, "org.bluez.Agent1")
                    .unwrap();
            assert!(proxy.call::<_, _, ()>("Cancel", &()).is_err());
        }
        if event["id"].is_number() && mode == "cancel" {
            let (destination, path) = state.lock().unwrap().agent.clone().unwrap();
            zbus::blocking::Proxy::new(&_server, destination, path, "org.bluez.Agent1")
                .unwrap()
                .call::<_, _, ()>("Cancel", &())
                .unwrap();
        }
        if event["id"].is_number()
            && mode != "cancel"
            && mode != "restart"
            && let (Some(input), Some(answer)) = (stdin.as_mut(), answer.as_ref())
        {
            let reply = if mode == "client_cancel" {
                json!({"cancel":true})
            } else {
                json!({"id":event["id"],"value":answer})
            };
            writeln!(input, "{reply}").unwrap();
        }
        events.push(event);
    }
    stdin.take();
    let output = child.wait_with_output().unwrap();
    assert_ne!(
        output.status.code(),
        Some(124),
        "pairing hung: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let calls = state.lock().unwrap().calls.clone();
    if mode != "restart" {
        assert_eq!(state.lock().unwrap().pairable, initially_pairable);
    }
    assert!(
        state.lock().unwrap().agent.is_none() || (mode == "restart" && _server.is_closed()),
        "temporary agent was left registered"
    );
    (output.status.success(), events, calls)
}

#[test]
fn pin_passkey_confirmation_and_display_complete_before_trust_and_connection() {
    for (mode, answer) in [
        ("pin", json!("abcd")),
        ("passkey", json!("000042")),
        ("confirm", json!(true)),
        ("display", json!(true)),
    ] {
        let (success, events, calls) = pairing(mode, Some(answer));
        assert!(success, "{mode}: {events:?} {calls:?}");
        assert_eq!(
            calls,
            ["Register", "Pair", "Unregister", "Trusted", "Connect"]
        );
        if mode == "display" {
            let displayed: Vec<_> = events
                .iter()
                .filter(|event| event["event"] == "display_code")
                .collect();
            assert_eq!(displayed[0]["code"], "000042");
            assert_eq!(displayed[1]["entered"], 3);
        }
    }
}

#[test]
fn failed_or_canceled_authentication_never_trusts_or_connects() {
    for (mode, answer) in [
        ("pin", Some(json!(""))),
        ("passkey", Some(json!("1000000"))),
        ("confirm", Some(json!(false))),
        ("confirm", None),
        ("cancel", Some(json!(true))),
        ("client_cancel", Some(json!(true))),
        ("restart", Some(json!(true))),
    ] {
        let (success, _, calls) = pairing(mode, answer);
        assert!(!success, "{mode}");
        assert!(
            !calls
                .iter()
                .any(|call| call == "Trusted" || call == "Connect")
        );
    }
}

#[test]
fn just_works_needs_no_stdin_and_other_devices_are_rejected() {
    for mode in ["just_works", "foreign", "already_pairable"] {
        let (success, _, _) = pairing(
            mode,
            if mode == "foreign" {
                Some(json!(true))
            } else {
                None
            },
        );
        assert!(success, "{mode}");
    }
}
