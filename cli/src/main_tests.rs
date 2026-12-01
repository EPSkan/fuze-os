use std::os::unix::fs::symlink;
use std::path::Path;

use crate::{appearance, config, contrast};

// A domain the compositor reads but that is missing from the list would never reach it.
#[test]
fn every_domain_hyprland_reads_reloads_it() {
    let hypr = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rootfs/usr/share/fuze/hypr");
    let mut files = vec![hypr.clone()];
    while let Some(path) = files.pop() {
        if path.is_dir() {
            files.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (index, _) in text.match_indices("settings.") {
            let domain: String = text[index + 9..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            assert!(
                domain.is_empty() || crate::HYPRLAND_DOMAINS.contains(&domain.as_str()),
                "{} reads settings.{domain}",
                path.display()
            );
        }
    }
}

#[test]
fn a_change_reloads_only_what_reads_its_domain() {
    let readers = |domains: &[&str]| crate::readers(domains, "shell", "app styles", "hyprland");
    assert_eq!(readers(&["displays"]), ["shell", "hyprland"]);
    assert_eq!(readers(&["dock"]), ["shell"]);
    assert_eq!(
        readers(&["appearance"]),
        ["shell", "app styles", "hyprland"]
    );
    assert!(readers(&[]).is_empty());
}

#[test]
fn on_off_arguments_take_an_explicit_value() {
    use clap::Parser;
    // The Settings app sends "true" or "false": a bare flag would refuse both.
    for args in [
        ["fuze", "sound", "mute", "output", "false"].as_slice(),
        &["fuze", "network", "wifi", "true"],
    ] {
        assert!(crate::Cli::try_parse_from(args).is_ok(), "{args:?}");
    }
}

// The real defaults and theme from the repo, laid out like /usr/share/fuze.
#[test]
fn shipped_defaults_export_and_cover_the_appearance() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("fuze");
    std::fs::create_dir(&root).unwrap();
    symlink(
        repo.join("rootfs/usr/share/fuze/config"),
        root.join("config"),
    )
    .unwrap();
    symlink(repo.join("themes"), root.join("themes")).unwrap();

    let store = config::Store::new(root, dir.path().join("user"));
    let (all, warnings) = store.export().unwrap();
    assert!(warnings.is_empty());
    appearance::gsettings(&all).unwrap();
    appearance::qt_colors(&all).unwrap();
    appearance::gtk4_stylesheet(&store.get("theme").unwrap()).unwrap();
}

// The design-tokens lint for what `fuze appearance` writes: every color in the GTK and Qt
// files is one of the theme's, so no value can come from the code instead of themes/.
#[test]
fn generated_app_styles_only_hold_theme_colors() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("fuze");
    std::fs::create_dir(&root).unwrap();
    symlink(
        repo.join("rootfs/usr/share/fuze/config"),
        root.join("config"),
    )
    .unwrap();
    symlink(repo.join("themes"), root.join("themes")).unwrap();
    let store = config::Store::new(root, dir.path().join("user"));
    let (all, _) = store.export().unwrap();
    let theme = store.get("theme").unwrap();

    let mut allowed = std::collections::HashSet::new();
    for mode in ["dark", "light"] {
        for value in theme["color"][mode].as_object().unwrap().values() {
            let hex = value
                .as_str()
                .unwrap()
                .trim_start_matches('#')
                .to_lowercase();
            allowed.insert(hex[..6].to_owned());
        }
    }
    let outputs = [
        appearance::gtk4_stylesheet(&theme).unwrap(),
        appearance::gtk3_stylesheet(&theme, "dark", Path::new("/a")).unwrap(),
        appearance::gtk3_stylesheet(&theme, "light", Path::new("/a")).unwrap(),
        appearance::qt_colors(&all).unwrap(),
        appearance::ghostty_theme(&theme["color"]["dark"]).unwrap(),
        appearance::ghostty_theme(&theme["color"]["light"]).unwrap(),
    ];
    for output in outputs {
        for word in output.split(|c: char| !c.is_ascii_alphanumeric() && c != '#') {
            // A bare `#` starts a comment.
            let Some(hex) = word.strip_prefix('#').filter(|hex| !hex.is_empty()) else {
                continue;
            };
            // Qt writes #aarrggbb: the color is the last six digits.
            let rgb = &hex[hex.len().saturating_sub(6)..];
            assert!(allowed.contains(rgb), "#{hex} is not a theme color");
        }
        for rgba in output.split("rgba(").skip(1) {
            let channels: Vec<u8> = rgba
                .split(',')
                .take(3)
                .map(|c| c.trim().parse().unwrap())
                .collect();
            let rgb = format!("{:02x}{:02x}{:02x}", channels[0], channels[1], channels[2]);
            assert!(allowed.contains(&rgb), "rgba({rgba} is not a theme color");
        }
    }
}

#[test]
fn every_shipped_theme_passes_duotone_and_contrast() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("fuze");
    let user = dir.path().join("user");
    std::fs::create_dir_all(&user).unwrap();
    std::fs::create_dir(&root).unwrap();
    symlink(
        repo.join("rootfs/usr/share/fuze/config"),
        root.join("config"),
    )
    .unwrap();
    symlink(repo.join("themes"), root.join("themes")).unwrap();
    let store = config::Store::new(root, user.clone());

    let themes = std::fs::read_dir(repo.join("themes")).unwrap();
    for theme in themes.flatten().filter(|entry| entry.path().is_dir()) {
        let name = theme.file_name().into_string().unwrap();
        std::fs::write(
            user.join("appearance.toml"),
            format!("theme = \"{name}\"\n"),
        )
        .unwrap();
        let problems = contrast::check_theme(
            &store.get("theme").unwrap(),
            &store.contrast_rules().unwrap(),
        );
        assert!(problems.is_empty(), "theme {name}: {problems:#?}");
    }
}
