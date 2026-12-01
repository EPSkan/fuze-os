//! The Fuze head (a picture, in the mode's color) and the time and date, greeting a new local
//! Ghostty. The picture goes through the Kitty graphics protocol, as Unicode placeholders: the
//! cells hold characters standing for the picture, so sending a picture again under the same id
//! repaints the head already on screen (recolor) without printing anything. Only for a terminal
//! opened here, for show: never over SSH, never in another terminal.

use std::fs::File;
use std::io::{IsTerminal, Read, Write};
use std::process::{Command as Process, Stdio};

use crate::config;

// The picture's id: also the placeholders' 256-color foreground, which is how they name it.
const ID: u32 = 77;
// The F's drawing is 483 wide for 463 high (brand/fuze-head.svg).
const HEAD_WIDTH: u32 = 483;
const HEAD_HEIGHT: u32 = 463;
// A JetBrains Mono cell is about 2.3 times taller than wide, should the terminal not say.
const CELL_RATIO: u32 = 230;
// Kitty's row and column diacritics: the first ones mark the placeholders' rows and columns.
const DIACRITICS: &[char] = &[
    '\u{0305}', '\u{030D}', '\u{030E}', '\u{0310}', '\u{0312}', '\u{033D}', '\u{033E}', '\u{033F}',
    '\u{0346}', '\u{034A}', '\u{034B}', '\u{034C}', '\u{0350}', '\u{0351}', '\u{0352}', '\u{0357}',
    '\u{035B}', '\u{0363}', '\u{0364}', '\u{0365}', '\u{0366}', '\u{0367}', '\u{0368}', '\u{0369}',
    '\u{036A}', '\u{036B}', '\u{036C}', '\u{036D}', '\u{036E}', '\u{036F}', '\u{0483}', '\u{0484}',
    '\u{0485}', '\u{0486}', '\u{0487}', '\u{0592}', '\u{0593}', '\u{0594}', '\u{0595}', '\u{0597}',
    '\u{0598}', '\u{0599}', '\u{059C}', '\u{059D}', '\u{059E}', '\u{059F}', '\u{05A0}', '\u{05A1}',
];
const PLACEHOLDER: char = '\u{10EEEE}';
// The protocol's string terminator.
const ST: &str = "\x1b\\";
// Spaces before the head, and between the head and its text.
const MARGIN: &str = "  ";
const GUTTER: &str = "    ";
const GAP: u32 = GUTTER.len() as u32;

/// Greet a new local Ghostty with the Fuze head and the time and date (terminal.greeting).
/// Fails, printing nothing, where there is nothing to greet.
#[derive(clap::Args)]
pub struct Args {
    /// Repaint the head already shown, after a mode switch.
    #[arg(long)]
    recolor: bool,
}

pub fn run(args: Args) -> std::process::ExitCode {
    greet(args.recolor).map_or(std::process::ExitCode::FAILURE, |()| {
        std::process::ExitCode::SUCCESS
    })
}

