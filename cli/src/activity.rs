//! Something the system does that takes a while (an app installing, a download), shown by the
//! island until it ends (shell/Commons/Activity.qml). Without a shell (a command over SSH), it
//! only goes unseen: the work itself never depends on it.

use std::process::{Command, Stdio};

/// The island shows `title` until this is dropped, the work done or failed.
pub struct Activity {
    percent: Option<u8>,
}

/// The island's answer, empty without a shell.
fn tell(args: &[&str]) -> String {
    Command::new("fuze-shell")
        .args(["ipc", "call", "activity"])
        .args(args)
        .stderr(Stdio::null())
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_default()
}

impl Activity {
    pub fn start(title: &str) -> Self {
        tell(&["start", title]);
        Self { percent: None }
    }

    /// How far it is, `done` of `total`: told once per percent, not once per read. True once the
    /// user cancelled it in the island, which offers that only while it knows how far it is.
    pub fn progress(&mut self, done: u64, total: u64) -> bool {
        let percent = (done.min(total) * 100 / total.max(1)) as u8;
        if self.percent == Some(percent) {
            return false;
        }
        self.percent = Some(percent);
        tell(&["progress", &(f64::from(percent) / 100.0).to_string()]) == "true"
    }
}

impl Drop for Activity {
    fn drop(&mut self) {
        tell(&["finish"]);
    }
}
