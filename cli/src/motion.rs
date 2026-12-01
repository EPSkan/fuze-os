//! The theme's motion as each engine reads it (ADR 0043): springs given by duration and bounce get
//! their stiffness and damping, and Hyprland gets its own units, the pace already applied.

use serde_json::{Map, Value as Json, json};

/// Where Motion considers a spring settled, as `shell/Commons/spring.js` finds it.
const SAFE_MIN: f64 = 0.001;
/// Hyprland stretches its animations with the pace; it cannot run them at no time at all.
const SLOWEST_PACE: f64 = 0.05;

/// Motion's findSpring, as `spring.js` runs it: the undamped frequency whose envelope has decayed to
/// SAFE_MIN after `duration` ms, for a mass of 1. Bounce 0 is critically damped.
pub fn physics(duration: f64, bounce: f64) -> (f64, f64) {
    let ratio = (1.0 - bounce).clamp(0.05, 1.0);
    let seconds = (duration / 1000.0).clamp(0.01, 10.0);
    let damped = |undamped: f64| undamped * (1.0 - ratio * ratio).sqrt();
    let envelope = |undamped: f64| {
        if ratio < 1.0 {
            let decay = undamped * ratio;
            SAFE_MIN - decay / damped(undamped) * (-decay * seconds).exp()
        } else {
            -SAFE_MIN + (-undamped * seconds).exp() * (undamped * seconds + 1.0)
        }
    };
    let derivative = |undamped: f64| {
        if ratio < 1.0 {
            let decay = undamped * ratio;
            let e = ratio * ratio * undamped * undamped * seconds;
            let g = (undamped * undamped) * (1.0 - ratio * ratio).sqrt();
            let factor = if -envelope(undamped) + SAFE_MIN > 0.0 {
                -1.0
            } else {
                1.0
            };
            factor * (-e * (-decay * seconds).exp()) / g
        } else {
            (-undamped * seconds).exp() * (-undamped * seconds * seconds)
        }
    };
    let mut undamped = 5.0 / seconds;
    for _ in 1..12 {
        undamped -= envelope(undamped) / derivative(undamped);
    }
    let stiffness = undamped * undamped;
    (stiffness, ratio * 2.0 * stiffness.sqrt())
}

pub fn resolve(theme: &mut Json) {
    let animation = &mut theme["animation"];
    let pace = animation["pace"].as_f64().unwrap_or(1.0).max(SLOWEST_PACE);
    let mut hyprland_springs = Map::new();
    if let Some(springs) = animation["spring"].as_object_mut() {
        for (name, spring) in springs {
            let duration = spring["duration"].as_f64().unwrap_or_default();
            let bounce = spring["bounce"].as_f64().unwrap_or_default();
            let (stiffness, damping) = physics(duration, bounce);
            spring["stiffness"] = json!(stiffness);
            spring["damping"] = json!(damping);
            spring["mass"] = json!(1.0);
            let (stiffness, damping) = physics(duration * pace, bounce);
            hyprland_springs.insert(
                name.clone(),
                json!({ "mass": 1.0, "stiffness": stiffness, "dampening": damping }),
            );
        }
    }
    let mut curves: Map<String, Json> = animation["curve"]
        .as_object()
        .map(|curves| {
            curves
                .iter()
                .filter(|(_, points)| points.is_array())
                .map(|(name, points)| (name.clone(), points.clone()))
                .collect()
        })
        .unwrap_or_default();
    let bounce = animation["workspace_bounce"].as_str().unwrap_or_default();
    curves.insert(
        "workspace".into(),
        animation["curve"]["workspace"][bounce].clone(),
    );
    // Hyprland counts in tenths of a second.
    let speeds: Map<String, Json> = animation
        .as_object()
        .map(|keys| {
            keys.iter()
                .filter(|(name, value)| *name != "pace" && value.is_number())
                .map(|(name, value)| {
                    let tenths = value.as_f64().unwrap_or_default() / 100.0 * pace;
                    (name.clone(), json!(tenths))
                })
                .collect()
        })
        .unwrap_or_default();
    animation["hyprland"] =
        json!({ "curves": curves, "springs": hyprland_springs, "speeds": speeds });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn springs_match_the_ones_the_desktop_moved_with() {
        // Hyprland's default spring, and the toggle's { stiffness 280, damping 24, mass 0.55 }.
        let (stiffness, damping) = physics(590.0, 0.215);
        assert!((stiffness / 238.1191 - 1.0).abs() < 0.002, "{stiffness}");
        assert!((damping / 24.2128 - 1.0).abs() < 0.002, "{damping}");
        let (stiffness, damping) = physics(378.0, 0.033);
        assert!(
            (stiffness / (280.0 / 0.55) - 1.0).abs() < 0.002,
            "{stiffness}"
        );
        assert!((damping / (24.0 / 0.55) - 1.0).abs() < 0.002, "{damping}");
    }

    #[test]
    fn hyprland_gets_tenths_of_a_second_and_springs_at_the_pace() {
        let mut theme = json!({ "animation": {
            "pace": 2.0, "workspace_bounce": "slight", "pad": 250,
            "curve": { "out": [0.23, 1.0, 0.32, 1.0], "workspace": { "slight": [0.05, 0.9, 0.1, 1.015] } },
            "spring": { "window": { "duration": 590, "bounce": 0.215 } },
        }});
        resolve(&mut theme);
        let hyprland = &theme["animation"]["hyprland"];
        assert_eq!(hyprland["speeds"], json!({ "pad": 5.0 }));
        assert_eq!(
            hyprland["curves"]["workspace"],
            json!([0.05, 0.9, 0.1, 1.015])
        );
        assert_eq!(hyprland["curves"]["out"], json!([0.23, 1.0, 0.32, 1.0]));
        // Twice the pace: a quarter of the stiffness, half the damping.
        let window = &theme["animation"]["spring"]["window"];
        let paced = &hyprland["springs"]["window"];
        let ratio = window["stiffness"].as_f64().unwrap() / paced["stiffness"].as_f64().unwrap();
        assert!((ratio - 4.0).abs() < 0.01, "{ratio}");
        let ratio = window["damping"].as_f64().unwrap() / paced["dampening"].as_f64().unwrap();
        assert!((ratio - 2.0).abs() < 0.01, "{ratio}");
    }
}
