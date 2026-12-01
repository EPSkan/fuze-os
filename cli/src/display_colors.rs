//! What a screen shows beyond plain sRGB, read from its EDID, as KWin reads it. Wide colors and HDR
//! are two things. Wide colors widen the gamut and leave the signal as bright as ever: BT.2020 when
//! the screen takes it, the only way to tell it which colors arrive (its EDID may well name sRGB
//! primaries in front of a wider panel), else the primaries it names. HDR changes the signal to PQ
//! and needs both BT.2020 and PQ; the desktop's white is then a calibration, in nits.

use std::fs;

use fuze::tr as trf;
use serde_json::{Map, Value as Json, json};

const EXTENSION_SIZE: usize = 128;
const CTA_TAG: u8 = 0x02;
const EXTENDED_BLOCK: u8 = 7;
const COLORIMETRY: u8 = 5;
const BT2020_RGB: u8 = 1 << 7;
const HDR_STATIC_METADATA: u8 = 6;
const PQ_TRANSFER: u8 = 1 << 2;
const SRGB_AREA: f64 = 0.1121;
/// sRGB panels read a few percent off in their EDID; Display P3 is 1.36 times sRGB.
const WIDE_FROM: f64 = 1.15;
/// KWin's start for the desktop's white: what the screen holds across the whole frame, within
/// these bounds, and its peak when the EDID gives none. A lower white greys the desktop.
const WHITE_RANGE: (u32, u32) = (200, 500);
const PEAK_UNKNOWN: u32 = 800;
const WHITE_LOWEST: u32 = 100;

/// The data of a CTA extended block.
fn extended(edid: &[u8], wanted: u8) -> Option<&[u8]> {
    edid.as_chunks::<EXTENSION_SIZE>()
        .0
        .iter()
        .skip(1)
        .filter(|block| block[0] == CTA_TAG)
        .find_map(|block| {
            let end = usize::from(block[2]).min(EXTENSION_SIZE);
            let mut at = 4;
            while at < end {
                let (tag, size) = (block[at] >> 5, usize::from(block[at] & 0x1f));
                let data = block.get(at + 1..=at + size).unwrap_or_default();
                if tag == EXTENDED_BLOCK && data.first() == Some(&wanted) {
                    return Some(&data[1..]);
                }
                at += size + 1;
            }
            None
        })
}

fn takes_bt2020(edid: &[u8]) -> bool {
    extended(edid, COLORIMETRY)
        .is_some_and(|data| data.first().is_some_and(|flags| flags & BT2020_RGB != 0))
}

/// The area of the triangle of the red, green and blue primaries, in CIE xy.
fn gamut_area(edid: &[u8]) -> f64 {
    let Some(colors) = edid.get(25..33) else {
        return 0.0;
    };
    let low = |byte: usize, shift: u8| u16::from(colors[byte] >> shift & 3);
    let coordinate = |high: usize, byte: usize, shift: u8| {
        f64::from(u16::from(colors[high]) << 2 | low(byte, shift)) / 1024.0
    };
    let (rx, ry) = (coordinate(2, 0, 6), coordinate(3, 0, 4));
    let (gx, gy) = (coordinate(4, 0, 2), coordinate(5, 0, 0));
    let (bx, by) = (coordinate(6, 1, 6), coordinate(7, 1, 4));
    (rx * (gy - by) + gx * (by - ry) + bx * (ry - gy)).abs() / 2.0
}

/// The `cm` that shows this screen's wide colors, `None` when it has none.
pub fn wide(edid: &[u8]) -> Option<&'static str> {
    if takes_bt2020(edid) {
        Some("wide")
    } else if gamut_area(edid) / SRGB_AREA >= WIDE_FROM {
        Some("edid")
    } else {
        None
    }
}

/// CTA-861 luminance code to nits.
fn nits(code: u8) -> u32 {
    (50.0 * 2f64.powf(f64::from(code) / 32.0)).round() as u32
}

/// The white the desktop starts at and the peak it can go to in HDR, `None` without HDR.
pub fn hdr(edid: &[u8]) -> Option<(u32, u32)> {
    let data = extended(edid, HDR_STATIC_METADATA)?;
    if !takes_bt2020(edid) || data.first()? & PQ_TRANSFER == 0 {
        return None;
    }
    let code = |at: usize| data.get(at).copied().filter(|code| *code != 0).map(nits);
    let peak = code(2).unwrap_or(PEAK_UNKNOWN);
    let white = code(3)
        .unwrap_or(WHITE_RANGE.0)
        .clamp(WHITE_RANGE.0, WHITE_RANGE.1);
    Some((white.min(peak), peak))
}

/// What a connector ("DP-2") allows, as the fields `apply` reads.
pub fn describe(monitor: &mut Json) {
    let connector = format!("-{}", monitor["name"].as_str().unwrap_or_default());
    let edid = fs::read_dir("/sys/class/drm").ok().and_then(|entries| {
        entries
            .flatten()
            .find(|entry| entry.file_name().to_string_lossy().ends_with(&connector))
            .and_then(|entry| fs::read(entry.path().join("edid")).ok())
    });
    let edid = edid.unwrap_or_default();
    monitor["wide"] = wide(&edid).into();
    if let Some((white, peak)) = hdr(&edid) {
        monitor["hdr_white"] = white.into();
        monitor["hdr_peak"] = peak.into();
    }
}

/// What may change: `None` leaves the stored value alone.
#[derive(Default)]
pub struct Colors {
    pub wide: Option<bool>,
    pub hdr: Option<bool>,
    pub white: Option<u32>,
}

fn is_hdr(rule: &Map<String, Json>) -> bool {
    rule.get("cm").is_some_and(|cm| cm == "hdr")
}

pub fn apply(
    rule: &mut Map<String, Json>,
    monitor: &Json,
    change: &Colors,
    name: &str,
) -> Result<(), String> {
    match (change.wide, monitor["wide"].as_str()) {
        (Some(true), Some(cm)) => {
            rule.insert("cm".into(), json!(cm));
            rule.remove("white");
        }
        (Some(true), None) => return Err(trf!("{name} shows no wide colors", name)),
        (Some(false), _) if !is_hdr(rule) => {
            rule.remove("cm");
        }
        _ => {}
    }
    let (white, peak) = (monitor["hdr_white"].as_u64(), monitor["hdr_peak"].as_u64());
    match (change.hdr, white) {
        (Some(true), Some(white)) => {
            rule.insert("cm".into(), json!("hdr"));
            rule.entry("white").or_insert(json!(white));
        }
        (Some(true), None) => return Err(trf!("{name} takes no HDR", name)),
        (Some(false), _) if is_hdr(rule) => {
            rule.remove("cm");
            rule.remove("white");
        }
        _ => {}
    }
    if let Some(white) = change.white {
        let peak = peak.unwrap_or(0);
        if !is_hdr(rule) || !(u64::from(WHITE_LOWEST)..=peak).contains(&u64::from(white)) {
            return Err(trf!(
                "the white of {name} goes from {low} to {high} nits, in HDR",
                name = name,
                low = WHITE_LOWEST,
                high = peak
            ));
        }
        rule.insert("white".into(), json!(white));
    }
    Ok(())
}
