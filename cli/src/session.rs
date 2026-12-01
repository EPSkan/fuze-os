//! The session's own actions, for the power tab, the launcher and the power key. Suspending turns
//! the screens off, then locks behind the black, so the screen shows the lock when the computer
//! wakes, never the open session, and the lock never flashes on its way to sleep. logind lets
//! the active session sleep, restart and shut down without sudo. The guard does the same for a
//! sleep logind starts itself (the lid, ADR 0050).

use fuze::i18n::tr;
use serde_json::{Value as Json, json};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::thread::sleep;
use std::time::{Duration, Instant};

use clap::Subcommand;

use crate::sound::Event;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// How long the shell has to show its lock: past it, the computer stays awake.
const LOCK_TIMEOUT: Duration = Duration::from_secs(5);
const LOCK_POLL: Duration = Duration::from_millis(100);

#[derive(Subcommand)]
pub enum SessionAction {
    /// Lock the screen.
    Lock,
    /// Lock the screen, then put the computer to sleep.
    Suspend,
    /// Close the session and its apps.
    Logout,
    /// Restart the computer.
    Restart,
    /// Turn the computer off.
    Shutdown,
    /// Hold every sleep until the screen is locked, and turn the screens on when the computer
    /// wakes. Runs as a user service (fuze-sleep-guard).
    Guard,
    /// Open the first account's session when the login screen would have nothing to ask.
    Open,
}

pub fn run(action: SessionAction) -> Result {
    match action {
        SessionAction::Lock => lock(),
        SessionAction::Suspend => suspend(),
        SessionAction::Logout => farewell(Event::Logout, "uwsm", &["stop"]),
        SessionAction::Restart => farewell(Event::Restart, "systemctl", &["reboot"]),
        SessionAction::Shutdown => farewell(Event::Shutdown, "systemctl", &["poweroff"]),
        SessionAction::Guard => guard(),
        SessionAction::Open => {
            let first = crate::users::accounts(
                &crate::output("getent", &["passwd"])?,
                &crate::output("getent", &["group", "wheel"])?,
            )
            .into_iter()
            .next()
            .ok_or(tr("no account to open"))?;
            let mut greetd = UnixStream::connect(std::env::var("GREETD_SOCK")?)?;
            if open(&mut greetd, &first.login)? {
                Ok(())
            } else {
                Err(tr("the login screen has to ask").into())
            }
        }
    }
}

/// greetd's protocol: each message a JSON object after its length, in native byte order.
fn ask(greetd: &mut (impl Read + Write), request: Json) -> Result<Json> {
    let body = request.to_string();
    greetd.write_all(&(body.len() as u32).to_ne_bytes())?;
    greetd.write_all(body.as_bytes())?;
    let mut length = [0; 4];
    greetd.read_exact(&mut length)?;
    let mut reply = vec![0; u32::from_ne_bytes(length) as usize];
    greetd.read_exact(&mut reply)?;
    Ok(serde_json::from_slice(&reply)?)
}

/// Whether the session started. Notices (info, error) are acknowledged; a question cancels.
fn open(greetd: &mut (impl Read + Write), login: &str) -> Result<bool> {
    let mut reply = ask(
        greetd,
        json!({ "type": "create_session", "username": login }),
    )?;
    while reply["type"] == "auth_message" {
        if matches!(
            reply["auth_message_type"].as_str(),
            Some("secret" | "visible")
        ) {
            ask(greetd, json!({ "type": "cancel_session" }))?;
            return Ok(false);
        }
        reply = ask(greetd, json!({ "type": "post_auth_message_response" }))?;
    }
    if reply["type"] != "success" {
        return Ok(false);
    }
    let started = ask(
        greetd,
        json!({ "type": "start_session", "cmd": ["fuze-login"], "env": [] }),
    )?;
    Ok(started["type"] == "success")
}

fn lock() -> Result {
    crate::output("fuze-shell", &["ipc", "call", "lock", "lock"])?;
    Ok(())
}

