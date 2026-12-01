//! What a person reads for a screen, instead of its connector ("eDP-1", "DP-2").

use fuze::i18n::tr;
use serde_json::Value as Json;

/// The name a person reads, as macOS gives it: the computer's own panel is the built-in display,
/// another screen the name its EDID carries, else its maker's. Without a name, libdisplay-info
/// gives the product code as model ("0x0BCA").
pub fn label(monitor: &Json, internal: bool) -> String {
    if internal {
        return tr("Built-in Display");
    }
    let model = monitor["model"].as_str().unwrap_or_default().trim();
    let make = monitor["make"].as_str().unwrap_or_default().trim();
    if !model.is_empty() && !model.starts_with("0x") {
        model.to_owned()
    } else if !make.is_empty() {
        make.to_owned()
    } else {
        tr("Display")
    }
}

/// Two screens of the same name read "(1)" and "(2)" after it, as on a Mac.
pub fn numbered(labels: Vec<String>) -> Vec<String> {
    labels
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let same = |other: &&String| *other == label;
            if labels.iter().filter(same).count() > 1 {
                format!("{label} ({})", labels[..=index].iter().filter(same).count())
            } else {
                label.clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_screen_reads_by_the_name_it_gives() {
        let named = json!({ "name": "DP-2", "make": "Dell Inc.", "model": "DELL U2720Q" });
        assert_eq!(label(&named, false), "DELL U2720Q");
        let coded = json!({ "name": "DP-2", "make": "Dell Inc.", "model": "0x41A2" });
        assert_eq!(label(&coded, false), "Dell Inc.");
        let panel = json!({ "name": "eDP-1", "make": "BOE", "model": "0x0BCA" });
        assert_ne!(label(&panel, true), "BOE");
        assert!(!label(&json!({ "name": "HDMI-A-1" }), false).is_empty());
        let twins = ["Dell", "Dell", "LG"].map(str::to_owned).to_vec();
        assert_eq!(numbered(twins), ["Dell (1)", "Dell (2)", "LG"]);
    }
}
