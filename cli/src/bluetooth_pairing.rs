//! A temporary BlueZ agent for the device explicitly chosen by the caller.
use fuze::i18n::tr;
use std::io::{BufRead, Write};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::Duration;

use serde_json::{Value as Json, json};
use zbus::{
    blocking::{Connection, Proxy, connection::Builder},
    message::Header,
    zvariant::ObjectPath,
};

const AGENT_PATH: &str = "/be/fuze/BluetoothAgent";
const PAIR_TIMEOUT_SECS: u64 = 120;

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
enum Error {
    Rejected(String),
    Canceled(String),
}

struct Session {
    device: String,
    owner: String,
    next: AtomicU64,
    input_closed: AtomicBool,
    canceled: AtomicBool,
    pending: Mutex<Option<(u64, async_channel::Sender<Json>)>>,
}

impl Session {
    fn validate(&self, header: &Header<'_>, device: &ObjectPath<'_>) -> Result<(), Error> {
        if header.sender().map(|name| name.as_str()) != Some(self.owner.as_str())
            || device.as_str() != self.device
        {
            return Err(Error::Rejected(tr("Unrequested Bluetooth device")));
        }
        Ok(())
    }

    fn emit(&self, event: Json) -> Result<(), Error> {
        let mut stdout = std::io::stdout().lock();
        writeln!(stdout, "{event}")
            .and_then(|()| stdout.flush())
            .map_err(|error| Error::Canceled(error.to_string()))
    }

    async fn ask(&self, kind: &str, code: Option<String>) -> Result<Json, Error> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (send, receive) = async_channel::bounded(1);
        {
            let mut pending = self.pending.lock().unwrap();
            if self.input_closed.load(Ordering::Acquire) || self.canceled.load(Ordering::Acquire) {
                return Err(Error::Canceled(tr("Pairing needs an answer on stdin")));
            }
            *pending = Some((id, send));
        }
        self.emit(json!({"event":kind,"id":id,"code":code}))?;
        let answer = receive
            .recv()
            .await
            .map_err(|error| Error::Canceled(error.to_string()))?;
        self.pending.lock().unwrap().take();
        if answer.is_null() {
            Err(Error::Canceled(tr("Pairing canceled")))
        } else {
            Ok(answer)
        }
    }

    fn cancel(&self) {
        self.canceled.store(true, Ordering::Release);
        if let Some((_, send)) = self.pending.lock().unwrap().take() {
            let _ = send.try_send(Json::Null);
        }
    }
}

struct Agent(Arc<Session>);

#[zbus::interface(name = "org.bluez.Agent1")]
impl Agent {
    async fn request_pin_code(
        &self,
        device: ObjectPath<'_>,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<String, Error> {
        self.0.validate(&header, &device)?;
        let answer = self.0.ask("request_pin", None).await?;
        let pin = answer
            .as_str()
            .filter(|pin| !pin.is_empty() && pin.len() <= 16 && pin.is_ascii())
            .ok_or_else(|| Error::Rejected(tr("PIN must contain 1 to 16 ASCII characters")))?;
        Ok(pin.to_owned())
    }

    async fn request_passkey(
        &self,
        device: ObjectPath<'_>,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<u32, Error> {
        self.0.validate(&header, &device)?;
        let answer = self.0.ask("request_passkey", None).await?;
        let passkey = answer
            .as_str()
            .filter(|key| {
                !key.is_empty() && key.len() <= 6 && key.bytes().all(|digit| digit.is_ascii_digit())
            })
            .and_then(|key| key.parse::<u32>().ok())
            .ok_or_else(|| Error::Rejected(tr("Passkey must contain up to six digits")))?;
        Ok(passkey)
    }

    async fn request_confirmation(
        &self,
        device: ObjectPath<'_>,
        passkey: u32,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), Error> {
        self.0.validate(&header, &device)?;
        if self.0.ask("confirm", Some(format!("{passkey:06}"))).await? == true {
            Ok(())
        } else {
            Err(Error::Rejected(tr("Pairing rejected")))
        }
    }

