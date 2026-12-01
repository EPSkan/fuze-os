//! What a setting accepts beyond its type: `fuze config set` refuses anything else, so neither a
//! script nor an AI can store a value the desktop does not know. The Settings app builds its rows
//! from the same rules.

use crate::{i18n::tr, tr as trf};

pub enum Rule {
    /// One of the active theme's `[accents]`.
    Accent,
    Language,
    /// One of these values, as text: Hyprland's numbered options too ("0", "1", "2").
    OneOf(&'static [&'static str]),
    Range {
        min: f64,
        max: f64,
    },
    /// A time of day, "HH:MM" on a 24-hour clock.
    Time,
}

const fn range(min: f64, max: f64) -> Rule {
    Rule::Range { min, max }
}

const RULES: &[(&str, Rule)] = &[
    ("appearance.dark_from", Rule::Time),
    ("appearance.light_from", Rule::Time),
    ("appearance.accent", Rule::Accent),
    (
        "appearance.app_icons",
        Rule::OneOf(&["color", "mono", "fuze"]),
    ),
    ("appearance.mode", Rule::OneOf(&["dark", "light"])),
    (
        "appearance.mode_auto",
        Rule::OneOf(&["off", "sun", "times"]),
    ),
    (
        "appearance.wallpaper_fit",
        Rule::OneOf(&["fill", "fit", "center"]),
    ),
    ("bindings.modifier", Rule::OneOf(&["SUPER", "ALT", "CTRL"])),
    ("bindings.resize_step", range(10.0, 200.0)),
    ("datetime.clock", Rule::OneOf(&["24h", "12h"])),
    ("datetime.language", Rule::Language),
    ("dock.icon_size", range(32.0, 96.0)),
    ("dock.magnification", range(1.0, 2.5)),
    ("dock.position", Rule::OneOf(&["bottom", "left", "right"])),
    (
        "dock.minimize_effect",
        Rule::OneOf(&["genie", "scale", "none"]),
    ),
    (
        "dock.screens",
        Rule::OneOf(&["all", "focused", "main", "chosen"]),
    ),
    ("hyprland.cursor.inactive_timeout", range(0.0, 30.0)),
    (
        "hyprland.cursor.warp_on_change_workspace",
        Rule::OneOf(&["0", "1"]),
    ),
    ("hyprland.cursor.zoom_factor", range(1.0, 4.0)),
    ("hyprland.decoration.active_opacity", range(0.3, 1.0)),
    ("hyprland.decoration.blur.brightness", range(0.0, 2.0)),
    ("hyprland.decoration.blur.contrast", range(0.0, 2.0)),
    ("hyprland.decoration.blur.noise", range(0.0, 0.2)),
    ("hyprland.decoration.blur.vibrancy", range(0.0, 1.0)),
    (
        "hyprland.decoration.blur.vibrancy_darkness",
        range(0.0, 1.0),
    ),
    ("hyprland.decoration.dim_around", range(0.0, 0.8)),
    ("hyprland.decoration.dim_special", range(0.0, 0.8)),
    ("hyprland.decoration.dim_strength", range(0.05, 0.6)),
    ("hyprland.decoration.fullscreen_opacity", range(0.3, 1.0)),
    ("hyprland.decoration.inactive_opacity", range(0.3, 1.0)),
    ("hyprland.decoration.rounding_power", range(2.0, 5.0)),
    ("hyprland.decoration.shadow.scale", range(0.0, 1.0)),
    ("hyprland.dwindle.default_split_ratio", range(0.2, 1.8)),
    (
        "hyprland.dwindle.force_split",
        Rule::OneOf(&["0", "1", "2"]),
    ),
    ("hyprland.general.extend_border_grab_area", range(0.0, 40.0)),
    ("hyprland.general.gaps_workspaces", range(0.0, 200.0)),
    (
        "hyprland.general.layout",
        Rule::OneOf(&["dwindle", "master", "scrolling"]),
    ),
    ("hyprland.general.snap.monitor_gap", range(0.0, 50.0)),
    ("hyprland.general.snap.window_gap", range(0.0, 50.0)),
    (
        "hyprland.gestures.workspace_swipe_distance",
        range(100.0, 800.0),
    ),
    (
        "hyprland.group.drag_into_group",
        Rule::OneOf(&["0", "1", "2"]),
    ),
    ("hyprland.group.groupbar.height", range(8.0, 40.0)),
    ("hyprland.group.groupbar.rounding", range(0.0, 12.0)),
    ("hyprland.input.follow_mouse", Rule::OneOf(&["0", "1", "2"])),
    (
        "hyprland.input.touchpad.drag_3fg",
        Rule::OneOf(&["0", "1", "2"]),
    ),
    (
        "hyprland.input.touchpad.drag_lock",
        Rule::OneOf(&["0", "1", "2"]),
    ),
    ("hyprland.master.mfact", range(0.2, 0.8)),
    (
        "hyprland.master.orientation",
        Rule::OneOf(&["left", "right", "top", "bottom", "center"]),
    ),
    (
        "hyprland.master.new_status",
        Rule::OneOf(&["slave", "master"]),
    ),
    ("hyprland.misc.vrr", Rule::OneOf(&["0", "1", "2"])),
    (
        "hyprland.render.direct_scanout",
        Rule::OneOf(&["0", "1", "2"]),
    ),
    ("hyprland.scrolling.column_width", range(0.2, 1.0)),
    ("idle.battery.lock_after", range(0.0, 120.0)),
    ("idle.battery.screen_off_after", range(0.0, 240.0)),
    ("idle.battery.sleep_after", range(0.0, 240.0)),
    ("idle.plugged.lock_after", range(0.0, 120.0)),
    ("idle.plugged.screen_off_after", range(0.0, 240.0)),
    ("idle.plugged.sleep_after", range(0.0, 240.0)),
    ("input.keyboard.repeat_delay", range(150.0, 1000.0)),
    ("input.keyboard.repeat_rate", range(10.0, 80.0)),
    (
        "input.pointer.acceleration",
        Rule::OneOf(&["flat", "adaptive"]),
    ),
    ("input.pointer.scroll_speed", range(0.2, 3.0)),
    ("input.pointer.speed", range(-1.0, 1.0)),
    (
        "input.touchpad.right_click",
        Rule::OneOf(&["fingers", "areas"]),
    ),
    ("input.touchpad.scroll_speed", range(0.2, 3.0)),
    (
        "input.touchpad.workspace_swipe",
        Rule::OneOf(&["0", "3", "4"]),
    ),
    ("notifications.timeout", range(1.0, 60.0)),
    ("power.key", Rule::OneOf(&["suspend", "nothing"])),
    ("theme.animation.pace", range(0.5, 10.0)),
    (
        "theme.animation.workspace",
        Rule::OneOf(&["slide", "slidevert", "slidefade", "fade"]),
    ),
    (
        "theme.animation.workspace_bounce",
        Rule::OneOf(&["none", "slight", "strong"]),
    ),
    ("theme.blur.passes", range(1.0, 4.0)),
    ("theme.blur.size", range(1.0, 20.0)),
    ("theme.cursor.size", range(16.0, 64.0)),
    ("theme.font.size", range(10.0, 20.0)),
    ("theme.scratchpad.size", range(0.4, 0.95)),
    ("theme.shadow.power", range(1.0, 4.0)),
    ("theme.shadow.range", range(0.0, 50.0)),
    ("theme.translucency.apps", range(0.3, 1.0)),
    (
        "theme.window.decoration",
        Rule::OneOf(&["hyprland", "macos", "windows11"]),
    ),
    (
        "theme.window.control_style",
        Rule::OneOf(&["monochrome", "colored"]),
    ),
    ("theme.window.border", range(0.0, 6.0)),
    ("theme.window.gap_inner", range(0.0, 30.0)),
    ("theme.window.gap_outer", range(0.0, 60.0)),
    ("theme.window.radius", range(0.0, 30.0)),
];

