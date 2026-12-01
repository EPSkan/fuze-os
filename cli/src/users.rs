//! The people who use this computer: accounts listed from the user database, changed through
//! AccountsService, which asks for an administrator's password (polkit) when it has to. The
//! fingerprints of the person using the computer go through fprintd.

mod fingerprint;
mod keyring;

use fuze::{i18n::tr, tr as trf};
use std::io::Write;
use std::process::{Command as Process, Stdio};
use std::time::Duration;
use zbus::blocking::{Connection, Proxy, connection};
use zbus::proxy::MethodFlags;
use zbus::zvariant::{DynamicDeserialize, DynamicType, OwnedObjectPath};

use clap::Subcommand;
use serde_json::{Value as Json, json};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Subcommand)]
pub enum UsersAction {
    /// Every person's account, as JSON.
    List,
    /// Create an account. Its password is read from stdin.
    Add {
        login: String,
        /// The name shown, "Ada Lovelace".
        name: String,
        #[arg(long)]
        admin: bool,
    },
    /// Delete an account and its files.
    Remove { login: String },
    /// Make an account an administrator, or not.
    Admin {
        login: String,
        #[arg(action = clap::ArgAction::Set)]
        on: bool,
    },
    /// Change the name shown.
    Rename { login: String, name: String },
    /// Change the password, read from stdin. For your own account: the current one, then the new
    /// one, a line each, and the login keyring follows.
    Password { login: String },
    /// Show this picture for the account (PNG or JPEG), or none with an empty path.
    Picture { login: String, path: String },
    /// The fingerprints of the person using the computer.
    Fingerprints {
        #[command(subcommand)]
        action: FingerprintAction,
    },
}

#[derive(Subcommand)]
pub enum FingerprintAction {
    /// Whether there is a reader, and the fingers enrolled, as JSON.
    List,
    /// Enroll a finger (fprintd's name, e.g. right-index-finger). Prints one line per touch:
    /// `stage`, `retry <reason>`, then `done` or `failed <reason>`.
    Enroll { finger: String },
    /// Forget an enrolled finger.
    Remove { finger: String },
}

/// The fingers fprintd knows, in the order a hand shows them.
pub const FINGERS: &[&str] = &[
    "left-thumb",
    "left-index-finger",
    "left-middle-finger",
    "left-ring-finger",
    "left-little-finger",
    "right-thumb",
    "right-index-finger",
    "right-middle-finger",
    "right-ring-finger",
    "right-little-finger",
];

/// `fprintd-list <user>` -> whether a reader answered, and the enrolled fingers.
pub fn fingerprints(listing: &str) -> (bool, Vec<String>) {
    let reader = listing.lines().any(|line| {
        line.starts_with("Fingerprints for user") || line.contains("has no fingers enrolled")
    });
    let fingers = listing
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- #"))
        .filter_map(|entry| {
            entry
                .split_once(": ")
                .map(|(_, finger)| finger.trim().to_owned())
        })
        .collect();
    (reader, fingers)
}

/// One line of `fprintd-enroll` -> the event Settings shows, if it is one.
pub fn enroll_event(line: &str) -> Option<String> {
    let result = line.trim().strip_prefix("Enroll result: ")?;
    Some(match result {
        "enroll-stage-passed" => "stage".to_owned(),
        "enroll-completed" => "done".to_owned(),
        "enroll-retry-scan"
        | "enroll-swipe-too-short"
        | "enroll-finger-not-centered"
        | "enroll-remove-and-retry" => format!("retry {}", result.trim_start_matches("enroll-")),
        other => format!("failed {}", other.trim_start_matches("enroll-")),
    })
}

/// A person's account: a regular uid with a login shell.
#[derive(Debug, PartialEq)]
pub struct Account {
    pub login: String,
    pub name: String,
    pub uid: u32,
    pub admin: bool,
}

/// `getent passwd` and the members of `wheel` (`getent group wheel`) -> the people's accounts.
pub fn accounts(passwd: &str, wheel: &str) -> Vec<Account> {
    let admins: Vec<&str> = wheel
        .trim()
        .rsplit(':')
        .next()
        .unwrap_or_default()
        .split(',')
        .collect();
    passwd
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(':').collect();
            let [login, _, uid, _, gecos, _, shell] = fields[..] else {
                return None;
            };
            let uid: u32 = uid.parse().ok()?;
            let person = (1000..60000).contains(&uid)
                && !shell.ends_with("nologin")
                && !shell.ends_with("false");
            person.then(|| Account {
                login: login.to_owned(),
                name: gecos
                    .split(',')
                    .next()
                    .filter(|name| !name.is_empty())
                    .unwrap_or(login)
                    .to_owned(),
                uid,
                admin: admins.contains(&login),
            })
        })
        .collect()
}

