//! Sound outputs and inputs: `fuze sound`, from PipeWire's own JSON (`pw-dump`) and the volume
//! `wpctl` reports.

use fuze::{i18n::tr, tr as trf};
use std::{fs, process::Command as Process, thread, time::Duration};

use clap::Subcommand;
use serde_json::{Value as Json, json};

/// How long the login sound waits for a default output: WirePlumber makes it a moment after the
/// session starts, and a sound later than this no longer greets the login.
const OUTPUT_WAIT: Duration = Duration::from_secs(5);
const OUTPUT_POLL: Duration = Duration::from_millis(100);

#[derive(Debug, PartialEq)]
pub struct Device {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub output: bool,
    pub default: bool,
}

/// What a person reads for a sound card's own port, instead of the chip's name ("Ryzen HD Audio
/// Controller Speaker").
fn port_label(port: &str) -> String {
    match port {
        "Speaker" => tr("Speakers"),
        "Headphones" => tr("Headphones"),
        "Digital Microphone" => tr("Built-in Microphone"),
        "Stereo Microphone" => tr("Microphone"),
        other => other.to_owned(),
    }
}

/// The port behind a node: the card's route for its profile device, in the node's direction.
fn route<'a>(objects: &'a [Json], props: &Json, output: bool) -> Option<&'a Json> {
    objects
        .iter()
        .find(|object| object["id"] == props["device.id"])?["info"]["params"]["EnumRoute"]
        .as_array()?
        .iter()
        .find(|route| {
            route["direction"] == if output { "Output" } else { "Input" }
                && route["devices"]
                    .as_array()
                    .is_some_and(|devices| devices.contains(&props["card.profile.device"]))
        })
}

/// The screen an HDMI or DisplayPort pin feeds, from an ALSA ELD file.
fn eld_screen(eld: &str) -> Option<String> {
    let field = |name: &str| {
        eld.lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::trim)
    };
    (field("monitor_present") == Some("1"))
        .then(|| field("monitor_name").map(str::to_owned))
        .flatten()
}

/// Every plugged screen with sound, in pin order.
fn sound_screens() -> Vec<String> {
    let mut files: Vec<_> = fs::read_dir("/proc/asound")
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|card| fs::read_dir(card.path()).into_iter().flatten().flatten())
        .map(|entry| entry.path())
        .filter(|path| path.to_string_lossy().contains("/eld#"))
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|file| eld_screen(&fs::read_to_string(file).ok()?))
        .collect()
}

/// HDMI outputs take the name of the screen they feed. PipeWire does not tie a port to a pin, so
/// both are taken in order: with two screens plugged, their names could swap.
fn name_screens(devices: &mut [Device], screens: &[String]) {
    let mut hdmi: Vec<&mut Device> = devices
        .iter_mut()
        .filter(|device| device.output && device.description.contains("HDMI"))
        .collect();
    hdmi.sort_by(|a, b| a.name.cmp(&b.name));
    for (device, screen) in hdmi.into_iter().zip(screens) {
        device.description.clone_from(screen);
    }
}

/// Every audio output (sink) and input (source) that can make or take sound, with the default ones
/// marked. A card lists all its ports, plugged or not: an empty HDMI pin stays out, unless it is
/// the default, or the page would show no device in use.
pub fn devices(dump: &Json) -> Vec<Device> {
    let objects = dump.as_array().map(Vec::as_slice).unwrap_or_default();
    let default = |key: &str| {
        objects
            .iter()
            .filter(|object| {
                object["type"] == "PipeWire:Interface:Metadata"
                    && object["props"]["metadata.name"] == "default"
            })
            .flat_map(|object| object["metadata"].as_array().cloned().unwrap_or_default())
            .find(|entry| entry["key"] == key)
            .and_then(|entry| entry["value"]["name"].as_str().map(str::to_owned))
    };
    let (sink, source) = (
        default("default.audio.sink"),
        default("default.audio.source"),
    );
    objects
        .iter()
        .filter(|object| object["type"] == "PipeWire:Interface:Node")
        .filter_map(|object| {
            let props = &object["info"]["props"];
            let output = match props["media.class"].as_str()? {
                "Audio/Sink" => true,
                "Audio/Source" => false,
                _ => return None,
            };
            let name = props["node.name"].as_str()?.to_owned();
            let default = Some(&name)
                == if output {
                    sink.as_ref()
                } else {
                    source.as_ref()
                };
            let route = route(objects, props, output);
            if !default && route.is_some_and(|route| route["available"] == "no") {
                return None;
            }
            let chip = objects
                .iter()
                .find(|object| object["id"] == props["device.id"]);
            let on_the_board =
                chip.is_some_and(|chip| chip["info"]["props"]["device.bus"] == "pci");
            let port = route
                .filter(|_| on_the_board)
                .and_then(|route| route["description"].as_str());
            Some(Device {
                id: object["id"].as_i64()?,
                description: port.map(port_label).unwrap_or_else(|| {
                    props["node.description"]
                        .as_str()
                        .unwrap_or(&name)
                        .to_owned()
                }),
                name,
                output,
                default,
            })
        })
        .collect()
}