pub fn rule(key: &str) -> Option<&'static Rule> {
    RULES
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, rule)| rule)
}

/// Every key that has a rule, for tests that hold the Settings app to them.
pub fn keys() -> impl Iterator<Item = &'static str> {
    RULES.iter().map(|(key, _)| *key)
}

/// `raw` is the text being stored, already known to have the setting's type. The error says what
/// the setting accepts.
pub fn check(key: &str, raw: &str) -> Result<(), String> {
    let Some(rule) = rule(key) else {
        return Ok(());
    };
    match rule {
        Rule::Accent => {
            let accents = crate::config::Store::from_env()
                .get("theme.accents")
                .map_err(|error| error.to_string())?;
            let names: Vec<&str> = accents
                .as_object()
                .into_iter()
                .flatten()
                .map(|(name, _)| name.as_str())
                .collect();
            if names.contains(&raw) {
                Ok(())
            } else {
                Err(trf!("one of {values}", values = names.join(", ")))
            }
        }
        Rule::Language if raw == "system" => Ok(()),
        Rule::Language => {
            let available = crate::i18n::languages().map_err(|error| error.to_string())?;
            if available.iter().any(|language| language["code"] == raw) {
                Ok(())
            } else {
                Err(tr("an installed interface language"))
            }
        }
        Rule::OneOf(values) if values.contains(&raw) => Ok(()),
        Rule::OneOf(values) => Err(trf!("one of {values}", values = values.join(", "))),
        Rule::Range { min, max } => match raw.parse::<f64>() {
            Ok(number) if (*min..=*max).contains(&number) => Ok(()),
            _ => Err(trf!("a number from {min} to {max}", min, max)),
        },
        Rule::Time if is_time(raw) => Ok(()),
        Rule::Time => Err(tr("a time of day, HH:MM")),
    }
}

