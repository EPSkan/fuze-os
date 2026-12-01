//! A virtual input device for guest-only acceptance tests, controlled one event per stdin line.
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, Write};
use std::os::fd::AsRawFd;
use std::thread;
use std::time::Duration;

const UI_SET_EVBIT: u64 = 0x40045564;
const UI_SET_KEYBIT: u64 = 0x40045565;
const UI_SET_RELBIT: u64 = 0x40045566;
const UI_SET_SWBIT: u64 = 0x4004556d;
const UI_DEV_SETUP: u64 = 0x405c5503;
const UI_DEV_CREATE: u64 = 0x5501;
const UI_DEV_DESTROY: u64 = 0x5502;
const EV_KEY: u16 = 1;
const EV_REL: u16 = 2;
const EV_SW: u16 = 5;
const BTN_LEFT: u16 = 0x110;
const DEVICE_READY_MS: u64 = 2000;

unsafe extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
}

fn configure(file: &File, request: u64, value: i32) -> io::Result<()> {
    if unsafe { ioctl(file.as_raw_fd(), request, value) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn event(file: &mut File, kind: u16, code: u16, value: i32) -> io::Result<()> {
    let mut bytes = [0; 24];
    bytes[16..18].copy_from_slice(&kind.to_ne_bytes());
    bytes[18..20].copy_from_slice(&code.to_ne_bytes());
    bytes[20..24].copy_from_slice(&value.to_ne_bytes());
    file.write_all(&bytes)
}

fn main() -> io::Result<()> {
    let kind = std::env::args().nth(1).expect("pointer or lid");
    let mut file = OpenOptions::new().write(true).open("/dev/uinput")?;
    let name = match kind.as_str() {
        "pointer" => {
            configure(&file, UI_SET_EVBIT, EV_REL.into())?;
            configure(&file, UI_SET_RELBIT, 0)?;
            configure(&file, UI_SET_RELBIT, 1)?;
            configure(&file, UI_SET_EVBIT, EV_KEY.into())?;
            configure(&file, UI_SET_KEYBIT, BTN_LEFT.into())?;
            "Fuze test pointer"
        }
        "lid" => {
            configure(&file, UI_SET_EVBIT, EV_SW.into())?;
            configure(&file, UI_SET_SWBIT, 0)?;
            "Lid Switch"
        }
        _ => panic!("pointer or lid"),
    };
    let mut setup = [0u8; 92];
    setup[..2].copy_from_slice(&6u16.to_ne_bytes());
    setup[8..8 + name.len()].copy_from_slice(name.as_bytes());
    if unsafe { ioctl(file.as_raw_fd(), UI_DEV_SETUP, setup.as_ptr()) } < 0 {
        return Err(io::Error::last_os_error());
    }
    configure(&file, UI_DEV_CREATE, 0)?;
    thread::sleep(Duration::from_millis(DEVICE_READY_MS));
    println!("ready");
    io::stdout().flush()?;
    for line in io::stdin().lock().lines() {
        let line = line?;
        match line.as_str() {
            "quit" => break,
            "click" => {
                event(&mut file, EV_KEY, BTN_LEFT, 1)?;
                event(&mut file, 0, 0, 0)?;
                event(&mut file, EV_KEY, BTN_LEFT, 0)?;
            }
            _ if kind == "lid" => event(&mut file, EV_SW, 0, line.parse().expect("0 or 1"))?,
            _ => {
                let (x, y) = line.split_once(' ').expect("relative x y");
                event(&mut file, EV_REL, 0, x.parse().expect("x"))?;
                event(&mut file, EV_REL, 1, y.parse().expect("y"))?;
            }
        }
        event(&mut file, 0, 0, 0)?;
    }
    configure(&file, UI_DEV_DESTROY, 0)
}
