use super::{FINGERS, FingerprintAction, Result, enroll_event, fingerprints};
use fuze::{i18n::tr, tr as trf};
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command as Process, Stdio};

pub(super) fn run(action: FingerprintAction, me: &str) -> Result {
    let known = |finger: &str| -> Result {
        if FINGERS.contains(&finger) {
            Ok(())
        } else {
            Err(trf!("'{finger}' is not a finger fprintd knows", finger).into())
        }
    };
    match action {
        FingerprintAction::List => {
            // No fprintd at all reads as no reader.
            let listing = crate::output("fprintd-list", &[me]).unwrap_or_default();
            let (reader, fingers) = fingerprints(&listing);
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({ "reader": reader, "fingers": fingers }))?
            );
        }
        FingerprintAction::Enroll { finger } => {
            known(&finger)?;
            let mut child = Process::new("fprintd-enroll")
                .args(["-f", &finger])
                .stdout(Stdio::piped())
                .spawn()?;
            let lines = BufReader::new(
                child
                    .stdout
                    .take()
                    .ok_or(tr("fprintd-enroll has no stdout"))?,
            );
            let mut stdout = std::io::stdout();
            for line in lines.lines() {
                if let Some(event) = enroll_event(&line?) {
                    writeln!(stdout, "{event}")?;
                    stdout.flush()?;
                }
            }
            if !child.wait()?.success() {
                return Err(tr("the fingerprint was not enrolled").into());
            }
        }
        FingerprintAction::Remove { finger } => {
            known(&finger)?;
            crate::output("fprintd-delete", &[me, "-f", &finger])?;
        }
    }
    Ok(())
}