/// `wpctl get-volume` prints "Volume: 0.60" or "Volume: 0.60 [MUTED]" -> (0.6, muted).
pub fn parse_volume(text: &str) -> Option<(f64, bool)> {
    let rest = text.trim().strip_prefix("Volume:")?.trim();
    let level = rest.split_whitespace().next()?.parse().ok()?;
    Some((level, rest.contains("[MUTED]")))
}

pub fn to_json(device: &Device, volume: Option<(f64, bool)>) -> Json {
    json!({
        "id": device.id,
        "name": device.name,
        "description": device.description,
        "kind": if device.output { "output" } else { "input" },
        "default": device.default,
        "volume": volume.map(|(level, _)| level),
        "muted": volume.map(|(_, muted)| muted),
    })
}

#[derive(Subcommand)]
pub enum SoundAction {
    /// Every output and input with the default ones and their volume, as JSON.
    List,
    /// Make this device (its name from `fuze sound list`) the default output or input.
    Use { name: String },
    /// Set the volume of the default output or input, 0 to 1.5.
    Volume {
        #[arg(value_parser = ["output", "input"])]
        kind: String,
        level: f64,
    },
    /// Mute or unmute the default output or input.
    Mute {
        #[arg(value_parser = ["output", "input"])]
        kind: String,
        #[arg(action = clap::ArgAction::Set)]
        muted: bool,
    },
    /// Play the login sound, unless `sound.login` is off.
    // Started once a session by fuze-login-sound.service, not by the shell, which restarts.
    Login,
    /// Play the sound of a desktop event, unless `sound.effects` is off.
    Play { event: Event },
}

/// The desktop events with a sound, each a line of Fuze's (sounds/<event>.ogg, ADR 0062).
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Event {
    Notification,
    Screenshot,
    Trash,
    Lock,
    Sleep,
    Denied,
    Logout,
    Restart,
    Shutdown,
    Updating,
    Update,
    Usb,
    Battery,
    Wake,
    Installed,
    Removed,
    Destructive,
    Connected,
    Bluetooth,
    Welcome,
    Didier,
    Objectively,
    Failed,
    Refused,
    Performance,
    Loud,
    Offline,
    Blocked,
}

fn play(sound: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    if Process::new("pw-play").arg(sound).status()?.success() {
        Ok(())
    } else {
        Err(trf!("pw-play {file} failed", file = sound.display()).into())
    }
}

/// Play an event's sound to its end, unless the user turned the effects off.
pub fn effect(event: Event) -> Result<(), Box<dyn std::error::Error>> {
    if fuze::config::Store::from_env().get("sound.effects")? != true {
        return Ok(());
    }
    play(&fuze::i18n::share_path().join(file(event)))
}

/// Play an event's sound where it only adds to what happened: one that cannot play is reported and
/// never fails the action.
pub fn hear(event: Event) {
    if let Err(error) = effect(event) {
        eprintln!("fuze: {error}");
    }
}

// Each event is one word, so its clap name is its lowercase Debug name.
fn file(event: Event) -> String {
    format!("sounds/{}.ogg", format!("{event:?}").to_lowercase())
}

