use super::Result;
use fuze::i18n::tr;
use serde_json::Value as Json;
use std::collections::HashMap;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

const DESTINATION: &str = "org.freedesktop.secrets";
const SERVICE_PATH: &str = "/org/freedesktop/secrets";
type Secret = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

pub struct Keyring {
    connection: Connection,
    session: OwnedObjectPath,
}
impl Keyring {
    pub fn open() -> Result<Self> {
        let connection = Connection::session()?;
        let service = proxy(&connection, SERVICE_PATH, "Service")?;
        let (_, session): (OwnedValue, OwnedObjectPath) =
            service.call("OpenSession", &("plain", Value::from("")))?;
        drop(service);
        Ok(Self {
            connection,
            session,
        })
    }
    fn items(&self, id: &str) -> Result<Vec<OwnedObjectPath>> {
        let attrs = HashMap::from([("application", "fuze"), ("account", id)]);
        let (unlocked, locked): (Vec<OwnedObjectPath>, Vec<OwnedObjectPath>) =
            proxy(&self.connection, SERVICE_PATH, "Service")?.call("SearchItems", &(attrs,))?;
        if !locked.is_empty() {
            return Err(tr("The login keyring is locked").into());
        }
        Ok(unlocked)
    }
    pub fn get(&self, id: &str) -> Result<Json> {
        let items = self.items(id)?;
        let item = items
            .first()
            .ok_or_else(|| tr("Account credentials are missing; reconnect the account"))?;
        let (_, _, bytes, _): Secret =
            proxy(&self.connection, item.as_str(), "Item")?.call("GetSecret", &(&self.session,))?;
        Ok(serde_json::from_slice(&bytes)?)
    }
    pub fn put(&self, id: &str, secret: &Json) -> Result<()> {
        let service = proxy(&self.connection, SERVICE_PATH, "Service")?;
        let collection: OwnedObjectPath = service.call("ReadAlias", &("default",))?;
        if collection.as_str() == "/" {
            return Err(tr("The login keyring is unavailable").into());
        }
        let collection = proxy(&self.connection, collection.as_str(), "Collection")?;
        if collection.get_property::<bool>("Locked")? {
            return Err(tr("The login keyring is locked").into());
        }
        let attrs = HashMap::from([("application", "fuze"), ("account", id)]);
        let props = HashMap::from([
            (
                "org.freedesktop.Secret.Item.Label",
                Value::from("Fuze connected account"),
            ),
            ("org.freedesktop.Secret.Item.Attributes", Value::from(attrs)),
        ]);
        let bytes = serde_json::to_vec(secret)?;
        let (_, prompt): (OwnedObjectPath, OwnedObjectPath) = collection.call(
            "CreateItem",
            &(
                props,
                (&self.session, Vec::<u8>::new(), bytes, "application/json"),
                true,
            ),
        )?;
        if prompt.as_str() != "/" {
            return Err(tr("Unlock the login keyring before connecting").into());
        }
        Ok(())
    }
    pub fn remove(&self, id: &str) -> Result<()> {
        for item in self.items(id)? {
            let prompt: OwnedObjectPath =
                proxy(&self.connection, item.as_str(), "Item")?.call("Delete", &())?;
            if prompt.as_str() != "/" {
                return Err(tr("Unlock the login keyring before disconnecting").into());
            }
        }
        Ok(())
    }
}
impl Drop for Keyring {
    fn drop(&mut self) {
        if let Ok(session) = proxy(&self.connection, self.session.as_str(), "Session") {
            let _ = session.call::<_, _, ()>("Close", &());
        }
    }
}
fn proxy<'a>(connection: &'a Connection, path: &'a str, interface: &str) -> Result<Proxy<'a>> {
    Ok(Proxy::new(
        connection,
        DESTINATION,
        ObjectPath::try_from(path)?,
        format!("org.freedesktop.Secret.{interface}"),
    )?)
}
