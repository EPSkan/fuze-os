//! The only way the app touches settings: the `fuze` command, which parses, validates and
//! tells Hyprland, the shell and GTK about every change.

use ::fuze::tr as trf;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use serde_json::Value as Json;

#[derive(Clone)]
pub struct Fuze {
    program: PathBuf,
}

impl Default for Fuze {
    fn default() -> Self {
        Self::new()
    }
}

impl Fuze {
    pub fn new() -> Self {
        Self::with_program("fuze")
    }

    pub fn with_program(program: impl Into<PathBuf>) -> Self {
        Fuze {
            program: program.into(),
        }
    }

    /// Every domain, merged, as `fuze config export` gives it.
    pub fn load(&self) -> Result<Json, String> {
        let output = self.run(&["config", "export", "--format", "json"])?;
        serde_json::from_str(&output)
            .map_err(|error| trf!("fuze gave unreadable settings: {error}", error))
    }

    /// Store one value. The error is fuze's own message, fit to show the user.
    pub fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.run(&["config", "set", key, value]).map(|_| ())
    }

    /// Any fuze subcommand that prints JSON.
    pub fn json(&self, args: &[&str]) -> Result<Json, String> {
        let output = self.run(args)?;
        serde_json::from_str(&output)
            .map_err(|error| trf!("fuze gave unreadable output: {error}", error))
    }

    /// Any fuze subcommand that prints one line of text (a path).
    pub fn text(&self, args: &[&str]) -> Result<String, String> {
        self.run(args).map(|output| output.trim().to_owned())
    }

    /// Any fuze subcommand that only succeeds or fails.
    pub fn call(&self, args: &[&str]) -> Result<(), String> {
        self.run(args).map(|_| ())
    }

    /// A subcommand that reads a secret (a Wi-Fi password) from stdin, kept off the command line.
    pub fn call_with_input(&self, args: &[&str], input: &str) -> Result<(), String> {
        let mut child = Command::new(&self.program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| {
                trf!(
                    "cannot run {program}: {error}",
                    program = self.program.display(),
                    error = error
                )
            })?;
        if let Some(mut stdin) = child.stdin.take() {
            // A command that does not ask closes its end early: that is not an error.
            let _ = writeln!(stdin, "{input}");
        }
        let output = child.wait_with_output().map_err(|error| {
            trf!(
                "cannot run {program}: {error}",
                program = self.program.display(),
                error = error
            )
        })?;
        result(&output)
    }

    /// A subcommand whose output is read as it comes (a watch, pairing, enrolling a finger).
    pub fn spawn(
        &self,
        args: &[&str],
        flags: gtk::gio::SubprocessFlags,
    ) -> Result<gtk::gio::Subprocess, String> {
        let mut argv = vec![self.program.as_os_str()];
        argv.extend(args.iter().map(std::ffi::OsStr::new));
        gtk::gio::Subprocess::newv(&argv, flags).map_err(|error| error.to_string())
    }

    /// Work that takes seconds (joining a network, copying a video) off the main thread; `then`
    /// gets its result back on it.
    pub fn background(
        &self,
        work: impl FnOnce(&Fuze) -> Result<(), String> + Send + 'static,
        then: impl FnOnce(Result<(), String>) + 'static,
    ) {
        let fuze = self.clone();
        gtk::glib::spawn_future_local(async move {
            let result = gtk::gio::spawn_blocking(move || work(&fuze))
                .await
                .unwrap_or_else(|_| Err(crate::i18n::tr("The command stopped unexpectedly")));
            then(result);
        });
    }

    pub fn version(&self) -> Result<String, String> {
        self.run(&["--version"]).map(|text| text.trim().to_owned())
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        let output = Command::new(&self.program)
            .args(args)
            .output()
            .map_err(|error| {
                trf!(
                    "cannot run {program}: {error}",
                    program = self.program.display(),
                    error = error
                )
            })?;
        result(&output).map(|()| String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

fn result(output: &Output) -> Result<(), String> {
    if output.status.success() {
        Ok(())
    } else {
        Err(message(&String::from_utf8_lossy(&output.stderr)))
    }
}

/// A failed command's stderr, as the user reads it.
pub fn message(stderr: &str) -> String {
    stderr.trim().trim_start_matches("fuze: ").to_owned()
}

/// Where the system's Fuze files are: `$FUZE_PATH`, set for every session.
pub use ::fuze::i18n::share_path;

/// `input.keyboard.layout` -> the value at that path in the exported settings.
pub fn lookup<'a>(all: &'a Json, key: &str) -> Option<&'a Json> {
    all.pointer(&format!("/{}", key.replace('.', "/")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    // Tests run in parallel threads: a stub still open for writing in one thread is inherited by a
    // fork in another, and running it then fails with "Text file busy". Stub tests take turns.
    static STUBS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn stub(script: &str) -> (std::sync::MutexGuard<'static, ()>, tempfile::TempDir, Fuze) {
        let turn = STUBS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fuze");
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        (turn, dir, Fuze::with_program(path))
    }

    #[test]
    fn loads_the_export() {
        let (_turn, _dir, fuze) = stub(r#"echo '{"windows":{"layout":"dwindle"}}'"#);
        let all = fuze.load().unwrap();
        assert_eq!(lookup(&all, "windows.layout").unwrap(), "dwindle");
        assert!(lookup(&all, "windows.nope").is_none());
    }

    #[test]
    fn set_reports_fuze_s_own_message() {
        let (_turn, _dir, fuze) = stub(
            r#"echo "fuze: 'input.keyboard.repeat_rate' expects an integer, got 'x'" >&2; exit 1"#,
        );
        assert_eq!(
            fuze.set("input.keyboard.repeat_rate", "x").unwrap_err(),
            "'input.keyboard.repeat_rate' expects an integer, got 'x'"
        );
    }

    #[test]
    fn secrets_go_through_stdin_not_the_arguments() {
        let (_turn, dir, fuze) = stub(r#"read secret; echo "$*|$secret" > "$(dirname "$0")/seen""#);
        fuze.call_with_input(&["network", "connect", "Home"], "hunter2")
            .unwrap();
        let seen = std::fs::read_to_string(dir.path().join("seen")).unwrap();
        assert_eq!(seen.trim(), "network connect Home|hunter2");
    }

    #[test]
    fn a_missing_program_is_an_error_not_a_panic() {
        // It forks too: take the turn so no stub is open for writing meanwhile.
        let _turn = STUBS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        assert!(Fuze::with_program("/nonexistent/fuze").load().is_err());
    }
}
