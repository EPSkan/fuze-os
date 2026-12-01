//! Screens and the rules stored for them (`displays.monitors`). A rule names a screen by its
//! description ("make model serial"), which survives moving the cable to another port; a screen
//! without one (a virtual screen) goes by its connector name.

use fuze::{i18n::tr, tr as trf};
use std::process::Command as Process;

use clap::Subcommand;
use serde_json::{Map, Value as Json, json};

use crate::modes::{mode_size, valid_scales, without_hz};

#[path = "display_colors.rs"]
mod colors;
#[path = "display_layout.rs"]
mod layout;
#[path = "display_names.rs"]
mod names;
pub use layout::reflow;
use layout::{crowded, separated};

/// Screens as `hyprctl monitors all -j` lists them, made ready to be named. Twin screens (same make,
/// model and serial, as the outputs of a VM) cannot be told apart by description: they lose it and
/// go by connector name. A saved connector rule keeps that identity when its twin is unplugged.
pub fn screens(mut monitors: Vec<Json>, rules: &[Json]) -> Vec<Json> {
    let descriptions: Vec<Json> = monitors
        .iter()
        .map(|monitor| monitor["description"].clone())
        .collect();
    for monitor in &mut monitors {
        let twins = descriptions
            .iter()
            .filter(|description| **description == monitor["description"])
            .count();
        if twins > 1 || rules.iter().any(|rule| rule["name"] == monitor["name"]) {
            monitor["description"] = "".into();
        }
    }
    monitors
}

/// The field and value a rule uses to name this screen.
fn key(monitor: &Json) -> (&'static str, &str) {
    match monitor["description"].as_str() {
        Some(description) if !description.is_empty() => ("description", description),
        _ => ("name", monitor["name"].as_str().unwrap_or_default()),
    }
}

/// How Hyprland names this screen in a monitor rule.
fn output(monitor: &Json) -> String {
    match key(monitor) {
        ("description", description) => format!("desc:{description}"),
        (_, name) => name.to_owned(),
    }
}

fn rule_for<'a>(rules: &'a [Json], monitor: &Json) -> Option<&'a Json> {
    let (field, value) = key(monitor);
    rules.iter().find(|rule| rule[field] == value)
}

fn without_rule(rules: &[Json], monitor: &Json) -> Vec<Json> {
    let (field, value) = key(monitor);
    rules
        .iter()
        .filter(|rule| rule[field] != value)
        .cloned()
        .collect()
}

/// The screen a command names, by description or connector name.
pub fn find<'a>(monitors: &'a [Json], name: &str) -> Result<&'a Json, String> {
    monitors
        .iter()
        .find(|monitor| monitor["description"] == name || monitor["name"] == name)
        .ok_or_else(|| trf!("no connected screen '{screen}'", screen = name))
}

/// "1920x0" -> (1920, 0); positions are in logical pixels and may be negative.
pub fn parse_position(text: &str) -> Option<(i64, i64)> {
    let (x, y) = text.split_once('x')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// What `set` may change on one screen. `None` leaves the stored value alone.
#[derive(Default)]
pub struct Change<'a> {
    pub mode: Option<String>,
    pub scale: Option<f64>,
    pub enabled: Option<bool>,
    pub rotation: Option<u16>,
    pub colors: colors::Colors,
    /// The screen to show the same as, `Some(None)` to stop.
    pub mirror: Option<Option<&'a Json>>,
}

