//! The link with the Mac launcher (mac/), over a virtual serial port: the guest tells it where
//! its outputs sit, and takes the arrangement of the Mac screens that show them.

use fuze::{i18n::tr, tr as trf};
use std::env;
use std::io::Write;
use std::process::Command as Process;

use serde_json::{Value as Json, json};

use crate::displays;

#[path = "forwarding.rs"]
mod forwarding;

/// The Mac launcher's arrangement, mirrored: each output (by connector name) where the Mac screen
/// that shows it sits, in points, with that screen's size in pixels and refresh rate, at the scale
/// the launcher renders at. On a Mac the Mac's own display settings are the ones the user knows:
/// the guest follows them.
pub fn mirror(request: &Json) -> Result<Vec<Json>, String> {
    let scale = request["scale"]
        .as_f64()
        .ok_or(tr("mirror request without a scale"))?;
    let outputs: Vec<Json> = request["arrange"]
        .as_array()
        .ok_or(tr("mirror request without an arrangement"))?
        .iter()
        .map(|output| json!({ "name": output["name"], "description": "" }))
        .collect();
    let placements: Vec<(&Json, i64, i64)> = outputs
        .iter()
        .zip(request["arrange"].as_array().into_iter().flatten())
        .map(|(output, at)| {
            (
                output,
                at["x"].as_i64().unwrap_or(0),
                at["y"].as_i64().unwrap_or(0),
            )
        })
        .collect();
    Ok(displays::arrange(&[], &placements)
        .into_iter()
        .map(|mut rule| {
            let wanted = request["arrange"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|output| output["name"] == rule["name"]);
            if let Some(output) = wanted {
                rule["scale"] = json!(scale);
                // The size and rate of the Mac screen, whatever modes the virtual one lists.
                rule["mode"] = json!(format!(
                    "{}x{}@{}",
                    output["width"],
                    output["height"],
                    output["refresh"].as_u64().unwrap_or(60)
                ));
            }
            rule
        })
        .collect())
}

/// Where each output sits, in logical pixels, from `hyprctl monitors -j`: what the Mac launcher
/// needs to put the pointer where the Mac's is.
pub fn layout(monitors: &[Json]) -> Json {
    Json::Array(
        monitors
            .iter()
            .map(|monitor| {
                let number = |field: &str| monitor[field].as_f64().unwrap_or(0.0);
                let scale = monitor["scale"]
                    .as_f64()
                    .filter(|scale| *scale > 0.0)
                    .unwrap_or(1.0);
                // Transforms 1, 3, 5 and 7 turn the output a quarter: width and height swap.
                let turned = monitor["transform"].as_i64().unwrap_or(0) % 2 == 1;
                let (width, height) = if turned {
                    (number("height"), number("width"))
                } else {
                    (number("width"), number("height"))
                };
                json!({
                    "name": monitor["name"],
                    "x": number("x"),
                    "y": number("y"),
                    "width": width / scale,
                    "height": height / scale,
                })
            })
            .collect(),
    )
}

pub fn watch() -> Result<(), Box<dyn std::error::Error>> {
    use std::io::BufRead;
    let print = || -> Result<(), Box<dyn std::error::Error>> {
        let output = Process::new("hyprctl").args(["monitors", "-j"]).output()?;
        let monitors: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout)?;
        let mut out = std::io::stdout().lock();
        writeln!(out, "{}", layout(&monitors))?;
        let directory = ready_directory()?;
        let outputs: Vec<&str> = monitors
            .iter()
            .filter_map(|monitor| monitor["name"].as_str())
            .filter(|name| directory.join(name).is_file())
            .collect();
        writeln!(
            out,
            "{}",
            json!({ "ready": !outputs.is_empty(), "outputs": outputs })
        )?;
        out.flush()?;
        Ok(())
    };
    let socket = format!(
        "{}/hypr/{}/.socket2.sock",
        env::var("XDG_RUNTIME_DIR")?,
        env::var("HYPRLAND_INSTANCE_SIGNATURE")?
    );
    let events = std::os::unix::net::UnixStream::connect(socket)?;
    let arrangement = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    // The other way, one JSON line per change: the Mac launcher's arrangement to mirror.
    std::thread::spawn({
        let arrangement = arrangement.clone();
        move || {
            // A virtual serial port reads as ended while nothing listens on the Mac side: try
            // again. Polls every second while the launcher is away; poll(2) if that ever matters.
            loop {
                for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                    let rules = serde_json::from_str(&line)
                        .map_err(|error| error.to_string())
                        .and_then(|request| mirror(&request));
                    match rules {
                        Ok(rules) => {
                            apply(&rules);
                            *arrangement.lock().unwrap() = rules;
                        }
                        Err(error) => eprintln!(
                            "{}",
                            trf!("fuze: ignoring the Mac arrangement: {error}", error)
                        ),
                    }
                }
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
    });
    std::thread::spawn(|| {
        if let Err(error) = forwarding::watch() {
            eprintln!(
                "{}",
                trf!("fuze: automatic service sharing stopped: {error}", error)
            );
        }
    });
    print()?;
    // Hyprland's event socket: one line per event, "name>>data".
    for line in std::io::BufReader::new(events).lines() {
        let line = line?;
        let event = line.split(">>").next().unwrap_or_default();
        if event == "monitorremoved" {
            let name = line
                .split_once(">>")
                .map(|(_, name)| name)
                .unwrap_or_default();
            if valid_connector(name) {
                let _ = std::fs::remove_file(ready_directory()?.join(name));
            }
        }
        if event == "configreloaded" {
            apply(&arrangement.lock().unwrap());
        }
        if matches!(event, "monitoradded" | "monitorremoved" | "configreloaded")
            || line == "custom>>fuze-ready"
        {
            print()?;
        }
    }
    Ok(())
}