fn locked() -> Result {
    crate::output("fuze-shell", &["ipc", "call", "lock", "sleep"])?;
    let start = Instant::now();
    while crate::output("fuze-shell", &["ipc", "call", "lock", "isLocked"])?.trim() != "true" {
        if start.elapsed() > LOCK_TIMEOUT {
            return Err(tr("the screen did not lock, the computer stays awake").into());
        }
        sleep(LOCK_POLL);
    }
    Ok(())
}

fn suspend() -> Result {
    locked()?;
    farewell(Event::Sleep, "systemctl", &["suspend"])
}

/// logind waits for a delay inhibitor at most InhibitDelayMaxSec (5 s by default), then sleeps
/// anyway: the lock is asked for at once, and the lid already asked for it as it closed.
fn guard() -> Result {
    let bus = zbus::blocking::Connection::system()?;
    let manager = zbus::blocking::Proxy::new(
        &bus,
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    )?;
    let inhibit = || -> Result<zbus::zvariant::OwnedFd> {
        Ok(manager.call(
            "Inhibit",
            &("sleep", "Fuze", "Lock the screen before sleeping", "delay"),
        )?)
    };
    let mut held = Some(inhibit()?);
    for signal in manager.receive_signal("PrepareForSleep")? {
        if signal.body().deserialize::<bool>()? {
            if let Err(error) = locked() {
                eprintln!("fuze: {error}");
            }
            held = None;
        } else {
            // Hyprland wakes with the screens as they were: off, if they had gone off before the
            // sleep, and opening the lid is no input that turns them on.
            let _ = crate::status("hyprctl", &["dispatch", "hl.dsp.dpms({ action = \"on\" })"]);
            held = Some(inhibit()?);
            // Its own thread: a sleep asked for while it plays is still guarded.
            std::thread::spawn(|| crate::sound::hear(Event::Wake));
        }
    }
    drop(held);
    Ok(())
}

/// The event's sound is heard to its end before the session goes.
fn farewell(event: Event, program: &str, args: &[&str]) -> Result {
    crate::sound::hear(event);
    crate::status(program, args)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// greetd's side: answers each request with the next reply, and gives back what it was asked.
    fn greetd(replies: Vec<Json>) -> (UnixStream, std::thread::JoinHandle<Vec<String>>) {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        let server = std::thread::spawn(move || {
            replies
                .into_iter()
                .map(|reply| {
                    let mut length = [0; 4];
                    theirs.read_exact(&mut length).unwrap();
                    let mut request = vec![0; u32::from_ne_bytes(length) as usize];
                    theirs.read_exact(&mut request).unwrap();
                    let body = reply.to_string();
                    theirs
                        .write_all(&(body.len() as u32).to_ne_bytes())
                        .unwrap();
                    theirs.write_all(body.as_bytes()).unwrap();
                    serde_json::from_slice::<Json>(&request).unwrap()["type"]
                        .as_str()
                        .unwrap()
                        .to_owned()
                })
                .collect()
        });
        (ours, server)
    }

    #[test]
    fn a_session_without_questions_starts() {
        let (mut stream, server) = greetd(vec![
            json!({ "type": "auth_message", "auth_message_type": "info", "auth_message": "hi" }),
            json!({ "type": "success" }),
            json!({ "type": "success" }),
        ]);
        assert!(open(&mut stream, "dev").unwrap());
        assert_eq!(
            server.join().unwrap(),
            [
                "create_session",
                "post_auth_message_response",
                "start_session"
            ]
        );
    }

    #[test]
    fn a_password_question_leaves_it_to_the_login_screen() {
        let (mut stream, server) = greetd(vec![
            json!({ "type": "auth_message", "auth_message_type": "secret", "auth_message": "Password: " }),
            json!({ "type": "success" }),
        ]);
        assert!(!open(&mut stream, "dev").unwrap());
        assert_eq!(server.join().unwrap(), ["create_session", "cancel_session"]);
    }
}