/// The stored rules with one screen's rule created or updated, checked against what the screen
/// can do (`monitor` is its `hyprctl monitors all -j` entry).
pub fn set(
    rules: &[Json],
    monitor: &Json,
    change: Change,
    enabled_count: usize,
) -> Result<Vec<Json>, String> {
    let (field, name) = key(monitor);
    let modes: Vec<&str> = monitor
        .get("availableModes")
        .and_then(Json::as_array)
        .map(|modes| {
            modes
                .iter()
                .filter_map(Json::as_str)
                .map(without_hz)
                .collect()
        })
        .unwrap_or_default();
    let mut rule = rule_for(rules, monitor)
        .and_then(Json::as_object)
        .cloned()
        .unwrap_or_else(|| Map::from_iter([(field.to_owned(), json!(name))]));

    if let Some(mode) = &change.mode {
        if !modes.contains(&without_hz(mode)) {
            return Err(trf!("{name} has no mode {mode}", name, mode));
        }
        rule.insert("mode".into(), json!(without_hz(mode)));
    }
    if let Some(scale) = change.scale {
        let current = format!("{}x{}", monitor["width"], monitor["height"]);
        let mode = rule.get("mode").and_then(Json::as_str).unwrap_or(&current);
        let (width, height) =
            mode_size(mode).ok_or_else(|| trf!("unreadable mode {mode}", mode))?;
        let scales = valid_scales(width, height);
        if !scales.iter().any(|valid| (valid - scale).abs() < 0.005) {
            return Err(trf!(
                "scale {scale} blurs {width}x{height}, use one of {scales}",
                scale = scale,
                width = width,
                height = height,
                scales = format!("{:?}", scales)
            ));
        }
        rule.insert("scale".into(), json!(scale));
    }
    if let Some(enabled) = change.enabled {
        let currently = rule.get("enabled").and_then(Json::as_bool).unwrap_or(true);
        if !enabled && currently && enabled_count <= 1 {
            return Err(tr(
                "this is the last screen in use, it cannot be turned off",
            ));
        }
        rule.insert("enabled".into(), json!(enabled));
    }
    if let Some(rotation) = change.rotation {
        if ![0, 90, 180, 270].contains(&rotation) {
            return Err(tr("rotation must be 0, 90, 180 or 270 degrees"));
        }
        rule.insert("rotation".into(), json!(rotation));
    }
    colors::apply(&mut rule, monitor, &change.colors, name)?;
    match change.mirror {
        Some(None) => {
            rule.remove("mirror");
        }
        Some(Some(target)) => {
            // Hyprland ignores, silently, a mirror of a mirror and a mirror of itself.
            if key(target) == key(monitor)
                || rule_for(rules, target).is_some_and(|rule| rule.get("mirror").is_some())
                || rules.iter().any(|rule| rule["mirror"] == output(monitor))
            {
                return Err(trf!(
                    "{name} can only mirror another screen, not mirrored and not a mirror",
                    name
                ));
            }
            rule.insert("mirror".into(), json!(output(target)));
        }
        None => {}
    }

    let mut list = without_rule(rules, monitor);
    list.push(Json::Object(rule));
    Ok(list)
}

/// Place screens at once (the arrangement is one gesture): each gets its position, then all of
/// them shift so the top-left one sits at 0x0, as Hyprland expects.
pub fn arrange(rules: &[Json], placements: &[(&Json, i64, i64)]) -> Vec<Json> {
    let left = placements.iter().map(|&(_, x, _)| x).min().unwrap_or(0);
    let top = placements.iter().map(|&(_, _, y)| y).min().unwrap_or(0);
    let mut list = rules.to_vec();
    for &(monitor, x, y) in placements {
        let (field, name) = key(monitor);
        let mut rule = rule_for(&list, monitor)
            .and_then(Json::as_object)
            .cloned()
            .unwrap_or_else(|| Map::from_iter([(field.to_owned(), json!(name))]));
        rule.insert(
            "position".into(),
            json!(format!("{}x{}", x - left, y - top)),
        );
        list = without_rule(&list, monitor);
        list.push(Json::Object(rule));
    }
    list
}

/// For the Settings app: every connected screen, its stored rule, and the scales its mode allows.
pub fn listing(monitors: &[Json], rules: &[Json]) -> Json {
    Json::Array(separated(stored(monitors, rules)))
}

