use super::{Control, Row, row, slider};

pub(crate) const ROWS: &[Row] = &[
    row(
        "theme.window.decoration",
        "Window style",
        "Some apps need reopening",
        Control::Choice(&[
            ("hyprland", "Hyprland"),
            ("macos", "macOS"),
            ("windows11", "Windows 11"),
        ]),
    ),
    row(
        "theme.window.control_style",
        "macOS button colors",
        "",
        Control::Choice(&[("monochrome", "Monochrome"), ("colored", "Colored")]),
    ),
    row(
        "theme.window.radius",
        "Corner rounding",
        "0 for square corners",
        slider(1.0),
    ),
    row(
        "hyprland.decoration.rounding_power",
        "Corner shape",
        "2 is a quarter circle, 4 the smooth continuous corner of a Mac",
        slider(0.1),
    ),
    row(
        "theme.window.border",
        "Outline",
        "Thickness of the line around windows. The focused one is brighter",
        slider(1.0),
    ),
];