    fn display_pin_code(
        &self,
        device: ObjectPath<'_>,
        pincode: String,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), Error> {
        self.0.validate(&header, &device)?;
        self.0.emit(json!({"event":"display_code","code":pincode}))
    }

    fn display_passkey(
        &self,
        device: ObjectPath<'_>,
        passkey: u32,
        entered: u16,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), Error> {
        self.0.validate(&header, &device)?;
        self.0
            .emit(json!({"event":"display_code","code":format!("{passkey:06}"),"entered":entered}))
    }

    fn request_authorization(
        &self,
        device: ObjectPath<'_>,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), Error> {
        self.0.validate(&header, &device)
    }

    fn authorize_service(
        &self,
        device: ObjectPath<'_>,
        _uuid: String,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), Error> {
        self.0.validate(&header, &device)
    }

    fn cancel(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        if header.sender().map(|name| name.as_str()) != Some(self.0.owner.as_str()) {
            return Err(Error::Rejected(tr("Unrequested Bluetooth caller")));
        }
        self.0.cancel();
        self.0.emit(json!({"event":"cancel"}))
    }

    fn release(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        self.cancel(header)
    }
}

pub fn pair(adapter: &str, device: &str) -> Result<(), Box<dyn std::error::Error>> {
    let connection = Builder::system()?
        .method_timeout(Duration::from_secs(PAIR_TIMEOUT_SECS))
        .build()?;
    let owner: String = connection
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "GetNameOwner",
            &("org.bluez",),
        )?
        .body()
        .deserialize()?;
    let session = Arc::new(Session {
        device: device.into(),
        owner,
        next: AtomicU64::new(1),
        input_closed: AtomicBool::new(false),
        canceled: AtomicBool::new(false),
        pending: Mutex::new(None),
    });
    connection
        .object_server()
        .at(AGENT_PATH, Agent(session.clone()))?;
    let manager = Proxy::new(
        &connection,
        "org.bluez",
        "/org/bluez",
        "org.bluez.AgentManager1",
    )?;
    let agent = ObjectPath::try_from(AGENT_PATH)?;
    manager.call::<_, _, ()>("RegisterAgent", &(agent.clone(), "KeyboardDisplay"))?;
    std::thread::spawn({
        let (connection, session) = (connection.clone(), session.clone());
        move || read_answers(&connection, &session)
    });
    session.emit(json!({"event":"pairing"}))?;
    let adapter = Proxy::new(&connection, "org.bluez", adapter, "org.bluez.Adapter1")?;
    let pairable: bool = adapter.get_property("Pairable")?;
    // Without bondable mode, the kernel requests a temporary key even for an explicit Pair.
    adapter.set_property("Pairable", true)?;
    let result = Proxy::new(&connection, "org.bluez", device, "org.bluez.Device1")?
        .call::<_, _, ()>("Pair", &());
    session.cancel();
    let restored = adapter.set_property("Pairable", pairable);
    let unregistered = manager.call::<_, _, ()>("UnregisterAgent", &(agent,));
    session.emit(json!({"event":"complete"}))?;
    result?;
    restored?;
    unregistered.map_err(Into::into)
}

fn read_answers(connection: &Connection, session: &Session) {
    let mut explicit_cancel = false;
    for line in std::io::stdin().lock().lines() {
        let answer = line
            .ok()
            .and_then(|line| serde_json::from_str::<Json>(&line).ok());
        let Some(answer) = answer else {
            break;
        };
        if answer["cancel"] == true {
            explicit_cancel = true;
            break;
        }
        let pending = session.pending.lock().unwrap();
        if let Some((id, send)) = pending.as_ref()
            && answer["id"] == *id
        {
            let _ = send.try_send(answer["value"].clone());
        }
    }
    let awaiting_answer = {
        let pending = session.pending.lock().unwrap();
        session.input_closed.store(true, Ordering::Release);
        pending.is_some()
    };
    if !explicit_cancel && !awaiting_answer {
        return;
    }
    session.cancel();
    if let Ok(device) = Proxy::new(
        connection,
        "org.bluez",
        session.device.as_str(),
        "org.bluez.Device1",
    ) {
        let _ = device.call::<_, _, ()>("CancelPairing", &());
    }
}