/// Every connected screen as its rule places it.
fn stored(monitors: &[Json], rules: &[Json]) -> Json {
    Json::Array(
        monitors
            .iter()
            .map(|monitor| {
                let rule = rule_for(rules, monitor).cloned().unwrap_or(json!({}));
                let mode = rule
                    .get("mode")
                    .and_then(Json::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("{}x{}", monitor["width"], monitor["height"]));
                let scales = mode_size(&mode)
                    .map(|(w, h)| valid_scales(w, h))
                    .unwrap_or_default();
                let modes: Vec<&str> = monitor
                    .get("availableModes")
                    .and_then(Json::as_array)
                    .map(|modes| {
                        modes
                            .iter()
                            .filter_map(Json::as_str)
                            .map(without_hz)
                            .collect()
                    })
                    .unwrap_or_default();
                let scale = rule
                    .get("scale")
                    .and_then(Json::as_f64)
                    .or_else(|| monitor["scale"].as_f64())
                    .unwrap_or(1.0);
                // Where the screen is and how much room it takes, in logical pixels, for the
                // arrangement drawing.
                let (x, y) = rule["position"]
                    .as_str()
                    .and_then(parse_position)
                    .unwrap_or((
                        monitor["x"].as_i64().unwrap_or(0),
                        monitor["y"].as_i64().unwrap_or(0),
                    ));
                let rotation = rule["rotation"].as_u64().unwrap_or(0);
                let (mut width, mut height) = mode_size(&mode).unwrap_or((0, 0));
                if rotation == 90 || rotation == 270 {
                    std::mem::swap(&mut width, &mut height);
                }
                json!({
                    "name": monitor["name"],
                    "label": monitor["label"],
                    "description": monitor["description"],
                    "key": key(monitor).1,
                    "mode": mode,
                    "scale": scale,
                    "rotation": rotation,
                    "x": x,
                    "y": y,
                    "width": (f64::from(width) / scale).round() as i64,
                    "height": (f64::from(height) / scale).round() as i64,
                    // A rule can say on while the compositor keeps the screen off: a closed lid.
                    "enabled": rule.get("enabled").and_then(Json::as_bool).unwrap_or(true)
                        && monitor["disabled"] != true,
                    // The key of the screen it shows the same as.
                    "can_wide": monitor["wide"].is_string(),
                    "wide": rule.get("cm").is_some_and(|cm| cm != "hdr"),
                    "hdr": rule["cm"] == "hdr",
                    "white": rule.get("white").unwrap_or(&monitor["hdr_white"]),
                    "peak": monitor["hdr_peak"],
                    "mirror": rule.get("mirror").and_then(Json::as_str).map(|output| output.trim_start_matches("desc:")),
                    "modes": modes,
                    "scales": scales,
                })
            })
            .collect(),
    )
}

#[derive(Subcommand)]
pub enum DisplaysAction {
    /// Every connected screen with its rule, modes and usable scales, as JSON.
    List,
    /// Change one screen, named by its description or connector (`fuze displays list`).
    Set {
        screen: String,
        #[arg(long)]
        mode: Option<String>,
        #[arg(long)]
        scale: Option<f64>,
        #[arg(long)]
        enabled: Option<bool>,
        /// Rotation in degrees: 0, 90, 180 or 270. Never reflects the picture.
        #[arg(long)]
        rotation: Option<u16>,
        /// Show the wide colors of a screen that has them.
        #[arg(long)]
        wide: Option<bool>,
        /// Turn HDR on or off, on a screen that takes it.
        #[arg(long)]
        hdr: Option<bool>,
        /// How bright the desktop is in HDR, in nits.
        #[arg(long)]
        white: Option<u32>,
        /// Show the same as another screen, or `none`.
        #[arg(long)]
        mirror: Option<String>,
    },
    /// Place screens, each as `<screen>=<x>,<y>` in logical pixels; the arrangement is shifted
    /// so its top-left corner is 0,0.
    Arrange {
        #[arg(required = true)]
        placements: Vec<String>,
    },
    /// Forget a screen's rule: it goes back to its preferred mode and an automatic scale.
    Reset { screen: String },
    /// Like `list`, now and at each change, one line each, until stdin closes.
    Watch,
    /// Print where the outputs sit, one JSON line now and one after every change, for the Mac
    /// launcher (fuze-display-link.service).
    Link,
    #[command(hide = true)]
    Ready { screen: String },
    /// Print the scale a screen without a rule gets, from its `<width>x<height>` in pixels and in
    /// millimetres (its pixels alone when that size is not to be trusted). Read by the compositor.
    Density {
        pixels: String,
        millimetres: String,
        #[arg(long)]
        laptop: bool,
    },
}