fn is_time(raw: &str) -> bool {
    let Some((hours, minutes)) = raw.split_once(':') else {
        return false;
    };
    let field = |text: &str, below: u8| {
        text.len() == 2 && text.parse::<u8>().is_ok_and(|value| value < below)
    };
    field(hours, 24) && field(minutes, 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_outside_its_choices_is_refused() {
        assert!(check("dock.screens", "chosen").is_ok());
        assert_eq!(
            check("dock.screens", "banana").unwrap_err(),
            "one of all, focused, main, chosen"
        );
    }

    #[test]
    fn a_number_outside_its_range_is_refused() {
        assert!(check("dock.icon_size", "48").is_ok());
        assert!(check("dock.icon_size", "96").is_ok());
        assert!(check("dock.icon_size", "200").is_err());
        assert!(check("input.pointer.speed", "-1").is_ok());
    }

    #[test]
    fn animation_reviews_can_slow_down_five_and_ten_times() {
        for pace in ["0.5", "1", "5", "10"] {
            assert!(check("theme.animation.pace", pace).is_ok(), "{pace}");
        }
        for pace in ["0.4", "10.1"] {
            assert!(check("theme.animation.pace", pace).is_err(), "{pace}");
        }
    }

    #[test]
    fn times_take_two_digits_each() {
        assert!(check("appearance.light_from", "07:00").is_ok());
        assert!(check("appearance.light_from", "23:59").is_ok());
        for wrong in ["7:00", "24:00", "07:60", "0700", "noon"] {
            assert!(check("appearance.light_from", wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_setting_without_a_rule_takes_any_value_of_its_type() {
        assert!(check("dock.pinned", "[\"a\"]").is_ok());
    }

    #[test]
    fn keys_are_listed_once() {
        let mut keys: Vec<_> = keys().collect();
        let count = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count);
    }
}