/// A login the system accepts (shadow-utils' default rule), not taken yet.
pub fn valid_login(login: &str) -> Result {
    let ok = login.len() <= 32
        && login
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && login
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    if ok {
        Ok(())
    } else {
        Err(trf!(
            "'{login}' is not a login: lowercase letters, digits, - and _, starting with a letter",
            login
        )
        .into())
    }
}

pub fn run(action: UsersAction) -> Result {
    let list = || -> Result<Vec<Account>> {
        Ok(accounts(
            &crate::output("getent", &["passwd"])?,
            &crate::output("getent", &["group", "wheel"])?,
        ))
    };
    let me = std::env::var("USER").unwrap_or_default();
    match action {
        UsersAction::List => {
            let accounts: Vec<Json> = list()?
                .iter()
                .map(|account| {
                    let picture = picture(&account.login);
                    // Fuze's face stands in for a picture never chosen (ADR 0066); "picture" stays
                    // the chosen one.
                    let avatar = if picture.is_empty() {
                        fuze::i18n::share_path()
                            .join("avatars/le-colis.jpg")
                            .to_string_lossy()
                            .into_owned()
                    } else {
                        picture.clone()
                    };
                    json!({
                        "login": account.login,
                        "name": account.name,
                        "uid": account.uid,
                        "admin": account.admin,
                        "me": account.login == me,
                        "picture": picture,
                        "avatar": avatar,
                    })
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&accounts)?);
        }
        UsersAction::Add { login, name, admin } => {
            valid_login(&login)?;
            if list()?.iter().any(|account| account.login == login) {
                return Err(trf!("there is already an account '{login}'", login).into());
            }
            let password = read_password()?;
            let user: OwnedObjectPath = accounts_call(
                "/org/freedesktop/Accounts",
                "org.freedesktop.Accounts",
                "CreateUser",
                &(&login, &name, i32::from(admin)),
            )?;
            set_password(&user, &password)?;
        }
        UsersAction::Remove { login } => {
            if login == me {
                return Err(tr("you cannot delete the account you are using").into());
            }
            let accounts = list()?;
            let account = find(&accounts, &login)?;
            last_admin_guard(&accounts, &login)?;
            accounts_call::<()>(
                "/org/freedesktop/Accounts",
                "org.freedesktop.Accounts",
                "DeleteUser",
                &(i64::from(account.uid), true),
            )?;
        }
        UsersAction::Admin { login, on } => {
            find(&list()?, &login)?;
            if !on {
                last_admin_guard(&list()?, &login)?;
            }
            let user = user_path(&login)?;
            accounts_call::<()>(
                &user,
                "org.freedesktop.Accounts.User",
                "SetAccountType",
                &(i32::from(on),),
            )?;
        }
        UsersAction::Rename { login, name } => {
            find(&list()?, &login)?;
            let user = user_path(&login)?;
            accounts_call::<()>(
                &user,
                "org.freedesktop.Accounts.User",
                "SetRealName",
                &(&name,),
            )?;
        }
        UsersAction::Password { login } => {
            find(&list()?, &login)?;
            if login != me {
                return set_password(&user_path(&login)?, &read_password()?);
            }
            let (current, password) = (read_password()?, read_password()?);
            keyring::change(&current, &password, || {
                set_password(&user_path(&login)?, &password)
            })?;
        }
        UsersAction::Picture { login, path } => {
            find(&list()?, &login)?;
            if !path.is_empty() && !std::path::Path::new(&path).is_file() {
                return Err(trf!("no picture at '{path}'", path).into());
            }
            // AccountsService copies the file into its own folder; an empty path removes it.
            accounts_call::<()>(
                &user_path(&login)?,
                "org.freedesktop.Accounts.User",
                "SetIconFile",
                &(&path,),
            )?;
        }
        UsersAction::Fingerprints { action } => fingerprint::run(action, &me)?,
    }
    Ok(())
}

fn find<'a>(accounts: &'a [Account], login: &str) -> Result<&'a Account> {
    accounts
        .iter()
        .find(|account| account.login == login)
        .ok_or_else(|| trf!("no account '{login}'", login).into())
}

/// Someone must stay able to administer the computer.
fn last_admin_guard(accounts: &[Account], login: &str) -> Result {
    let others = accounts
        .iter()
        .filter(|account| account.admin && account.login != login)
        .count();
    if others == 0 {
        Err(trf!(
            "'{login}' is the last administrator: make another account one first",
            login
        )
        .into())
    } else {
        Ok(())
    }
}

fn read_password() -> Result<String> {
    let mut password = String::new();
    std::io::stdin().read_line(&mut password)?;
    let password = password.trim_end_matches(['\n', '\r']).to_owned();
    if password.is_empty() {
        return Err(tr("a password is needed").into());
    }
    Ok(password)
}

