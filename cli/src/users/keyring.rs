//! The login keyring follows the password: gnome-keyring's control socket, the one
//! pam_gnome_keyring uses, re-encrypts it from the old password to the new one.

use fuze::{i18n::tr, tr as trf};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const OP_CHANGE: u32 = 2;
const RESULT_OK: u32 = 0;
const RESULT_DENIED: u32 = 1;

/// A request as the daemon reads it: its length, the operation, then each argument with its length,
/// all big-endian, after a zero byte that carries the caller's credentials.
fn request(op: u32, args: &[&str]) -> Vec<u8> {
    let length = 8 + args.iter().map(|arg| 4 + arg.len()).sum::<usize>();
    let mut packet = vec![0];
    packet.extend((length as u32).to_be_bytes());
    packet.extend(op.to_be_bytes());
    for arg in args {
        packet.extend((arg.len() as u32).to_be_bytes());
        packet.extend(arg.as_bytes());
    }
    packet
}

fn control() -> PathBuf {
    std::env::var_os("GNOME_KEYRING_CONTROL")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_default()).join("keyring")
        })
        .join("control")
}

/// Change the keyring's password, then the account's with `set`; the keyring goes back to the old
/// password if `set` fails. Without a running daemon there is no keyring to keep in step.
pub fn change(old: &str, new: &str, set: impl FnOnce() -> Result) -> Result {
    let Ok(mut socket) = UnixStream::connect(control()) else {
        return set();
    };
    let run = |socket: &mut UnixStream, from: &str, to: &str| -> Result<u32> {
        socket.write_all(&request(OP_CHANGE, &[from, to]))?;
        let mut reply = [0; 8];
        socket.read_exact(&mut reply)?;
        Ok(u32::from_be_bytes([reply[4], reply[5], reply[6], reply[7]]))
    };
    match run(&mut socket, old, new)? {
        RESULT_OK => {}
        RESULT_DENIED => return Err(tr("the current password is not right").into()),
        code => {
            return Err(trf!("the keyring could not change its password ({code})", code).into());
        }
    }
    set().inspect_err(|_| {
        if let Ok(mut socket) = UnixStream::connect(control()) {
            let _ = run(&mut socket, new, old);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_carries_its_length_and_each_argument() {
        assert_eq!(
            request(OP_CHANGE, &["ab", "c"]),
            [
                vec![0, 0, 0, 0, 19, 0, 0, 0, 2, 0, 0, 0, 2],
                b"ab".to_vec(),
                vec![0, 0, 0, 1],
                b"c".to_vec()
            ]
            .concat()
        );
    }
}
