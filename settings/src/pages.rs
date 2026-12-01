//! What the app shows, as data: one entry per setting row. Adding a setting to the app is adding a
//! row here; its key must exist in the shipped defaults (checked by test/unit.d/settings.sh).
//! What a setting accepts is fuze's (`fuze::rules`): rows only add labels and steps.

#[path = "window_controls.rs"]
pub(crate) mod window_controls;

use fuze::rules::{self, Rule};

pub enum Control {
    Switch,
    /// A switch for a setting stored as text: (value when off, value when on).
    SwitchOf(&'static str, &'static str),
    Language,
    /// Keys, recorded by pressing them (shortcut.rs).
    Shortcut,
    /// An installed app for a role (`fuze default-app <role>`).
    App(&'static str),
    /// A value on a scale, shown with the value. Its ends are the setting's range (`range`).
    Slider {
        step: f64,
    },
    /// (value stored, label shown), one for each value the setting accepts.
    Choice(&'static [(&'static str, &'static str)]),
    /// The theme's accents, as `Choice`, each shown in its color.
    Accent(&'static [(&'static str, &'static str)]),
    /// A number typed or stepped, within the setting's range (`range`).
    Number {
        step: f64,
    },
    Text,
}

pub struct Row {
    pub key: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub control: Control,
}

pub struct Group {
    pub title: &'static str,
    pub rows: &'static [Row],
}

pub struct Page {
    pub id: &'static str,
    pub title: &'static str,
    pub groups: &'static [Group],
}

pub(crate) const fn row(
    key: &'static str,
    title: &'static str,
    subtitle: &'static str,
    control: Control,
) -> Row {
    Row {
        key,
        title,
        subtitle,
        control,
    }
}

const SHORTCUT: Control = Control::Shortcut;

pub(crate) const fn slider(step: f64) -> Control {
    Control::Slider { step }
}

const fn number(step: f64) -> Control {
    Control::Number { step }
}

/// The ends of a slider or number row: the range `fuze` holds the setting to.
pub fn range(key: &str) -> (f64, f64) {
    match rules::rule(key) {
        Some(Rule::Range { min, max }) => (*min, *max),
        _ => panic!("'{key}' has no range in fuze's rules"),
    }
}

/// Pages by id: the sidebar (main.rs) decides where each one shows.
pub fn page(id: &str) -> &'static Page {
    PAGES
        .iter()
        .find(|page| page.id == id)
        .unwrap_or_else(|| panic!("no settings page '{id}'"))
}

pub const PAGES: &[Page] = &[
    Page {
        id: "language",
        title: "Language & Region",
        groups: &[Group {
            title: "Language & Region",
            rows: &[row(
                "datetime.language",
                "Interface language",
                "Fuze at once, the other apps as they next open",
                Control::Language,
            )],
        }],
    },
    Page {
        id: "datetime",
        title: "Date & Time",
        groups: &[Group {
            title: "",
            rows: &[row(
                "datetime.clock",
                "Clock",
                "",
                Control::Choice(&[("24h", "14:30"), ("12h", "2:30 PM")]),
            )],
        }],
    },
    crate::appearance::PAGE,
    Page {
        id: "keyboard",
        title: "Keyboard",
        groups: &[
            Group {
                title: "Advanced",
                rows: &[row(
                    "input.keyboard.options",
                    "XKB options",
                    "Comma separated, e.g. caps:escape",
                    Control::Text,
                )],
            },
            Group {
                title: "Key repeat",
                rows: &[
                    row(
                        "input.keyboard.repeat_rate",
                        "Speed",
                        "Repeats per second",
                        number(1.0),
                    ),
                    row(
                        "input.keyboard.repeat_delay",
                        "Delay",
                        "Milliseconds before repeating",
                        number(50.0),
                    ),
                    row(
                        "input.keyboard.numlock",
                        "Num Lock on at start",
                        "",
                        Control::Switch,
                    ),
                ],
            },
        ],
    },
    Page {
        id: "pointer",
        title: "Mouse & Touchpad",
        groups: &[
            Group {
                title: "Mouse",
                rows: &[
                    row("input.pointer.speed", "Pointer speed", "", slider(0.1)),
                    row(
                        "input.pointer.acceleration",
                        "Acceleration",
                        "Faster moves go further",
                        Control::SwitchOf("flat", "adaptive"),
                    ),
                    row(
                        "input.pointer.scroll_speed",
                        "Scrolling speed",
                        "",
                        slider(0.1),
                    ),
                    row(
                        "input.pointer.natural_scroll",
                        "Natural scrolling",
                        "Content follows the wheel",
                        Control::Switch,
                    ),
                    row(
                        "input.pointer.left_handed",
                        "Left-handed",
                        "Swap the left and right buttons",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.misc.middle_click_paste",
                        "Paste with the middle button",
                        "",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Focus",
                rows: &[
                    row(
                        "hyprland.input.follow_mouse",
                        "Focus",
                        "",
                        Control::Choice(&[
                            ("1", "Follows the pointer"),
                            ("0", "On click"),
                            ("2", "On click, hover still scrolls"),
                        ]),
                    ),
                    row(
                        "hyprland.misc.mouse_move_focuses_monitor",
                        "The pointer picks the screen",
                        "Moving onto a screen makes it the active one",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Pointer",
                rows: &[
                    row(
                        "hyprland.cursor.hide_on_key_press",
                        "Hide while typing",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.cursor.warp_on_change_workspace",
                        "Pointer jumps to the window",
                        "When switching workspaces",
                        Control::SwitchOf("0", "1"),
                    ),
                    row(
                        "hyprland.cursor.inactive_timeout",
                        "Hide after",
                        "Seconds without moving, 0 never",
                        slider(1.0),
                    ),
                ],
            },
            Group {
                title: "Touchpad",
                rows: &[
                    row(
                        "input.touchpad.tap_to_click",
                        "Tap to click",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "input.touchpad.right_click",
                        "Right click",
                        "",
                        Control::Choice(&[
                            ("fingers", "Two fingers"),
                            ("areas", "Bottom right corner"),
                        ]),
                    ),
                    row(
                        "input.touchpad.natural_scroll",
                        "Natural scrolling",
                        "Content follows the fingers",
                        Control::Switch,
                    ),
                    row(
                        "input.touchpad.scroll_speed",
                        "Scrolling speed",
                        "",
                        slider(0.1),
                    ),
                    row(
                        "input.touchpad.disable_while_typing",
                        "Ignore while typing",
                        "A palm on the touchpad does not move the pointer",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.input.touchpad.drag_3fg",
                        "Drag with fingers",
                        "As on a Mac",
                        Control::Choice(&[
                            ("0", "Off"),
                            ("1", "Three fingers"),
                            ("2", "Four fingers"),
                        ]),
                    ),
                    row(
                        "hyprland.input.touchpad.tap_and_drag",
                        "Tap and drag",
                        "Tap, then slide the finger to drag",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.input.touchpad.drag_lock",
                        "Keep dragging",
                        "When the finger lifts during a drag",
                        Control::Choice(&[("0", "Stop"), ("1", "Briefly"), ("2", "Until a tap")]),
                    ),
                    row(
                        "hyprland.input.touchpad.middle_button_emulation",
                        "Middle click with both buttons",
                        "",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Swipe between workspaces",
                rows: &[
                    row(
                        "input.touchpad.workspace_swipe",
                        "Fingers",
                        "",
                        Control::Choice(&[("3", "Three"), ("4", "Four"), ("0", "Off")]),
                    ),
                    row(
                        "hyprland.gestures.workspace_swipe_invert",
                        "Content follows the fingers",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.gestures.workspace_swipe_distance",
                        "Swipe length",
                        "In pixels for a whole workspace",
                        slider(50.0),
                    ),
                    row(
                        "hyprland.gestures.workspace_swipe_create_new",
                        "Swipe past the last to make a new one",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.gestures.workspace_swipe_forever",
                        "Keep swiping across several",
                        "",
                        Control::Switch,
                    ),
                ],
            },
        ],
    },
    Page {
        id: "energy",
        title: "Energy",
        groups: &[
            Group {
                title: "",
                rows: &[row(
                    "power.key",
                    "Power key",
                    "A short press. Screens off, it only turns them on",
                    Control::Choice(&[("suspend", "Lock and sleep"), ("nothing", "Nothing")]),
                )],
            },
            Group {
                title: "On battery",
                rows: &[
                    row(
                        "idle.battery.lock_after",
                        "Lock after",
                        "Minutes without input, the screens fading out as it locks. 0 never locks",
                        number(1.0),
                    ),
                    row(
                        "idle.battery.screen_off_after",
                        "Turn screens off after",
                        "Minutes without input, 0 never",
                        number(1.0),
                    ),
                    row(
                        "idle.battery.sleep_after",
                        "Sleep after",
                        "Minutes without input, 0 never",
                        number(1.0),
                    ),
                ],
            },
            Group {
                title: "Plugged in",
                rows: &[
                    row(
                        "idle.plugged.lock_after",
                        "Lock after",
                        "Minutes without input, the screens fading out as it locks. 0 never locks",
                        number(1.0),
                    ),
                    row(
                        "idle.plugged.screen_off_after",
                        "Turn screens off after",
                        "Minutes without input, 0 never",
                        number(1.0),
                    ),
                    row(
                        "idle.plugged.sleep_after",
                        "Sleep after",
                        "Minutes without input, 0 never",
                        number(1.0),
                    ),
                ],
            },
        ],
    },
    Page {
        id: "lock",
        title: "Lock Screen",
        groups: &[Group {
            title: "Unlock",
            rows: &[row(
                "lock.fingerprint",
                "With a fingerprint",
                "On a computer with a reader, once a finger is enrolled in Users",
                Control::Switch,
            )],
        }],
    },
    Page {
        id: "windows",
        title: "Desktop & Windows",
        groups: &[
            Group {
                title: "Tiling",
                rows: &[
                    row(
                        "hyprland.general.layout",
                        "Layout",
                        "How windows share the screen",
                        Control::Choice(&[
                            ("dwindle", "Splits"),
                            ("master", "Main and stack"),
                            ("scrolling", "Columns side by side"),
                        ]),
                    ),
                    row(
                        "theme.window.gap_inner",
                        "Space between windows",
                        "In pixels",
                        slider(1.0),
                    ),
                    row(
                        "theme.window.gap_outer",
                        "Margin at the screen edges",
                        "In pixels",
                        slider(1.0),
                    ),
                    row(
                        "hyprland.general.gaps_workspaces",
                        "Space between workspaces",
                        "When sliding from one to the next",
                        slider(10.0),
                    ),
                ],
            },
            Group {
                title: "Splits",
                rows: &[
                    row(
                        "hyprland.dwindle.force_split",
                        "New window",
                        "Which half of the window it splits it takes",
                        Control::Choice(&[
                            ("0", "Under the pointer"),
                            ("2", "Right or below"),
                            ("1", "Left or above"),
                        ]),
                    ),
                    row(
                        "hyprland.dwindle.smart_split",
                        "Split where the pointer is",
                        "Not by the window's shape",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.dwindle.preserve_split",
                        "Keep split directions",
                        "Closing a window does not turn the others",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.dwindle.default_split_ratio",
                        "First split",
                        "1 is half and half",
                        slider(0.05),
                    ),
                    row(
                        "hyprland.dwindle.smart_resizing",
                        "Resize from the nearest edge",
                        "",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Main and stack",
                rows: &[
                    row(
                        "hyprland.master.mfact",
                        "Main window size",
                        "Share of the screen",
                        slider(0.05),
                    ),
                    row(
                        "hyprland.master.orientation",
                        "Main window side",
                        "",
                        Control::Choice(&[
                            ("left", "Left"),
                            ("right", "Right"),
                            ("top", "Top"),
                            ("bottom", "Bottom"),
                            ("center", "Center"),
                        ]),
                    ),
                    row(
                        "hyprland.master.new_status",
                        "New window",
                        "",
                        Control::Choice(&[
                            ("slave", "In the stack"),
                            ("master", "As the main one"),
                        ]),
                    ),
                    row(
                        "hyprland.master.smart_resizing",
                        "Resize from the nearest edge",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.master.new_on_top",
                        "New windows on top of the stack",
                        "",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Columns side by side",
                rows: &[
                    row(
                        "hyprland.scrolling.column_width",
                        "Column width",
                        "Share of the screen",
                        slider(0.05),
                    ),
                    row(
                        "hyprland.scrolling.follow_focus",
                        "Scroll to the window in focus",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.scrolling.fullscreen_on_one_column",
                        "A lone column fills the screen",
                        "",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Tabs",
                rows: &[
                    row(
                        "hyprland.group.groupbar.enabled",
                        "Tab bar",
                        "Above windows stacked as tabs",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.group.groupbar.render_titles",
                        "Titles in tabs",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.group.groupbar.height",
                        "Tab height",
                        "In pixels",
                        slider(1.0),
                    ),
                    row(
                        "hyprland.group.groupbar.rounding",
                        "Tab rounding",
                        "",
                        slider(1.0),
                    ),
                    row(
                        "hyprland.group.groupbar.stacked",
                        "Tabs one under the other",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.group.groupbar.middle_click_close",
                        "Close a tab with the middle button",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.group.groupbar.scrolling",
                        "Scroll on the tab bar to switch tabs",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.group.auto_group",
                        "New windows open as a tab",
                        "When the window in focus has tabs",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.group.insert_after_current",
                        "New tab next to the current one",
                        "Otherwise at the end",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.group.drag_into_group",
                        "Drag a window onto tabs",
                        "",
                        Control::Choice(&[
                            ("1", "Joins them"),
                            ("2", "Joins them over the tab bar only"),
                            ("0", "Does not join"),
                        ]),
                    ),
                    row(
                        "hyprland.group.merge_groups_on_drag",
                        "Drag tabs onto tabs to merge them",
                        "",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Floating windows",
                rows: &[
                    row(
                        "hyprland.general.snap.enabled",
                        "Snap to edges",
                        "Floating windows stick to each other and to the screen edges",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.general.snap.window_gap",
                        "Snap distance to windows",
                        "In pixels",
                        slider(1.0),
                    ),
                    row(
                        "hyprland.general.snap.monitor_gap",
                        "Snap distance to the screen edge",
                        "In pixels",
                        slider(1.0),
                    ),
                    row(
                        "hyprland.general.snap.respect_gaps",
                        "Keep the window gaps when snapping",
                        "",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Resizing",
                rows: &[
                    row(
                        "hyprland.general.resize_on_border",
                        "Resize from the edges",
                        "Drag a window's edge to resize it",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.general.extend_border_grab_area",
                        "Edge grab area",
                        "In pixels",
                        slider(1.0),
                    ),
                    row(
                        "hyprland.general.hover_icon_on_border",
                        "Resize pointer on the edges",
                        "",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Behaviour",
                rows: &[
                    row(
                        "hyprland.misc.focus_on_activate",
                        "Apps asking for attention take the focus",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.misc.enable_anr_dialog",
                        "Offer to close apps that stop responding",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.misc.enable_swallow",
                        "The terminal makes way",
                        "A terminal that opens a graphical app hides until it closes",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.binds.workspace_back_and_forth",
                        "Back and forth",
                        "Pressing the workspace you are on goes back to the previous one",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.binds.window_direction_monitor_fallback",
                        "Cross screens with direction keys",
                        "Past the edge, focus and windows go to the next screen",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.binds.hide_special_on_workspace_change",
                        "Close the scratchpad when switching workspaces",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.misc.close_special_on_empty",
                        "Close an empty scratchpad",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.misc.exit_window_retains_fullscreen",
                        "Stay full screen after closing a window",
                        "The next window takes its place full screen",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.animations.workspace_wraparound",
                        "Wrap around",
                        "After the last workspace comes the first",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Animations",
                rows: &[
                    row("theme.animation.enabled", "Animations", "", Control::Switch),
                    row(
                        "theme.animation.pace",
                        "Duration",
                        "1 is the designed pace. Lower is quicker",
                        slider(0.1),
                    ),
                    row(
                        "theme.animation.workspace",
                        "Switching workspaces",
                        "",
                        Control::Choice(&[
                            ("slide", "Slide sideways"),
                            ("slidevert", "Slide up and down"),
                            ("slidefade", "Slide and fade"),
                            ("fade", "Fade"),
                        ]),
                    ),
                    row(
                        "theme.animation.workspace_bounce",
                        "Bounce when switching",
                        "How far the new workspace goes past its place before settling",
                        Control::Choice(&[
                            ("slight", "Slight"),
                            ("none", "None"),
                            ("strong", "Pronounced"),
                        ]),
                    ),
                    row(
                        "hyprland.misc.animate_manual_resizes",
                        "Animate resizing",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.misc.animate_mouse_windowdragging",
                        "Animate dragging",
                        "",
                        Control::Switch,
                    ),
                    row(
                        "hyprland.decoration.motion_blur.enabled",
                        "Motion blur",
                        "Moving windows blur a little. Costs graphics power",
                        Control::Switch,
                    ),
                ],
            },
            Group {
                title: "Moving around",
                rows: &[
                    row("bindings.focus_up", "Focus up", "", SHORTCUT),
                    row("bindings.focus_left", "Focus left", "", SHORTCUT),
                    row("bindings.focus_down", "Focus down", "", SHORTCUT),
                    row("bindings.focus_right", "Focus right", "", SHORTCUT),
                    row("bindings.cycle", "Next window", "", SHORTCUT),
                    row("bindings.workspace_next", "Next workspace", "", SHORTCUT),
                    row(
                        "bindings.workspace_previous",
                        "Previous workspace",
                        "",
                        SHORTCUT,
                    ),
                    row(
                        "bindings.modifier",
                        "Main modifier",
                        "With 1 to 9 for workspaces, or the pads while one is open, with the mouse to move",
                        Control::Choice(&[
                            ("SUPER", "Super (⌘ on a Mac)"),
                            ("ALT", "Alt"),
                            ("CTRL", "Ctrl"),
                        ]),
                    ),
                ],
            },
            Group {
                title: "Arranging windows",
                rows: &[
                    row("bindings.move_up", "Move up", "", SHORTCUT),
                    row("bindings.move_left", "Move left", "", SHORTCUT),
                    row("bindings.move_down", "Move down", "", SHORTCUT),
                    row("bindings.move_right", "Move right", "", SHORTCUT),
                    row("bindings.wider", "Wider", "", SHORTCUT),
                    row("bindings.narrower", "Narrower", "", SHORTCUT),
                    row("bindings.taller", "Taller", "", SHORTCUT),
                    row("bindings.shorter", "Shorter", "", SHORTCUT),
                    row(
                        "bindings.resize_step",
                        "Resize step",
                        "In pixels, per press",
                        number(10.0),
                    ),
                    row("bindings.split", "Change split direction", "", SHORTCUT),
                    row("bindings.fullscreen", "Full screen", "", SHORTCUT),
                    row(
                        "bindings.float",
                        "Float, or detach a scratchpad",
                        "",
                        SHORTCUT,
                    ),
                    row(
                        "bindings.pin",
                        "Keep on every workspace",
                        "A floating window",
                        SHORTCUT,
                    ),
                    row("bindings.center", "Center", "A floating window", SHORTCUT),
                    row("bindings.close", "Close", "", SHORTCUT),
                ],
            },
            Group {
                title: "Tab shortcuts",
                rows: &[
                    row(
                        "bindings.tabs",
                        "Turn tabs on or off",
                        "Stacks the windows of a split as tabs",
                        SHORTCUT,
                    ),
                    row("bindings.tab_next", "Next tab", "", SHORTCUT),
                    row("bindings.tab_previous", "Previous tab", "", SHORTCUT),
                ],
            },
        ],
    },
    Page {
        id: "wallpaper",
        title: "Wallpaper",
        groups: &[Group {
            title: "",
            rows: &[row(
                "appearance.wallpaper_fit",
                "Fit",
                "",
                Control::Choice(&[
                    ("fill", "Fill the screen"),
                    ("fit", "Show the whole picture"),
                    ("center", "Centered, actual size"),
                ]),
            )],
        }],
    },
    Page {
        id: "fonts",
        title: "Fonts",
        groups: &[Group {
            title: "",
            rows: &[row(
                "theme.font.size",
                "Size",
                "Text of the desktop and of every app, in pixels",
                slider(1.0),
            )],
        }],
    },
    Page {
        id: "scratchpads",
        title: "Scratchpads",
        groups: &[
            Group {
                title: "Pads",
                rows: &[row(
                    "theme.scratchpad.size",
                    "Size",
                    "Share of the screen a pad covers",
                    slider(0.05),
                )],
            },
            Group {
                title: "Shortcuts",
                rows: &[row("bindings.pad_toggle", "Last scratchpad", "", SHORTCUT)],
            },
        ],
    },
    Page {
        id: "dock",
        title: "Dock",
        groups: &[Group {
            title: "",
            rows: &[
                row(
                    "dock.enabled",
                    "Show the Dock",
                    "Apps to open and switch with the pointer",
                    Control::Switch,
                ),
                row(
                    "dock.position",
                    "Position on screen",
                    "",
                    Control::Choice(&[("bottom", "Bottom"), ("left", "Left"), ("right", "Right")]),
                ),
                row(
                    "dock.screens",
                    "Show on",
                    "",
                    Control::Choice(&[
                        ("all", "All screens"),
                        ("focused", "The screen in use"),
                        ("main", "The main screen"),
                        ("chosen", "Chosen screens"),
                    ]),
                ),
                row(
                    "dock.minimize_effect",
                    "Minimize effect",
                    "",
                    Control::Choice(&[("genie", "Genie"), ("scale", "Shrink"), ("none", "None")]),
                ),
                row("dock.icon_size", "Size", "Icons, in pixels", slider(4.0)),
                row(
                    "dock.magnification",
                    "Magnification",
                    "How much an icon grows under the pointer. 1 for none",
                    slider(0.1),
                ),
                row(
                    "dock.autohide",
                    "Hide automatically",
                    "Shows when the pointer touches the edge of the screen",
                    Control::Switch,
                ),
                row(
                    "dock.show_running",
                    "Show open apps",
                    "In the order they were opened, after the apps kept in the Dock",
                    Control::Switch,
                ),
                row(
                    "dock.show_trash",
                    "Show the trash",
                    "At the end of the Dock",
                    Control::Switch,
                ),
                row(
                    "dock.background",
                    "Background",
                    "A black band behind the icons",
                    Control::Switch,
                ),
            ],
        }],
    },
    Page {
        id: "notifications",
        title: "Notifications",
        groups: &[Group {
            title: "In the island",
            rows: &[
                row(
                    "notifications.do_not_disturb",
                    "Do not disturb",
                    "Notifications wait in the history. Urgent ones still show",
                    Control::Switch,
                ),
                row(
                    "notifications.timeout",
                    "Shown for",
                    "Seconds. Urgent ones stay until dismissed",
                    number(1.0),
                ),
            ],
        }],
    },
    Page {
        id: "sound",
        title: "Sound",
        groups: &[Group {
            title: "",
            rows: &[
                row(
                    "sound.login",
                    "Sound at login",
                    "Disco con Tutti by Kevin MacLeod, CC BY 4.0",
                    Control::Switch,
                ),
                row(
                    "sound.effects",
                    "Sound effects",
                    "Fuze's voice at each desktop event: a notification, the lock, a USB key…",
                    Control::Switch,
                ),
            ],
        }],
    },
    Page {
        id: "shortcuts",
        title: "Shortcuts",
        groups: &[
            Group {
                title: "Apps",
                rows: &[
                    row("bindings.launcher", "Launcher", "", SHORTCUT),
                    row("bindings.terminal", "Terminal", "", SHORTCUT),
                    row("bindings.files", "Files", "", SHORTCUT),
                    row("bindings.lock", "Lock", "", SHORTCUT),
                ],
            },
            Group {
                title: "Screenshots",
                rows: &[
                    row(
                        "bindings.screenshot_area",
                        "Area",
                        "Saved in Pictures and copied",
                        SHORTCUT,
                    ),
                    row("bindings.screenshot_window", "Window", "", SHORTCUT),
                    row("bindings.screenshot_screen", "Screen", "", SHORTCUT),
                ],
            },
        ],
    },
    Page {
        id: "apps",
        title: "Apps",
        groups: &[
            Group {
                title: "Opened by shortcuts",
                rows: &[
                    row("apps.terminal", "Terminal", "", Control::App("terminal")),
                    row(
                        "apps.files",
                        "Files",
                        "Also opens folders",
                        Control::App("files"),
                    ),
                    row(
                        "apps.browser",
                        "Browser",
                        "Also opens links",
                        Control::App("browser"),
                    ),
                ],
            },
            Group {
                title: "Terminal",
                rows: &[row(
                    "terminal.greeting",
                    "Show the Fuze logo in a new terminal",
                    "",
                    Control::Switch,
                )],
            },
        ],
    },
    Page {
        id: "accessibility",
        title: "Accessibility",
        groups: &[Group {
            title: "Seeing",
            rows: &[
                row(
                    "hyprland.cursor.zoom_factor",
                    "Zoom",
                    "Magnify around the pointer. 1 is off",
                    slider(0.25),
                ),
                row(
                    "hyprland.cursor.zoom_rigid",
                    "Keep the pointer in the middle when zoomed",
                    "",
                    Control::Switch,
                ),
                row("theme.cursor.size", "Pointer size", "", slider(4.0)),
            ],
        }],
    },
    Page {
        id: "display_options",
        title: "Display Options",
        groups: &[Group {
            title: "",
            rows: &[
                row(
                    "hyprland.misc.vrr",
                    "Variable refresh rate",
                    "Smoother games and video on screens that support it",
                    Control::Choice(&[("0", "Off"), ("1", "On"), ("2", "Full screen only")]),
                ),
                row(
                    "hyprland.general.allow_tearing",
                    "Allow tearing in games",
                    "Lower latency, a visible line at times",
                    Control::Switch,
                ),
                row(
                    "hyprland.render.direct_scanout",
                    "Direct to the screen in full screen",
                    "Lower latency for games and video",
                    Control::Choice(&[("0", "Off"), ("1", "On"), ("2", "Games only")]),
                ),
                row(
                    "hyprland.xwayland.force_zero_scaling",
                    "Sharp older apps",
                    "X11 apps render at full resolution on scaled screens. They may look small",
                    Control::Switch,
                ),
                row(
                    "hyprland.xwayland.enabled",
                    "Older X11 apps",
                    "When off, they do not open",
                    Control::Switch,
                ),
            ],
        }],
    },
];

/// Every text the pages show, for the translation check (test/unit.d/i18n.sh).
pub fn strings() -> impl Iterator<Item = &'static str> {
    PAGES
        .iter()
        .flat_map(|page| {
            std::iter::once(page.title).chain(page.groups.iter().flat_map(|group| {
                std::iter::once(group.title).chain(group.rows.iter().flat_map(|row| {
                    let labels: Vec<&'static str> = match &row.control {
                        Control::Choice(choices) | Control::Accent(choices) => {
                            choices.iter().map(|(_, label)| *label).collect()
                        }
                        _ => Vec::new(),
                    };
                    [row.title, row.subtitle].into_iter().chain(labels)
                }))
            }))
        })
        .filter(|text| !text.is_empty())
}

pub fn keys() -> impl Iterator<Item = &'static str> {
    PAGES
        .iter()
        .flat_map(|page| page.groups)
        .flat_map(|group| group.rows)
        .map(|row| row.key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_ids_and_keys_are_unique() {
        let mut ids: Vec<_> = PAGES.iter().map(|page| page.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), PAGES.len());
        let mut all: Vec<_> = keys().collect();
        let count = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), count);
    }

    // Two options never hide behind a dropdown: they show side by side, or are a switch.
    #[test]
    fn two_options_show_side_by_side() {
        for row in PAGES
            .iter()
            .flat_map(|page| page.groups)
            .flat_map(|group| group.rows)
        {
            if let Control::Choice(choices) = &row.control {
                let labels: Vec<_> = choices.iter().map(|(_, label)| *label).collect();
                assert!(
                    labels.len() > 2 || fuze_settings::controls::segmentable(&labels),
                    "{}",
                    row.key
                );
            }
        }
    }

    // A row offers exactly what fuze accepts, and every rule has a row to set it from.
    #[test]
    fn rows_match_fuzes_rules() {
        let rows: Vec<&Row> = PAGES
            .iter()
            .flat_map(|page| page.groups)
            .flat_map(|group| group.rows)
            .collect();
        for row in &rows {
            match (&row.control, rules::rule(row.key)) {
                (Control::Choice(choices), Some(Rule::OneOf(values))) => {
                    let mut offered: Vec<_> = choices.iter().map(|(value, _)| *value).collect();
                    let mut accepted = values.to_vec();
                    offered.sort_unstable();
                    accepted.sort_unstable();
                    assert_eq!(offered, accepted, "{}", row.key);
                }
                (Control::Accent(choices), Some(Rule::Accent)) => {
                    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                    let dir = tempfile::tempdir().unwrap();
                    std::os::unix::fs::symlink(repo.join("themes"), dir.path().join("themes"))
                        .unwrap();
                    std::os::unix::fs::symlink(
                        repo.join("rootfs/usr/share/fuze/config"),
                        dir.path().join("config"),
                    )
                    .unwrap();
                    let store =
                        fuze::config::Store::new(dir.path().into(), dir.path().join("user"));
                    let accents = store.get("theme.accents").unwrap();
                    let mut offered: Vec<_> = choices.iter().map(|(value, _)| *value).collect();
                    let mut accepted: Vec<_> = accents
                        .as_object()
                        .unwrap()
                        .keys()
                        .map(String::as_str)
                        .collect();
                    offered.sort_unstable();
                    accepted.sort_unstable();
                    assert_eq!(offered, accepted, "{}", row.key);
                }
                (Control::SwitchOf(off, on), Some(Rule::OneOf(values))) => {
                    assert_eq!(*values, [*off, *on], "{}", row.key);
                }
                (Control::Slider { .. } | Control::Number { .. }, Some(Rule::Range { .. })) => {}
                (Control::Language, Some(Rule::Language)) => {}
                (
                    Control::Language
                    | Control::SwitchOf(..)
                    | Control::Choice(_)
                    | Control::Accent(_)
                    | Control::Slider { .. }
                    | Control::Number { .. },
                    _,
                ) => {
                    panic!("'{}' needs a matching rule in fuze", row.key)
                }
                _ => {}
            }
        }
        for key in rules::keys() {
            assert!(
                rows.iter().any(|row| row.key == key),
                "'{key}' has a rule but no row"
            );
        }
    }
}
