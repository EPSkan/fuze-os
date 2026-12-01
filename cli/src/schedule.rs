//! Light and dark modes on their own, as macOS and Windows switch them: at sunrise and sunset
//! where the computer is (its time zone's coordinates), or at set times. A timer runs
//! `fuze appearance schedule` every minute; it changes `appearance.mode` only when the period
//! changes, so a mode picked by hand holds until the next sunrise or sunset.

use chrono::{Datelike, Timelike};
use fuze::i18n::tr;
use std::path::PathBuf;

use crate::config;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// "HH:MM" -> minutes after midnight.
pub fn minutes(clock: &str) -> Option<u32> {
    let (hours, minutes) = clock.trim().split_once(':')?;
    let (hours, minutes): (u32, u32) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

/// The mode for a moment of the day, light between `light_from` and `dark_from` (minutes).
pub fn mode_at(now: u32, light_from: u32, dark_from: u32) -> &'static str {
    let light = if light_from <= dark_from {
        now >= light_from && now < dark_from
    } else {
        now >= light_from || now < dark_from
    };
    if light { "light" } else { "dark" }
}

/// A time zone's coordinates from tzdata's zone1970.tab (`+5050+00420`, ISO 6709), in degrees.
pub fn coordinates(table: &str, zone: &str) -> Option<(f64, f64)> {
    let line = table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .find(|line| line.split('\t').nth(2) == Some(zone))?;
    let iso = line.split('\t').nth(1)?;
    // The longitude starts at the second sign.
    let split = iso[1..].find(['+', '-'])? + 1;
    let degrees = |part: &str, whole: usize| -> Option<f64> {
        let sign = if part.starts_with('-') { -1.0 } else { 1.0 };
        let digits = &part[1..];
        let d: f64 = digits.get(..whole)?.parse().ok()?;
        let m: f64 = digits.get(whole..whole + 2)?.parse().ok()?;
        let s: f64 = digits
            .get(whole + 2..whole + 4)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);
        Some(sign * (d + m / 60.0 + s / 3600.0))
    };
    Some((degrees(&iso[..split], 2)?, degrees(&iso[split..], 3)?))
}

/// Sunrise and sunset, in minutes after local midnight (NOAA's simplified equations, within a
/// few minutes): `day` of the year, `offset` of local time from UTC in minutes. None when the
/// sun does not rise or does not set that day.
pub fn sun(latitude: f64, longitude: f64, day: u32, offset: i32) -> Option<(u32, u32)> {
    let gamma = 2.0 * std::f64::consts::PI / 365.0 * (f64::from(day) - 1.0);
    let equation = 229.18
        * (0.000075 + 0.001868 * gamma.cos()
            - 0.032077 * gamma.sin()
            - 0.014615 * (2.0 * gamma).cos()
            - 0.040849 * (2.0 * gamma).sin());
    let declination = 0.006918 - 0.399912 * gamma.cos() + 0.070257 * gamma.sin()
        - 0.006758 * (2.0 * gamma).cos()
        + 0.000907 * (2.0 * gamma).sin()
        - 0.002697 * (3.0 * gamma).cos()
        + 0.00148 * (3.0 * gamma).sin();
    let latitude = latitude.to_radians();
    let cos_angle = 90.833_f64.to_radians().cos() / (latitude.cos() * declination.cos())
        - latitude.tan() * declination.tan();
    if !(-1.0..=1.0).contains(&cos_angle) {
        return None;
    }
    let angle = cos_angle.acos().to_degrees();
    let local = |hour_angle: f64| {
        let utc = 720.0 - 4.0 * (longitude + hour_angle) - equation;
        ((utc + f64::from(offset)).rem_euclid(1440.0)) as u32
    };
    Some((local(angle), local(-angle)))
}

fn state_file() -> PathBuf {
    fuze::xdg_dir("XDG_STATE_HOME", ".local/state").join("fuze/mode-auto")
}

/// The current time zone, from /etc/localtime's link (`…/zoneinfo/Europe/Brussels`).
fn zone() -> Option<String> {
    let target = std::fs::read_link("/etc/localtime").ok()?;
    let text = target.to_string_lossy();
    Some(text.split("zoneinfo/").nth(1)?.to_owned())
}

pub fn run() -> Result {
    let store = config::Store::from_env();
    let text = |key: &str| -> Result<String> {
        Ok(store.get(key)?.as_str().unwrap_or_default().to_owned())
    };
    let auto = text("appearance.mode_auto")?;
    if auto == "off" || auto.is_empty() {
        let _ = std::fs::remove_file(state_file());
        return Ok(());
    }
    let clock = chrono::Local::now();
    let now = clock.hour() * 60 + clock.minute();
    let (light_from, dark_from) = if auto == "sun" {
        let day = clock.ordinal();
        let offset = clock.offset().local_minus_utc() / 60;
        let table = std::fs::read_to_string("/usr/share/zoneinfo/zone1970.tab")?;
        let (latitude, longitude) = zone()
            .and_then(|zone| coordinates(&table, &zone))
            .ok_or(tr("no coordinates for this time zone"))?;
        sun(latitude, longitude, day, offset).ok_or(tr("no sunrise or sunset today"))?
    } else {
        (
            minutes(&text("appearance.light_from")?)
                .ok_or(tr("appearance.light_from is not HH:MM"))?,
            minutes(&text("appearance.dark_from")?)
                .ok_or(tr("appearance.dark_from is not HH:MM"))?,
        )
    };
    let wanted = mode_at(now, light_from, dark_from);
    // Only when the period changes: a mode picked by hand holds until the next switch.
    let file = state_file();
    if std::fs::read_to_string(&file).ok().as_deref() == Some(wanted) {
        return Ok(());
    }
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&file, wanted)?;
    if text("appearance.mode")? != wanted {
        crate::notify(&[store.set("appearance.mode", wanted)?]);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_times_split_the_day() {
        let (light, dark) = (minutes("07:00").unwrap(), minutes("19:30").unwrap());
        assert_eq!(mode_at(minutes("12:00").unwrap(), light, dark), "light");
        assert_eq!(mode_at(minutes("06:59").unwrap(), light, dark), "dark");
        assert_eq!(mode_at(minutes("19:30").unwrap(), light, dark), "dark");
        // Light across midnight, for night shifts.
        assert_eq!(mode_at(minutes("01:00").unwrap(), dark, light), "light");
        assert_eq!(minutes("24:00"), None);
    }

    #[test]
    fn brussels_sees_the_sun_at_the_right_hours() {
        let table = "#comment\nBE\t+5050+00420\tEurope/Brussels\n";
        let (latitude, longitude) = coordinates(table, "Europe/Brussels").unwrap();
        assert!((latitude - 50.833).abs() < 0.01 && (longitude - 4.333).abs() < 0.01);
        // 21 June, CEST (+120): sunrise about 05:30, sunset about 22:00.
        let (rise, set) = sun(latitude, longitude, 172, 120).unwrap();
        assert!((320..340).contains(&rise), "sunrise at {rise}");
        assert!((1310..1330).contains(&set), "sunset at {set}");
        // Svalbard in June: the sun never sets.
        assert_eq!(sun(78.0, 15.0, 172, 120), None);
    }
}