pub fn run(action: DisplaysAction) -> Result<(), Box<dyn std::error::Error>> {
    if let DisplaysAction::Ready { screen } = &action {
        return crate::launcher::ready(screen);
    }
    if let DisplaysAction::Density {
        pixels,
        millimetres,
        laptop,
    } = &action
    {
        println!("{}", crate::modes::density(pixels, millimetres, *laptop)?);
        return Ok(());
    }
    if matches!(action, DisplaysAction::Link) {
        return crate::launcher::watch();
    }
    let store = crate::config::Store::from_env();
    let connected = || -> Result<_, Box<dyn std::error::Error>> {
        let rules = store.list("displays.monitors")?;
        let output = Process::new("hyprctl")
            .args(["monitors", "all", "-j"])
            .output()?;
        let mut monitors = screens(
            serde_json::from_slice(&output.stdout).unwrap_or_default(),
            &rules,
        );
        let internal = crate::output("fuze-hw-internal-display", &[]).unwrap_or_default();
        let labels: Vec<String> = monitors
            .iter()
            .map(|monitor| {
                let name = monitor["name"].as_str().unwrap_or_default();
                names::label(monitor, internal.lines().any(|line| line == name))
            })
            .collect();
        for (monitor, label) in monitors.iter_mut().zip(names::numbered(labels)) {
            monitor["label"] = label.into();
            colors::describe(monitor);
        }
        Ok((monitors, rules))
    };
    if matches!(action, DisplaysAction::Watch) {
        return crate::watch(
            |_| {},
            || {
                let (monitors, rules) = connected()?;
                Ok(listing(&monitors, &rules))
            },
        );
    }
    let (monitors, rules) = connected()?;
    let updated = match action {
        DisplaysAction::List => {
            println!(
                "{}",
                serde_json::to_string_pretty(&listing(&monitors, &rules))?
            );
            return Ok(());
        }
        DisplaysAction::Set {
            screen,
            mode,
            scale,
            enabled,
            rotation,
            wide,
            hdr,
            white,
            mirror,
        } => {
            let monitor = find(&monitors, &screen)?;
            let mirror = match mirror.as_deref() {
                None => None,
                Some("none") => Some(None),
                Some(other) => Some(Some(find(&monitors, other)?)),
            };
            let enabled_count = listing(&monitors, &rules).as_array().map_or(0, |list| {
                list.iter()
                    .filter(|screen| screen["enabled"] == true)
                    .count()
            });
            let change = Change {
                mode,
                scale,
                enabled,
                rotation,
                colors: colors::Colors { wide, hdr, white },
                mirror,
            };
            reflow(
                &monitors,
                &rules,
                set(&rules, monitor, change, enabled_count)?,
                monitor,
            )
        }
        DisplaysAction::Arrange { placements } => {
            let placements = placements
                .iter()
                .map(|placement| {
                    let (screen, at) = placement
                        .rsplit_once('=')
                        .ok_or_else(|| trf!("'{placement}': use <screen>=<x>,<y>", placement))?;
                    let (x, y) = at
                        .split_once(',')
                        .and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)))
                        .ok_or_else(|| trf!("'{placement}': use <screen>=<x>,<y>", placement))?;
                    Ok((find(&monitors, screen)?, x, y))
                })
                .collect::<Result<Vec<_>, String>>()?;
            let arranged = arrange(&rules, &placements);
            if crowded(stored(&monitors, &arranged)) {
                return Err(tr("two screens in use cannot overlap").into());
            }
            arranged
        }
        DisplaysAction::Ready { .. }
        | DisplaysAction::Watch
        | DisplaysAction::Link
        | DisplaysAction::Density { .. } => {
            unreachable!("handled above")
        }
        DisplaysAction::Reset { screen } => without_rule(&rules, find(&monitors, &screen)?),
    };
    crate::notify(&[store.set_tables("displays.monitors", &updated)?]);
    Ok(())
}

#[cfg(test)]
#[path = "displays_tests.rs"]
mod tests;