/// AccountsService stores a crypt(3) hash: SHA-512, made here, the password never on a command line.
fn set_password(user: &str, password: &str) -> Result {
    let mut openssl = Process::new("openssl")
        .args(["passwd", "-6", "-stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    writeln!(
        openssl.stdin.take().ok_or(tr("openssl has no stdin"))?,
        "{password}"
    )?;
    let hash = openssl.wait_with_output()?;
    let hash = String::from_utf8(hash.stdout)?.trim().to_owned();
    if !hash.starts_with("$6$") {
        return Err(tr("could not hash the password").into());
    }
    accounts_call(
        user,
        "org.freedesktop.Accounts.User",
        "SetPassword",
        &(&hash, ""),
    )
}

/// The account's picture file, or "" when it has none.
fn picture(login: &str) -> String {
    let icon = || -> Result<String> {
        let user = user_path(login)?;
        Ok(Proxy::new(
            &Connection::system()?,
            "org.freedesktop.Accounts",
            user.as_str(),
            "org.freedesktop.Accounts.User",
        )?
        .get_property("IconFile")?)
    };
    // A path that may not exist yet.
    icon()
        .ok()
        .filter(|path| std::path::Path::new(path).is_file())
        .unwrap_or_default()
}

fn user_path(login: &str) -> Result<String> {
    let user: OwnedObjectPath = accounts_call(
        "/org/freedesktop/Accounts",
        "org.freedesktop.Accounts",
        "FindUserByName",
        &(login,),
    )?;
    Ok(user.to_string())
}

/// The password prompt for an administrator appears on the desktop (polkit) while this waits.
fn accounts_call<R: for<'d> DynamicDeserialize<'d>>(
    path: &str,
    interface: &str,
    method: &str,
    body: &(impl zbus::export::serde::Serialize + DynamicType),
) -> Result<R> {
    let connection = connection::Builder::system()?
        .method_timeout(Duration::from_secs(120))
        .build()?;
    Proxy::new(&connection, "org.freedesktop.Accounts", path, interface)?
        .call_with_flags(method, MethodFlags::AllowInteractiveAuth.into(), body)
        .map_err(|error| match error {
            zbus::Error::MethodError(_, Some(message), _) => message.into(),
            error => error.into(),
        })
        .map(|reply| reply.expect("a reply: the call expects one"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWD: &str = "root:x:0:0::/root:/bin/bash
nobody:x:65534:65534:Kernel Overflow User:/:/usr/bin/nologin
dev:x:1000:1000:Dev Person,,,:/home/dev:/bin/bash
ada:x:1001:1001::/home/ada:/bin/zsh
svc:x:1002:1002::/var/lib/svc:/usr/bin/nologin
";

    #[test]
    fn people_are_regular_accounts_with_a_shell() {
        let list = accounts(PASSWD, "wheel:x:998:dev\n");
        assert_eq!(
            list,
            [
                Account {
                    login: "dev".into(),
                    name: "Dev Person".into(),
                    uid: 1000,
                    admin: true
                },
                Account {
                    login: "ada".into(),
                    name: "ada".into(),
                    uid: 1001,
                    admin: false
                },
            ]
        );
    }

    #[test]
    fn the_last_administrator_stays() {
        let list = accounts(PASSWD, "wheel:x:998:dev\n");
        assert!(last_admin_guard(&list, "dev").is_err());
        assert!(last_admin_guard(&list, "ada").is_ok());
    }

    #[test]
    fn fprintd_listings_read_as_reader_and_fingers() {
        let enrolled = "Using device /net/reactivated/Fprint/Device/0
Fingerprints for user dev on Synaptics Sensors (press):
 - #0: right-index-finger
 - #1: left-thumb
";
        assert_eq!(
            fingerprints(enrolled),
            (true, vec!["right-index-finger".into(), "left-thumb".into()])
        );
        let none = "Using device /net/reactivated/Fprint/Device/0
User dev has no fingers enrolled for Synaptics Sensors.
";
        assert_eq!(fingerprints(none), (true, vec![]));
        assert_eq!(fingerprints("No devices available\n"), (false, vec![]));
    }

    #[test]
    fn enroll_output_reads_as_events() {
        assert_eq!(enroll_event("Enrolling right-index-finger finger."), None);
        assert_eq!(
            enroll_event("Enroll result: enroll-stage-passed").as_deref(),
            Some("stage")
        );
        assert_eq!(
            enroll_event("Enroll result: enroll-completed").as_deref(),
            Some("done")
        );
        assert_eq!(
            enroll_event("Enroll result: enroll-finger-not-centered").as_deref(),
            Some("retry finger-not-centered")
        );
        assert_eq!(
            enroll_event("Enroll result: enroll-duplicate").as_deref(),
            Some("failed duplicate")
        );
    }

    #[test]
    fn logins_follow_the_system_rules() {
        assert!(valid_login("ada").is_ok());
        assert!(valid_login("ada-2").is_ok());
        assert!(valid_login("Ada").is_err());
        assert!(valid_login("2ada").is_err());
        assert!(valid_login("a d").is_err());
    }
}