pub fn run(action: SoundAction) -> Result<(), Box<dyn std::error::Error>> {
    let target = |kind: &str| {
        if kind == "output" {
            "@DEFAULT_AUDIO_SINK@"
        } else {
            "@DEFAULT_AUDIO_SOURCE@"
        }
    };
    let wpctl = |args: &[&str]| -> Result<(), Box<dyn std::error::Error>> {
        if crate::run(&[&["wpctl"], args].concat()) {
            Ok(())
        } else {
            Err(trf!("wpctl {arguments} failed", arguments = args.join(" ")).into())
        }
    };
    match action {
        SoundAction::List => {
            let dump = Process::new("pw-dump").output()?;
            let dump: serde_json::Value = serde_json::from_slice(&dump.stdout)?;
            let mut found = devices(&dump);
            name_screens(&mut found, &sound_screens());
            let list: Vec<serde_json::Value> = found
                .iter()
                .map(|device| {
                    let volume = Process::new("wpctl")
                        .args(["get-volume", &device.id.to_string()])
                        .output()
                        .ok()
                        .and_then(|out| parse_volume(&String::from_utf8_lossy(&out.stdout)));
                    to_json(device, volume)
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&list)?);
            Ok(())
        }
        SoundAction::Use { name } => {
            let dump = Process::new("pw-dump").output()?;
            let dump: serde_json::Value = serde_json::from_slice(&dump.stdout)?;
            let device = devices(&dump)
                .into_iter()
                .find(|device| device.name == name)
                .ok_or_else(|| trf!("no sound device '{name}'", name))?;
            wpctl(&["set-default", &device.id.to_string()])
        }
        SoundAction::Volume { kind, level } => {
            if !(0.0..=1.5).contains(&level) {
                return Err(tr("volume goes from 0 to 1.5").into());
            }
            wpctl(&["set-volume", target(&kind), &level.to_string()])
        }
        SoundAction::Mute { kind, muted } => {
            wpctl(&["set-mute", target(&kind), if muted { "1" } else { "0" }])
        }
        SoundAction::Login => {
            if fuze::config::Store::from_env().get("sound.login")? != true {
                return Ok(());
            }
            let sound = fuze::i18n::share_path().join("sounds/login.ogg");
            let mut waited = Duration::ZERO;
            while !crate::run(&["wpctl", "inspect", target("output")]) {
                if waited >= OUTPUT_WAIT {
                    return Err(tr("no sound output to play the login sound").into());
                }
                thread::sleep(OUTPUT_POLL);
                waited += OUTPUT_POLL;
            }
            play(&sound)?;
            // An account's first session is a new PC's: Fuze shows it off once, then never again.
            let welcomed = fuze::xdg_dir("XDG_STATE_HOME", ".local/state").join("fuze/welcomed");
            if !welcomed.exists() {
                effect(Event::Welcome)?;
                fs::create_dir_all(welcomed.parent().unwrap_or(&welcomed))?;
                fs::write(&welcomed, "")?;
            }
            Ok(())
        }
        SoundAction::Play { event } => effect(event),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_has_its_sound() {
        let share =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../rootfs/usr/share/fuze");
        for event in <Event as clap::ValueEnum>::value_variants() {
            assert!(share.join(file(*event)).is_file(), "{event:?} has no sound");
        }
    }

    fn dump() -> Json {
        serde_json::from_str(include_str!("../tests/fixtures/pw-dump.json")).unwrap()
    }

    #[test]
    fn finds_outputs_and_inputs_with_their_defaults() {
        let devices = devices(&dump());
        assert_eq!(devices.len(), 2);
        let output = devices.iter().find(|device| device.output).unwrap();
        assert_eq!(output.description, "Built-in Audio Analog Stereo");
        assert!(output.default);
        let input = devices.iter().find(|device| !device.output).unwrap();
        assert!(input.default);
        assert!(input.name.starts_with("alsa_input"));
    }

    fn node(id: i64, class: &str, port: i64, name: &str) -> Json {
        json!({ "id": id, "type": "PipeWire:Interface:Node", "info": { "props": {
            "media.class": class, "node.name": name, "node.description": format!("Chip {name}"),
            "device.id": 1, "card.profile.device": port,
        }}})
    }

    fn card() -> Json {
        json!({ "id": 1, "type": "PipeWire:Interface:Device", "info": {
            "props": { "device.bus": "pci" },
            "params": { "EnumRoute": [
                { "direction": "Output", "devices": [0], "available": "unknown", "description": "Speaker" },
                { "direction": "Output", "devices": [1], "available": "no", "description": "HDMI / DisplayPort 2 Output" },
                { "direction": "Output", "devices": [2], "available": "yes", "description": "HDMI / DisplayPort 1 Output" },
                { "direction": "Input", "devices": [0], "available": "no", "description": "Stereo Microphone" },
            ]},
        }})
    }

    #[test]
    fn an_unplugged_port_stays_out_and_the_rest_read_as_people_say_them() {
        let default = json!({ "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" },
            "metadata": [{ "key": "default.audio.source", "value": { "name": "kept" } }] });
        let dump = json!([
            card(),
            default,
            node(2, "Audio/Sink", 0, "speaker"),
            node(3, "Audio/Sink", 1, "hdmi2"),
            node(4, "Audio/Sink", 2, "hdmi1"),
            node(5, "Audio/Source", 0, "kept"),
        ]);
        let mut found = devices(&dump);
        let names: Vec<&str> = found.iter().map(|device| device.name.as_str()).collect();
        assert_eq!(names, ["speaker", "hdmi1", "kept"]);
        name_screens(&mut found, &["HG560T34".to_owned()]);
        assert_eq!(found[1].description, "HG560T34");
        assert_eq!(found[0].description, tr("Speakers"));
    }

    #[test]
    fn a_screen_is_named_only_while_it_is_there() {
        let eld = |present| {
            format!("monitor_present\t\t{present}\neld_valid\t\t1\nmonitor_name\t\tHG560T34\n")
        };
        assert_eq!(eld_screen(&eld(1)), Some("HG560T34".to_owned()));
        assert_eq!(eld_screen(&eld(0)), None);
    }

    #[test]
    fn nothing_from_an_empty_or_odd_dump() {
        assert!(devices(&json!([])).is_empty());
        assert!(devices(&json!({})).is_empty());
    }

    #[test]
    fn reads_wpctl_volume() {
        assert_eq!(parse_volume("Volume: 0.60\n"), Some((0.6, false)));
        assert_eq!(parse_volume("Volume: 0.35 [MUTED]"), Some((0.35, true)));
        assert_eq!(parse_volume("Error"), None);
    }
}
