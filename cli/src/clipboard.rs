use fuze::{i18n::tr, tr as trf};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

use clap::Subcommand;
use serde_json::{Value, json};

#[derive(Subcommand)]
pub enum ClipboardAction {
    List,
    Store,
    Use { id: u64 },
    Delete { id: u64 },
    Clear,
}

const MAX_BYTES: u64 = 5_000_000;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn pipe(program: &str, args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    // wl-copy keeps a background owner alive after restoring the selection.
    if program == "wl-copy" {
        command.stderr(Stdio::null());
    }
    let mut child = command.spawn()?;
    child
        .stdin
        .take()
        .ok_or(tr("clipboard input unavailable"))?
        .write_all(input)?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(trf!(
            "{program} failed: {status}",
            program = program,
            status = output.status
        )
        .into());
    }
    Ok(output.stdout)
}

pub fn entries(text: &str) -> Vec<Value> {
    text.lines()
        .filter_map(|line| {
            let (id, preview) = line.split_once('\t')?;
            Some(json!({ "id": id.parse::<u64>().ok()?, "preview": preview }))
        })
        .collect()
}

pub fn run(action: ClipboardAction) -> Result {
    match action {
        ClipboardAction::List => {
            let output = pipe("cliphist", &["list"], &[])?;
            println!(
                "{}",
                serde_json::to_string(&entries(&String::from_utf8(output)?))?
            );
        }
        ClipboardAction::Store => {
            if matches!(
                std::env::var("CLIPBOARD_STATE").as_deref(),
                Ok("sensitive" | "nil" | "clear")
            ) {
                return Ok(());
            }
            let mut data = Vec::new();
            std::io::stdin()
                .take(MAX_BYTES + 1)
                .read_to_end(&mut data)?;
            if data.len() as u64 > MAX_BYTES {
                return Err(tr("clipboard entry exceeds cliphist’s 5 MB limit").into());
            }
            pipe("cliphist", &["store"], &data)?;
        }
        ClipboardAction::Use { id } => {
            let data = pipe("cliphist", &["decode"], format!("{id}\t").as_bytes())?;
            pipe("wl-copy", &[], &data)?;
        }
        ClipboardAction::Delete { id } => {
            pipe("cliphist", &["delete"], format!("{id}\t").as_bytes())?;
        }
        ClipboardAction::Clear => {
            pipe("cliphist", &["wipe"], &[])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previews_keep_tabs_and_ids_are_numeric() {
        assert_eq!(
            entries("12\tfirst\tsecond\ninvalid\tentry\n"),
            vec![json!({"id":12,"preview":"first\tsecond"})]
        );
    }
}