fn greet(recolor: bool) -> Option<()> {
    let local = std::env::var("TERM_PROGRAM").is_ok_and(|program| program == "ghostty")
        && std::env::var_os("SSH_CONNECTION").is_none()
        && std::env::var_os("SSH_TTY").is_none();
    if !local || !std::io::stdout().is_terminal() {
        return None;
    }
    let store = config::Store::from_env();
    let setting = |key| store.get(key).ok();
    if setting("terminal.greeting")? != true {
        return None;
    }
    let mode = setting("appearance.mode");
    let mode = mode
        .as_ref()
        .and_then(|mode| mode.as_str())
        .unwrap_or("dark");
    let picture =
        std::fs::read(fuze::i18n::share_path().join(format!("terminal/logo-{mode}.png"))).ok()?;
    let rows = setting("theme.terminal.logo_rows")?.as_u64()? as u32;

    let mut tty = File::options()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .ok()?;
    let columns = columns(rows, cell_ratio(&mut tty).unwrap_or(CELL_RATIO));
    let size = stty(&["size"])?;
    let (lines, width) = size.trim().split_once(' ')?;
    let (lines, width): (u32, u32) = (lines.parse().ok()?, width.parse().ok()?);

    if recolor {
        return tty
            .write_all(transmit(&picture, columns, rows, ID).as_bytes())
            .ok();
    }
    let cells = placeholders(columns, rows)?;
    // The time as the clock setting says, then the date in the session's language. Terminal
    // styles only (bold, dim), never a color: the text takes the theme's terminal colors.
    let twelve = setting("datetime.clock").is_some_and(|clock| clock == "12h");
    let clock = if twelve { "+%-I:%M %p" } else { "+%H:%M" };
    let (time, day) = (date(clock)?, date("+%A %-d %B")?);
    // A line wider than the window wraps, and a wrapped row of the picture breaks it: the head
    // and its text show only where they fit whole, the head alone where only it does.
    let text = time.chars().count().max(day.chars().count()) as u32;
    let fit = |wide: u32| fits(width, lines, columns + GAP + wide.max(text), rows);
    let panel = if fit(0) {
        let mut panel = vec![
            format!("\x1b[1m{time}\x1b[0m"),
            format!("\x1b[2m{day}\x1b[0m"),
        ];
        // Then one of Fuze's video titles, under a blank line, where it fits too.
        let video = video().map(|title| format!("« {title} »"));
        if let Some(title) = video.filter(|title| fit(title.chars().count() as u32)) {
            panel.push(String::new());
            panel.push(format!("\x1b[3m{title}\x1b[0m"));
        }
        panel
    } else if fits(width, lines, columns, rows) {
        Vec::new()
    } else {
        return None;
    };
    let first = (rows as usize).saturating_sub(panel.len()) / 2;

    let mut out = transmit(&picture, columns, rows, ID);
    out.push('\n');
    for (row, line) in cells.lines().enumerate() {
        let text = row.checked_sub(first).and_then(|index| panel.get(index));
        let text = text.map_or(String::new(), |text| format!("{GUTTER}{text}"));
        out += &format!("{MARGIN}\x1b[38;5;{ID}m{line}\x1b[39m{text}\n");
    }
    out.push('\n');
    tty.write_all(out.as_bytes()).ok()
}

/// One of Fuze's video titles (terminal/videos.toml), a different one at each terminal.
fn video() -> Option<String> {
    let file =
        std::fs::read_to_string(fuze::i18n::share_path().join("terminal/videos.toml")).ok()?;
    let file: toml_edit::DocumentMut = file.parse().ok()?;
    let titles = file.get("titles")?.as_array()?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    titles
        .get(now.subsec_nanos() as usize % titles.len().max(1))?
        .as_str()
        .map(str::to_owned)
}

/// Whether `columns` by `rows` cells fit the window, with the margin before them and a line to
/// spare under them.
fn fits(width: u32, lines: u32, columns: u32, rows: u32) -> bool {
    MARGIN.len() as u32 + columns < width && rows + 2 < lines
}

/// Columns that keep the head's proportions, for cells `ratio` hundredths taller than wide.
fn columns(rows: u32, ratio: u32) -> u32 {
    (rows * ratio * HEAD_WIDTH / HEAD_HEIGHT + 50) / 100
}

// The terminal reports its cell size in pixels (CSI 16 t): "ESC [ 6 ; height ; width t".
fn cell_ratio(tty: &mut File) -> Option<u32> {
    let saved = stty(&["-g"])?;
    // No echo, and a read that gives up after 0.3 s.
    stty(&["-echo", "-icanon", "min", "0", "time", "3"])?;
    let mut reply = Vec::new();
    let asked = tty.write_all(b"\x1b[16t").is_ok();
    let mut byte = [0];
    while asked && reply.last() != Some(&b't') && tty.read(&mut byte).is_ok_and(|read| read == 1) {
        reply.push(byte[0]);
    }
    stty(&[saved.trim()]);
    parse_cell_ratio(&String::from_utf8_lossy(&reply))
}