fn ready_directory() -> Result<std::path::PathBuf, std::env::VarError> {
    Ok(
        std::path::PathBuf::from(env::var("XDG_RUNTIME_DIR")?).join(format!(
            "fuze-ready-{}",
            env::var("HYPRLAND_INSTANCE_SIGNATURE")?
        )),
    )
}

fn valid_connector(screen: &str) -> bool {
    !screen.is_empty()
        && screen
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

pub fn ready(screen: &str) -> Result<(), Box<dyn std::error::Error>> {
    if !valid_connector(screen) {
        return Err(tr("invalid display connector").into());
    }
    let directory = ready_directory()?;
    std::fs::create_dir_all(&directory)?;
    let file = directory.join(screen);
    std::fs::write(&file, b"")?;
    let output = Process::new("hyprctl")
        .args(["dispatch", "hl.dsp.event('fuze-ready')"])
        .output()?;
    if !output.status.success() || String::from_utf8_lossy(&output.stdout).trim() != "ok" {
        std::fs::remove_file(file)?;
        return Err(tr("could not announce the desktop frame").into());
    }
    Ok(())
}

/// The Mac's arrangement goes to the running compositor only, never into the user's displays
/// file: a value read from the hardware is not a setting (AGENTS.md). A reload forgets it, so it
/// is applied again after each one.
fn apply(rules: &[Json]) {
    if rules.is_empty() {
        return;
    }
    let table = crate::lua::chunk(&json!(rules));
    let table = table.trim_start_matches("return ").trim_end();
    // Its "ok" must not reach stdout, which is the port to the Mac.
    let applied = Process::new("hyprctl")
        .args(["eval", &format!("fuze.monitors.host({table})")])
        .output()
        .is_ok_and(|output| output.status.success());
    if !applied {
        eprintln!("{}", tr("fuze: the Mac arrangement was not applied"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_is_in_logical_pixels() {
        let monitors = [
            json!({ "name": "Virtual-1", "x": 0, "y": 0, "width": 2560, "height": 1440, "scale": 1.0, "transform": 0 }),
            json!({ "name": "Virtual-2", "x": 2560, "y": 0, "width": 2560, "height": 720, "scale": 1.6, "transform": 1 }),
        ];
        let layout = layout(&monitors);
        assert_eq!(layout[0]["width"], 2560.0);
        assert_eq!(
            (layout[1]["width"].clone(), layout[1]["height"].clone()),
            (json!(450.0), json!(1600.0))
        );
    }

    #[test]
    fn mirror_takes_the_mac_arrangement_and_scale() {
        let request = json!({ "scale": 1.0, "arrange": [
            { "name": "Virtual-1", "x": 0, "y": 0, "width": 2560, "height": 1440, "refresh": 240 },
            { "name": "Virtual-2", "x": 0, "y": 1440, "width": 2560, "height": 720, "refresh": 60 },
            { "name": "Virtual-3", "x": -2560, "y": 0, "width": 2560, "height": 1440, "refresh": 180 },
        ] });
        let rules = mirror(&request).unwrap();
        assert_eq!(
            rules[1],
            json!({ "name": "Virtual-2", "position": "2560x1440", "scale": 1.0, "mode": "2560x720@60" })
        );
        assert_eq!(rules[2]["position"], "0x0");
        assert_eq!(rules[0]["mode"], "2560x1440@240");
        assert!(mirror(&json!({})).is_err());
    }
}
