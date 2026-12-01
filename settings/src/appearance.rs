use crate::pages::{Control, Group, Page, row, slider};

pub const PAGE: Page = Page {
    id: "appearance",
    title: "Appearance",
    groups: &[
        Group {
            title: "Style",
            rows: &[
                row(
                    "appearance.mode",
                    "Mode",
                    "For the desktop and every app",
                    Control::Choice(&[("dark", "Dark"), ("light", "Light")]),
                ),
                row(
                    "appearance.accent",
                    "Accent color",
                    "",
                    Control::Accent(&[
                        ("fuze", "Fuze"),
                        ("slate", "Gray"),
                        ("blue", "Blue"),
                        ("purple", "Purple"),
                        ("red", "Red"),
                        ("orange", "Orange"),
                        ("yellow", "Yellow"),
                        ("green", "Green"),
                    ]),
                ),
                row(
                    "appearance.app_icons",
                    "App icons",
                    "",
                    Control::Choice(&[("fuze", "Fuze"), ("color", "Colors"), ("mono", "Gray")]),
                ),
                row(
                    "appearance.mode_auto",
                    "Switch automatically",
                    "A mode picked by hand holds until the next switch",
                    Control::Choice(&[
                        ("off", "Never"),
                        ("sun", "At sunrise and sunset"),
                        ("times", "At set times"),
                    ]),
                ),
                row(
                    "appearance.light_from",
                    "Light from",
                    "At set times, 24-hour clock",
                    Control::Text,
                ),
                row(
                    "appearance.dark_from",
                    "Dark from",
                    "At set times, 24-hour clock",
                    Control::Text,
                ),
            ],
        },
        Group {
            title: "Windows",
            rows: crate::pages::window_controls::ROWS,
        },
        Group {
            title: "Shadows",
            rows: &[
                row(
                    "theme.shadow.enabled",
                    "Shadows under windows",
                    "",
                    Control::Switch,
                ),
                row(
                    "theme.shadow.range",
                    "Size",
                    "How far the shadow spreads",
                    slider(1.0),
                ),
                row(
                    "theme.shadow.power",
                    "Sharpness",
                    "Low is a soft haze, high a crisp edge",
                    slider(1.0),
                ),
                row(
                    "hyprland.decoration.shadow.sharp",
                    "Hard shadow",
                    "A plain shape with no fading edge",
                    Control::Switch,
                ),
                row(
                    "hyprland.decoration.shadow.scale",
                    "Shadow scale",
                    "Below 1 the shadow hides behind the window",
                    slider(0.05),
                ),
            ],
        },
        Group {
            title: "Transparency",
            rows: &[
                row(
                    "appearance.translucent",
                    "See-through backgrounds",
                    "Text stays solid",
                    Control::Switch,
                ),
                row(
                    "theme.translucency.apps",
                    "Background opacity",
                    "The same for Settings, Files and the terminal. 1 is opaque",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.active_opacity",
                    "Window in front",
                    "The whole window, text included. 1 is opaque",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.inactive_opacity",
                    "Other windows",
                    "The whole window, text included. 1 is opaque",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.fullscreen_opacity",
                    "Full screen windows",
                    "The whole window, text included. 1 is opaque",
                    slider(0.05),
                ),
            ],
        },
        Group {
            title: "Blur",
            rows: &[
                row(
                    "theme.blur.enabled",
                    "Blur behind",
                    "What shows through a transparent window is blurred. Costs graphics power",
                    Control::Switch,
                ),
                row("theme.blur.size", "Strength", "", slider(1.0)),
                row(
                    "theme.blur.passes",
                    "Quality",
                    "More passes look smoother and cost more",
                    slider(1.0),
                ),
                row(
                    "hyprland.decoration.blur.noise",
                    "Grain",
                    "A little noise hides banding",
                    slider(0.005),
                ),
                row(
                    "hyprland.decoration.blur.contrast",
                    "Contrast",
                    "",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.blur.brightness",
                    "Brightness",
                    "",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.blur.vibrancy",
                    "Color richness",
                    "Colors behind stay vivid",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.blur.vibrancy_darkness",
                    "Richness in dark areas",
                    "",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.blur.xray",
                    "See the wallpaper through",
                    "Blurred windows show the wallpaper, not the windows under them. Cheaper and calmer",
                    Control::Switch,
                ),
                row(
                    "hyprland.decoration.blur.popups",
                    "Blur behind menus",
                    "",
                    Control::Switch,
                ),
                row(
                    "hyprland.decoration.blur.special",
                    "Blur behind scratchpads",
                    "",
                    Control::Switch,
                ),
            ],
        },
        Group {
            title: "Darkening",
            rows: &[
                row(
                    "hyprland.decoration.dim_inactive",
                    "Darken other windows",
                    "So the one you type in stands out",
                    Control::Switch,
                ),
                row(
                    "hyprland.decoration.dim_strength",
                    "How much",
                    "",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.dim_special",
                    "Behind an open scratchpad",
                    "0 does not darken",
                    slider(0.05),
                ),
                row(
                    "hyprland.decoration.dim_around",
                    "Behind a dialog",
                    "0 does not darken",
                    slider(0.05),
                ),
            ],
        },
    ],
};

pub fn watch_style(app: &adw::Application) {
    use adw::prelude::*;
    use gtk::gio;
    let dir = gtk::glib::user_config_dir().join("gtk-4.0");
    let path = dir.join("gtk.css");
    let provider = gtk::CssProvider::new();
    provider.load_from_path(&path);
    let manager = adw::StyleManager::default();
    let colors = provider.clone();
    let schemes = gtk::glib::EnumClass::with_type(
        provider
            .find_property("prefers-color-scheme")
            .unwrap()
            .value_type(),
    )
    .unwrap();
    let follow_mode = move |manager: &adw::StyleManager| {
        let scheme = schemes
            .to_value_by_nick(if manager.is_dark() { "dark" } else { "light" })
            .unwrap();
        colors.set_property_from_value("prefers-color-scheme", &scheme);
    };
    follow_mode(&manager);
    manager.connect_dark_notify(follow_mode);
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("a display"),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
    );
    let monitor = gio::File::for_path(dir)
        .monitor_directory(gio::FileMonitorFlags::NONE, None::<&gio::Cancellable>)
        .expect("the GTK configuration directory");
    monitor.connect_changed(move |_, file, _, _| {
        if file
            .basename()
            .is_some_and(|name| matches!(name.to_str(), Some("fuze.css" | "gtk.css")))
        {
            provider.load_from_path(&path);
        }
    });
    app.connect_shutdown(move |_| {
        monitor.cancel();
    });
}