fn parse_cell_ratio(reply: &str) -> Option<u32> {
    let mut fields = reply.strip_suffix('t')?.split(';').skip(1);
    let height: u32 = fields.next()?.parse().ok()?;
    let width: u32 = fields.next()?.parse().ok()?;
    (width > 0).then(|| height * 100 / width)
}

fn stty(args: &[&str]) -> Option<String> {
    let output = Process::new("stty")
        .args(args)
        .stdin(File::open("/dev/tty").ok()?)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn date(format: &str) -> Option<String> {
    let output = Process::new("date").arg(format).output().ok()?;
    Some(
        String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned(),
    )
}

/// The picture under ID, in chunks of 4096 characters, then its placement over the placeholders.
pub(crate) fn transmit(picture: &[u8], columns: u32, rows: u32, id: u32) -> String {
    let data = base64(picture);
    let mut out = format!("\x1b_Ga=d,d=I,i={id},q=2{ST}");
    let chunks: Vec<&[u8]> = data.as_bytes().chunks(4096).collect();
    for (index, chunk) in chunks.iter().enumerate() {
        let more = u8::from(index + 1 < chunks.len());
        let chunk = std::str::from_utf8(chunk).expect("base64 is ASCII");
        if index == 0 {
            out += &format!("\x1b_Ga=t,f=100,i={id},q=2,m={more};{chunk}{ST}");
        } else {
            out += &format!("\x1b_Gm={more};{chunk}{ST}");
        }
    }
    out + &format!("\x1b_Ga=p,U=1,i={id},c={columns},r={rows},q=2{ST}")
}

pub(crate) fn placeholders(columns: u32, rows: u32) -> Option<String> {
    if rows as usize > DIACRITICS.len() || columns as usize > DIACRITICS.len() {
        return None;
    }
    Some(
        DIACRITICS[..rows as usize]
            .iter()
            .map(|row| {
                DIACRITICS[..columns as usize]
                    .iter()
                    .flat_map(|column| [PLACEHOLDER, *row, *column])
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let word = group.iter().enumerate().fold(0u32, |word, (index, byte)| {
            word | u32::from(*byte) << (16 - 8 * index)
        });
        for index in 0..4 {
            out.push(if index <= group.len() {
                ALPHABET[(word >> (18 - 6 * index) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_address_each_image_cell_and_reject_out_of_range_dimensions() {
        assert_eq!(
            placeholders(2, 2).unwrap(),
            "\u{10EEEE}\u{0305}\u{0305}\u{10EEEE}\u{0305}\u{030D}\n\u{10EEEE}\u{030D}\u{0305}\u{10EEEE}\u{030D}\u{030D}"
        );
        assert!(placeholders(100, 2).is_none());
        assert!(placeholders(2, 100).is_none());
    }

    #[test]
    fn base64_pads_like_the_standard() {
        let cases = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
        ];
        for (text, encoded) in cases {
            assert_eq!(base64(text.as_bytes()), encoded);
        }
    }

    #[test]
    fn the_head_and_its_text_show_only_where_they_fit_whole() {
        assert!(fits(80, 24, 10 + GAP + 21, 6));
        assert!(!fits(30, 24, 10 + GAP + 21, 6));
        assert!(fits(30, 24, 10, 6));
        assert!(!fits(12, 24, 10, 6));
        assert!(!fits(80, 8, 10, 6));
    }

    #[test]
    fn the_head_keeps_its_proportions_in_the_cells() {
        assert_eq!(parse_cell_ratio("\x1b[6;23;10t"), Some(230));
        assert_eq!(parse_cell_ratio("\x1b[6;23;0t"), None);
        assert_eq!(parse_cell_ratio(""), None);
        assert_eq!(columns(12, 230), 29);
    }

    #[test]
    fn a_picture_past_one_chunk_continues_in_the_next() {
        let out = transmit(&[0; 4000], 4, 2, ID);
        assert!(out.contains("m=1;") && out.contains("\x1b_Gm=0;"));
        assert!(out.ends_with(&format!("c=4,r=2,q=2{ST}")));
    }
}
