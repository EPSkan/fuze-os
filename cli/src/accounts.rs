use fuze::i18n::tr;
use fuze::tr as trf;
mod browser;
mod cache;
mod contacts;
pub use contacts::run as contacts;
mod dav;
mod google;
mod http;
mod icalendar;
mod keyring;
mod microsoft;
mod sync;
mod vcard;
use sync::sync_one;

use crate::config::Store;
use clap::Subcommand;
use serde_json::{Value as Json, json};
use std::{
    fs,
    io::{self, Read},
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SYNC_INTERVAL_SECONDS: i64 = 15 * 60;
const EVENT_HORIZON_DAYS: i64 = 30;

#[derive(Subcommand)]
pub enum AccountsAction {
    List,
    OpenFile,
    Connect {
        #[arg(value_parser=["google","icloud","microsoft"])]
        provider: String,
        #[arg(long)]
        email: Option<String>,
        #[arg(long, default_value_t=true, action=clap::ArgAction::Set)]
        calendars: bool,
        #[arg(long, default_value_t=false, action=clap::ArgAction::Set)]
        contacts: bool,
        #[arg(long)]
        account: Option<String>,
    },
    Disconnect {
        account: String,
    },
    Set {
        account: String,
        #[arg(long)]
        calendars: Option<bool>,
        #[arg(long)]
        contacts: Option<bool>,
    },
    Select {
        account: String,
        calendars: Vec<String>,
    },
    Sync {
        #[arg(long)]
        if_stale: bool,
    },
}
#[derive(Subcommand)]
pub enum CalendarAction {
    List,
}
#[derive(Subcommand)]
pub enum ContactsAction {
    Install,
    List {
        #[arg(long)]
        account: Option<String>,
    },
    Save {
        account: String,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        etag: Option<String>,
    },
    Delete {
        account: String,
        id: String,
        etag: String,
    },
}
pub fn text<'a>(value: &'a Json, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .ok_or_else(|| trf!("Missing account field: {key}", key).into())
}
fn accounts(store: &Store) -> Result<Vec<Json>> {
    Ok(store.list("accounts.accounts")?)
}
fn find<'a>(accounts: &'a mut [Json], id: &str) -> Result<&'a mut Json> {
    accounts
        .iter_mut()
        .find(|a| a["id"] == id)
        .ok_or_else(|| tr("Connected account not found").into())
}
fn save(store: &Store, accounts: &[Json]) -> Result<()> {
    store.set_tables("accounts.accounts", accounts)?;
    Ok(())
}
fn enabled(account: &Json, key: &str) -> bool {
    account[key].as_bool().unwrap_or(false)
}
fn stdin_json() -> Result<Json> {
    let mut input = String::new();
    io::stdin().take(64 * 1024).read_to_string(&mut input)?;
    Ok(serde_json::from_str(input.trim())?)
}
fn icloud<'a>(
    client: &'a reqwest::blocking::Client,
    account: &'a Json,
    secret: &'a Json,
) -> Result<dav::Dav<'a>> {
    Ok(dav::Dav {
        http: client,
        account: text(account, "email")?,
        password: text(secret, "password")?,
    })
}
fn snapshot(store: &Store, dir: &std::path::Path) -> Result<Json> {
    let mut result = Vec::new();
    for mut account in accounts(store)? {
        account["cache"] = cache::read(dir, text(&account, "id")?)?;
        result.push(account);
    }
    Ok(json!({"accounts":result}))
}
pub fn run(action: AccountsAction) -> Result<()> {
    let store = Store::from_env();
    let dir = cache::directory()?;
    if matches!(action, AccountsAction::List) {
        println!("{}", snapshot(&store, &dir)?);
        return Ok(());
    }
    let _lock = cache::lock(&dir)?;
    let mut all = accounts(&store)?;
    match action {
        AccountsAction::List => unreachable!(),
        AccountsAction::OpenFile => {
            let path = store.user_path("accounts");
            fs::create_dir_all(path.parent().expect("a configuration directory"))?;
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.into()),
            }
            if !std::process::Command::new("xdg-open")
                .arg(path)
                .stdout(std::process::Stdio::null())
                .status()?
                .success()
            {
                return Err(tr("Could not open the file").into());
            }
        }
        AccountsAction::Connect {
            provider,
            email,
            calendars,
            contacts,
            account,
        } => {
            let client = http::client()?;
            let keyring = keyring::Keyring::open()?;
            let existing = account
                .as_ref()
                .map(|id| find(&mut all, id).map(|a| a.clone()))
                .transpose()?;
            if existing.as_ref().is_some_and(|a| a["provider"] != provider) {
                return Err(tr("Account provider cannot change").into());
            }
            let (email, secret) = if provider == "google" {
                google::connect(
                    &client,
                    text(&store.get("accounts")?, "google_client_id")?,
                    calendars,
                    contacts,
                )?
            } else if provider == "microsoft" {
                if contacts {
                    return Err(tr("Microsoft contacts are not supported yet").into());
                }
                microsoft::connect(
                    &client,
                    text(&store.get("accounts")?, "microsoft_client_id")?,
                )?
            } else {
                let email = email.ok_or_else(|| tr("The iCloud email address is required"))?;
                let mut password = String::new();
                io::stdin().take(1024).read_to_string(&mut password)?;
                let password = password.trim();
                if password.is_empty() {
                    return Err(tr("An Apple app-specific password is required").into());
                }
                let secret = json!({"password":password});
                let provisional = json!({"email":email});
                let dav = icloud(&client, &provisional, &secret)?;
                // Credentials are verified even if both integrations are initially disabled.
                dav.discover(calendars || !contacts)?;
                if contacts {
                    dav.discover(false)?;
                }
                (email, secret)
            };
            if existing.as_ref().is_some_and(|a| a["email"] != email) {
                return Err(tr("Reconnect using the same account").into());
            }
            let index = all
                .iter()
                .position(|a| a["provider"] == provider && a["email"] == email);
            let mut entry = index
                .map(|i| all[i].clone())
                .unwrap_or_else(|| json!({"id":google_id(),"visible":[],"selection_set":false}));
            entry["provider"] = json!(provider);
            entry["email"] = json!(email);
            entry["calendars"] = json!(calendars);
            entry["contacts"] = json!(contacts);
            keyring.put(text(&entry, "id")?, &secret)?;
            if let Some(i) = index {
                all[i] = entry.clone();
            } else {
                all.push(entry.clone());
            }
            if let Err(error) = save(&store, &all) {
                if index.is_none() {
                    keyring.remove(text(&entry, "id")?)?;
                }
                return Err(error);
            }
            sync_one(&store, &dir, &entry, &client, &keyring)?;
        }
        AccountsAction::Disconnect { account } => {
            let entry = find(&mut all, &account)?.clone();
            let keyring = keyring::Keyring::open()?;
            let remote = if entry["provider"] == "google" {
                keyring
                    .get(&account)
                    .and_then(|s| google::revoke(&http::client()?, &s))
            } else {
                Ok(())
            };
            keyring.remove(&account)?;
            all.retain(|a| a["id"] != account);
            save(&store, &all)?;
            match fs::remove_file(cache::path(&dir, &account)?) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
            remote?;
        }
        AccountsAction::Set {
            account,
            calendars,
            contacts,
        } => {
            let entry = find(&mut all, &account)?;
            if entry["provider"] == "microsoft" && contacts == Some(true) {
                return Err(tr("Microsoft contacts are not supported yet").into());
            }
            if entry["provider"] == "google"
                && (calendars == Some(true) && !enabled(entry, "calendars")
                    || contacts == Some(true) && !enabled(entry, "contacts"))
            {
                return Err(tr("Reconnect Google to grant the newly enabled permissions").into());
            }
            if let Some(value) = calendars {
                entry["calendars"] = json!(value);
            }
            if let Some(value) = contacts {
                entry["contacts"] = json!(value);
            }
            let entry = entry.clone();
            save(&store, &all)?;
            sync_one(
                &store,
                &dir,
                &entry,
                &http::client()?,
                &keyring::Keyring::open()?,
            )?;
        }
        AccountsAction::Select { account, calendars } => {
            let entry = find(&mut all, &account)?;
            let cached = cache::read(&dir, &account)?;
            let available = cached["calendars"]
                .as_array()
                .ok_or_else(|| tr("No calendars have been synchronized"))?;
            if calendars
                .iter()
                .any(|id| !available.iter().any(|c| c["id"] == *id))
            {
                return Err(tr("Selected calendar not found").into());
            }
            entry["visible"] = json!(calendars);
            entry["selection_set"] = json!(true);
            save(&store, &all)?;
        }
        AccountsAction::Sync { if_stale } => {
            if all.is_empty() {
                println!("{}", json!({"accounts":[]}));
                return Ok(());
            }
            if if_stale
                && all.iter().all(|entry| {
                    cache::read(&dir, entry["id"].as_str().unwrap_or_default()).is_ok_and(|cache| {
                        cache["synced_at"].as_i64().is_some_and(|time| {
                            chrono::Utc::now().timestamp() - time < SYNC_INTERVAL_SECONDS
                        })
                    })
                })
            {
                println!("{}", snapshot(&store, &dir)?);
                return Ok(());
            }
            let client = http::client()?;
            let keyring = keyring::Keyring::open()?;
            let mut failed = false;
            for entry in &all {
                let old = cache::read(&dir, text(entry, "id")?)?;
                let stale = old["synced_at"]
                    .as_i64()
                    .is_none_or(|t| chrono::Utc::now().timestamp() - t >= SYNC_INTERVAL_SECONDS);
                if (!if_stale || stale) && sync_one(&store, &dir, entry, &client, &keyring).is_err()
                {
                    failed = true;
                }
            }
            println!("{}", snapshot(&store, &dir)?);
            if failed {
                return Err(
                    tr("Some accounts could not synchronize; check Accounts in Settings").into(),
                );
            }
            return Ok(());
        }
    }
    println!("{}", snapshot(&store, &dir)?);
    Ok(())
}
fn google_id() -> String {
    oauth2::CsrfToken::new_random().secret().to_owned()
}
pub fn calendar(_action: CalendarAction) -> Result<()> {
    let store = Store::from_env();
    let dir = cache::directory()?;
    let mut events = Vec::new();
    let mut status = Vec::new();
    for account in accounts(&store)? {
        if !enabled(&account, "calendars") {
            continue;
        }
        let cached = cache::read(&dir, text(&account, "id")?)?;
        status.push(json!({"account":account["id"],"email":account["email"],"synced_at":cached["calendar_synced_at"].as_i64().or_else(||cached["synced_at"].as_i64()),"error":cached["calendar_error"].as_str().or_else(||cached["error"].as_str())}));
        for event in cached["events"].as_array().into_iter().flatten() {
            if enabled(&account, "selection_set")
                && !account["visible"]
                    .as_array()
                    .is_some_and(|a| a.contains(&event["calendar"]))
            {
                continue;
            }
            let mut event = event.clone();
            event["account"] = account["id"].clone();
            events.push(event);
        }
    }
    events.sort_by(|a, b| a["start"].as_str().cmp(&b["start"].as_str()));
    println!("{}", json!({"events":events,"accounts":status}));
    Ok(())
}
