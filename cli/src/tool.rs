//! Running the system's own tools.

use fuze::tr as trf;
use std::process::Command as Process;

/// A step the person watches: its output goes to the terminal, as it comes.
pub(crate) fn status(program: &str, args: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    if Process::new(program).args(args).status()?.success() {
        Ok(())
    } else {
        Err(trf!(
            "{program} {command} failed",
            program = program,
            command = args.join(" ")
        )
        .into())
    }
}

/// A tool's standard output; its own message is the error.
pub(crate) fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let result = Process::new(program)
        .args(args)
        .output()
        .map_err(|error| trf!("cannot run {program}: {error}", program, error))?;
    let message = String::from_utf8_lossy(&result.stderr).trim().to_owned();
    if result.status.success() {
        Ok(String::from_utf8_lossy(&result.stdout).into_owned())
    } else if message.is_empty() {
        Err(trf!("{program} failed", program))
    } else {
        Err(message)
    }
}
