//! Applies the appearance settings to apps that do not read our settings, so every toolkit shows
//! the theme's colors, fonts and icons:
//! - GTK 4 and libadwaita: GSettings and `~/.config/gtk-4.0/fuze.css`, both palettes behind
//!   `prefers-color-scheme`, so a mode switch reaches open apps without reloading anything.
//! - GTK 3: two themes of our own, `fuze` and `fuze-dark` in `~/.local/share/themes`: adw-gtk3
//!   recolored with each palette. GTK 3 never rereads the user's gtk.css, but it reloads its theme
//!   when the `gtk-theme` key flips between the two, at every mode switch.
//! - Qt 5 and 6: qt5ct and qt6ct (ADR 0014) with a Fusion palette, watched by both for live changes.
//! - Ghostty: two themes of ours (`fuze`, `fuze-dark`) it switches between by itself with
//!   the desktop's mode, plus fonts, in `~/.config/ghostty/fuze`, which the user's config only
//!   includes. Running terminals reread it on SIGUSR2.
//! - Everything else that asks fontconfig for `sans-serif` or `monospace` (browsers, Electron,
//!   terminals): the theme's fonts, through `~/.config/fontconfig/conf.d/50-fuze.conf`.
//!
//! Our files are ours alone. The user's `gtk.css` only gains one import; qt5ct.conf and qt6ct.conf
//! hold nothing but what `fuze` writes.

use fuze::theme::qt_color;
use fuze::{i18n::tr, json_f64 as number, json_str as text, tr as trf};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value as Json;

const INTERFACE: &str = "org.gnome.desktop.interface";
// Theme sizes are logical pixels. GTK, Qt and fontconfig count points at 96 per inch (a point is
// 4/3 of a pixel); Ghostty counts them at 72 per inch on every system (a point is a pixel), which
// is why 10 pt there drew far smaller text than 10 pt in GTK.
const POINTS_PER_PIXEL: f64 = 0.75;
const GHOSTTY_POINTS_PER_PIXEL: f64 = 1.0;
// Our GTK theme, and the one it is drawn by (package adw-gtk-theme).
const GTK_THEME: &str = "fuze";
const GTK_BASE_THEME: &str = "adw-gtk3";

/// libadwaita's named colors and the theme token each one takes. GTK 4 reads them as CSS
/// variables (`--window-bg-color`), adw-gtk3 as `@define-color window_bg_color`. A name one of
/// them does not know is ignored by it.
const NAMED_COLORS: &[(&str, &str)] = &[
    ("window_bg_color", "surface"),
    ("window_fg_color", "text"),
    // Same as the window: content views (Files' list) and plain pages (Settings) look alike.
    ("view_bg_color", "surface"),
    ("view_fg_color", "text"),
    ("headerbar_bg_color", "surface"),
    ("headerbar_fg_color", "text"),
    ("headerbar_border_color", "border_inactive"),
    ("headerbar_backdrop_color", "surface"),
    ("headerbar_shade_color", "shade"),
    ("headerbar_darker_shade_color", "shade"),
    ("sidebar_bg_color", "sidebar"),
    ("sidebar_fg_color", "text"),
    ("sidebar_backdrop_color", "sidebar"),
    ("sidebar_border_color", "border_inactive"),
    ("sidebar_shade_color", "shade"),
    ("secondary_sidebar_bg_color", "sidebar"),
    ("secondary_sidebar_fg_color", "text"),
    ("secondary_sidebar_backdrop_color", "sidebar"),
    ("secondary_sidebar_border_color", "border_inactive"),
    ("secondary_sidebar_shade_color", "shade"),
    ("card_bg_color", "card"),
    ("card_fg_color", "text"),
    ("card_shade_color", "shade"),
    ("thumbnail_bg_color", "card"),
    ("thumbnail_fg_color", "text"),
    ("dialog_bg_color", "surface"),
    ("dialog_fg_color", "text"),
    ("popover_bg_color", "popover"),
    ("popover_fg_color", "text"),
    ("popover_shade_color", "shade"),
    ("overview_bg_color", "sidebar"),
    ("overview_fg_color", "text"),
    ("active_toggle_bg_color", "popover"),
    ("active_toggle_fg_color", "text"),
    ("shade_color", "shade"),
    ("scrollbar_outline_color", "shade"),
    ("border_color", "border_inactive"),
    ("borders", "border_inactive"),
    ("accent_color", "accent"),
    ("accent_bg_color", "accent"),
    ("accent_fg_color", "accent_text"),
    ("destructive_color", "destructive"),
    ("destructive_bg_color", "destructive"),
    ("destructive_fg_color", "accent_text"),
    ("success_color", "success"),
    ("success_bg_color", "success"),
    ("success_fg_color", "accent_text"),
    ("warning_color", "warning"),
    ("warning_bg_color", "warning"),
    ("warning_fg_color", "accent_text"),
    ("error_color", "error"),
    ("error_bg_color", "error"),
    ("error_fg_color", "accent_text"),
];

/// Qt's palette roles in the order qt5ct and qt6ct color schemes list them, with the token of
/// each and the one it takes when disabled.
const QT_ROLES: [(&str, &str); 21] = [
    ("text", "text_dim"),                   // WindowText
    ("card", "card"),                       // Button
    ("popover", "popover"),                 // Light
    ("sidebar", "sidebar"),                 // Midlight
    ("border_inactive", "border_inactive"), // Dark
    ("border_inactive", "border_inactive"), // Mid
    ("text", "text_dim"),                   // Text
    ("accent", "accent"),                   // BrightText
    ("text", "text_dim"),                   // ButtonText
    ("surface", "surface"),                 // Base: same gray as the window, as in GTK
    ("surface", "surface"),                 // Window
    ("shadow", "shadow"),                   // Shadow
    ("accent", "border_inactive"),          // Highlight
    ("accent_text", "text_dim"),            // HighlightedText
    ("accent", "text_dim"),                 // Link
    ("text_dim", "text_dim"),               // LinkVisited
    ("card", "card"),                       // AlternateBase
    ("surface", "surface"),                 // NoRole
    ("popover", "popover"),                 // ToolTipBase
    ("text", "text"),                       // ToolTipText
    ("text_dim", "text_dim"),               // PlaceholderText
];

fn token<'a>(palette: &'a Json, name: &str) -> Result<&'a str, String> {
    text(palette, &format!("/{name}"))
}

fn palette<'a>(theme: &'a Json, mode: &str) -> Result<&'a Json, String> {
    theme
        .pointer(&format!("/color/{mode}"))
        .ok_or_else(|| trf!("missing theme palette color.{mode}", mode))
}

fn dark(all: &Json) -> Result<bool, String> {
    match text(all, "/appearance/mode")? {
        "dark" => Ok(true),
        "light" => Ok(false),
        other => Err(trf!(
            "appearance.mode must be dark or light, got '{other}'",
            other
        )),
    }
}

// Interface and code text in points at 96 per inch, to a quarter point: 13 px is 9.75 pt, not 10.
fn points(all: &Json) -> Result<f64, String> {
    Ok(quarter(number(all, "/theme/font/size")? * POINTS_PER_PIXEL))
}

fn mono_points(all: &Json, per_pixel: f64) -> Result<f64, String> {
    Ok(quarter(mono_pixels(all)? * per_pixel))
}

fn mono_pixels(all: &Json) -> Result<f64, String> {
    let size = number(all, "/theme/font/size")?;
    Ok((size * number(all, "/theme/font/mono_scale")?).round())
}

// Animations off is reduced motion, in GTK apps as on the desktop.
fn animated(theme: &Json) -> Result<bool, String> {
    let path = "/animation/enabled";
    theme
        .pointer(path)
        .and_then(Json::as_bool)
        .ok_or_else(|| trf!("missing setting {path}", path))
}

fn quarter(value: f64) -> f64 {
    (value * 4.0).round() / 4.0
}

/// A theme color as GTK 3 and 4 both read it: `#rrggbbaa` is CSS 4, GTK 3 only knows `rgba()`.
pub(super) fn css_color(hex: &str) -> Result<String, String> {
    let [r, g, b, a] = fuze::contrast::parse(hex)
        .ok_or_else(|| trf!("not a theme color: {hex}", hex))?
        .bytes();
    if hex.len() == 7 {
        return Ok(hex.to_owned());
    }
    Ok(format!("rgba({r}, {g}, {b}, {:.3})", f64::from(a) / 255.0))
}

/// The GSettings keys and values that match the exported settings, in `org.gnome.desktop.interface`.
pub fn gsettings(all: &Json) -> Result<Vec<(&'static str, String)>, String> {
    let dark = dark(all)?;
    let points = points(all)?;
    Ok(vec![
        (
            "color-scheme",
            if dark { "prefer-dark" } else { "prefer-light" }.to_owned(),
        ),
        ("gtk-theme", gtk_theme(if dark { "dark" } else { "light" })),
        ("accent-color", text(all, "/theme/gnome/accent")?.to_owned()),
        (
            "font-name",
            format!("{} {points}", text(all, "/theme/font/ui")?),
        ),
        (
            "monospace-font-name",
            format!(
                "{} {}",
                text(all, "/theme/font/mono")?,
                mono_points(all, POINTS_PER_PIXEL)?
            ),
        ),
        ("cursor-theme", text(all, "/theme/cursor/name")?.to_owned()),
        (
            "cursor-size",
            number(all, "/theme/cursor/size")?.to_string(),
        ),
        ("icon-theme", text(all, "/theme/icons/name")?.to_owned()),
        // The clock of every GTK app (Files' dates), as the bar's.
        ("clock-format", text(all, "/datetime/clock")?.to_owned()),
        ("enable-animations", animated(&all["theme"])?.to_string()),
    ])
}

const IMPORT: &str = "@import url(\"fuze.css\");";
const HEADER: &str =
    "/* Written by `fuze appearance` from the active theme. Edits are overwritten. */\n";

fn declarations(palette: &Json, line: impl Fn(&str, String) -> String) -> Result<String, String> {
    NAMED_COLORS
        .iter()
        .map(|(name, source)| Ok(line(name, css_color(token(palette, source)?)?)))
        .collect()
}

/// The GTK 4 stylesheet: every named color of both palettes, the window radius, and fixes for
/// what libadwaita draws assuming a colored accent. `theme` is the theme domain, both palettes.
pub fn gtk4_stylesheet(theme: &Json) -> Result<String, String> {
    let mut css = String::from(HEADER);
    let radius = number(theme, "/window/radius")?;
    // The theme's radius scale, for our own stylesheets (Settings): var(--fuze-radius-small).
    let mut scale = String::new();
    for size in ["small", "medium", "large"] {
        let value = number(theme, &format!("/radius/{size}"))?;
        scale.push_str(&format!(" --fuze-radius-{size}: {value}px;"));
    }
    css.push_str(&format!(
        ":root {{ --window-radius: {radius}px;{scale} }}\n"
    ));
    for mode in ["dark", "light"] {
        let palette = palette(theme, mode)?;
        // Variables for libadwaita's widgets, named colors for apps' own stylesheets.
        let variables = declarations(palette, |name, value| {
            format!("    --{}: {value};\n", name.replace('_', "-"))
        })?;
        let defines = declarations(palette, |name, value| {
            format!("  @define-color {name} {value};\n")
        })?;
        css.push_str(&format!(
            "@media (prefers-color-scheme: {mode}) {{\n{defines}  :root {{\n{variables}  }}\n}}\n"
        ));
    }
    css.push_str("button.fuze-toggle { padding: 0; min-width: 0; min-height: 0; border: none; background: none; box-shadow: none; }\nbutton.fuze-toggle:checked { background-color: var(--accent-bg-color); color: var(--accent-fg-color); }\n");
    css.push_str("switch:checked > slider { background-color: var(--accent-fg-color); }\n");
    css.push_str(&sliders(theme)?);
    // Windows keep square corners: Hyprland rounds them. Rounded here, their corner pixels are
    // transparent, and while a window resizes Hyprland stretches its edge pixels over the part
    // the new buffer does not cover yet: the transparent corner became a block of wallpaper in
    // the far corner of the window (measured in Settings, going out of full screen).
    css.push_str("window.csd { border-radius: 0; }\n");
    css.push_str(&crate::windows::stylesheet(theme, None)?);
    Ok(css)
}

/// Windows of GTK 4 apps let the desktop show through, blurred by the compositor (ADR 0019),
/// text and controls kept solid. Only the window itself paints the glass, the surface color at
/// `translucency.apps`; every pane on it (views, bars, the window color apps use for their own
/// pages) is clear, or two panes would stack two veils: Files paints its whole content as a view,
/// Settings as the window, and they must look alike. A sidebar stays a shade apart (the text color
/// at `translucency.sidebar`). Cards, popovers and dialogs stay opaque.
pub fn translucent_stylesheet(theme: &Json) -> Result<String, String> {
    let opacity = number(theme, "/translucency/apps")?;
    let shade = number(theme, "/translucency/sidebar")?;
    let mut css = String::new();
    for mode in ["dark", "light"] {
        let palette = palette(theme, mode)?;
        let with_alpha = |name: &str, alpha: f64| -> Result<String, String> {
            let hex = token(palette, name)?;
            let [r, g, b, _] = fuze::contrast::parse(hex)
                .ok_or_else(|| trf!("not a theme color: {hex}", hex))?
                .bytes();
            Ok(format!("rgba({r}, {g}, {b}, {alpha})"))
        };
        let window = with_alpha("surface", opacity)?;
        let sidebar = with_alpha("sidebar", shade)?;
        // A dialog inside a window (libadwaita's sheets) paints the window color, now clear:
        // it gets the surface back, opaque, or it reads as a ghost over the page.
        let sheet = with_alpha("surface", 1.0)?;
        css.push_str(&format!(
            "@media (prefers-color-scheme: {mode}) {{\n  window {{ background-color: {window}; }}\n  \
             floating-sheet > sheet, bottom-sheet > sheet {{ background-color: {sheet}; }}\n  :root {{\n    \
             --window-bg-color: transparent;\n    \
             --view-bg-color: transparent;\n    \
             --headerbar-bg-color: transparent;\n    \
             --headerbar-backdrop-color: transparent;\n    \
             --sidebar-bg-color: {sidebar};\n    \
             --sidebar-backdrop-color: {sidebar};\n    \
             --secondary-sidebar-bg-color: {sidebar};\n    \
             --secondary-sidebar-backdrop-color: {sidebar};\n  }}\n}}\n"
        ));
    }
    Ok(css)
}

fn translucent(all: &Json) -> bool {
    all.pointer("/appearance/translucent")
        .and_then(Json::as_bool)
        .unwrap_or(false)
}

/// Every GTK slider as the island's: a track with no knob, filled to the level, thicker while
/// hovered or dragged (theme.slider), the change as long as the island's fade, at once with reduced
/// motion. Thicker by a transform, drawn over the same box: grown by min-height, the track resized
/// its row a whole pixel at a time and the row shook under the pointer.
fn sliders(theme: &Json) -> Result<String, String> {
    let height = number(theme, "/slider/height")?;
    let grow = number(theme, "/slider/grow")?;
    let fade = if animated(theme)? {
        number(theme, "/animation/fade")? * number(theme, "/animation/pace")?
    } else {
        0.0
    };
    let track = number(theme, "/slider/track")? * 100.0;
    Ok(format!(
        "scale > trough {{ border-radius: 999px; background-color: color-mix(in srgb, currentColor {track}%, transparent); \
transition: transform {fade}ms ease-out; }}\n\
scale.horizontal > trough {{ min-height: {height}px; }}\n\
scale.vertical > trough {{ min-width: {height}px; }}\n\
scale.horizontal:hover > trough, scale.horizontal > trough:active {{ transform: scaleY({grow}); }}\n\
scale.vertical:hover > trough, scale.vertical > trough:active {{ transform: scaleX({grow}); }}\n\
scale > trough > highlight {{ border-radius: 999px; background-color: var(--accent-bg-color); min-height: 0; min-width: 0; }}\n\
scale > trough > slider {{ min-width: 0; min-height: 0; margin: 0; padding: 0; border: none; background: none; \
box-shadow: none; outline: none; }}\n"
    ))
}

fn gtk_theme(mode: &str) -> String {
    match mode {
        "dark" => format!("{GTK_THEME}-dark"),
        _ => GTK_THEME.to_owned(),
    }
}

/// A view inside a GTK 3 sidebar paints the view color over it: the places of Files (Nemo) are a
/// tree view in a `.sidebar` box. Rows not selected take the sidebar color.
const GTK3_SIDEBAR_VIEW: &str =
    ".sidebar .view:not(:selected) { background-color: @sidebar_bg_color; }\n";

/// The GTK 3 stylesheet of our theme for one mode: adw-gtk3 (its stylesheet at `base`) with the
/// named colors of that palette on top.
pub fn gtk3_stylesheet(theme: &Json, mode: &str, base: &Path) -> Result<String, String> {
    let palette = palette(theme, mode)?;
    let defines = declarations(palette, |name, value| {
        format!("@define-color {name} {value};\n")
    })?;
    Ok(format!(
        "{HEADER}@import url(\"file://{}\");\n{defines}{GTK3_SIDEBAR_VIEW}{}",
        base.display(),
        crate::windows::stylesheet(theme, Some(mode))?
    ))
}

// adw-gtk3's stylesheet for a mode and toolkit version, where XDG_DATA_DIRS puts it.
fn base_stylesheet(mode: &str, gtk: &str) -> Result<PathBuf, String> {
    let name = match mode {
        "dark" => format!("{GTK_BASE_THEME}-dark"),
        _ => GTK_BASE_THEME.to_owned(),
    };
    let dirs =
        std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    dirs.split(':')
        .filter(|dir| !dir.is_empty())
        .map(|dir| {
            Path::new(dir)
                .join("themes")
                .join(&name)
                .join(gtk)
                .join("gtk.css")
        })
        .find(|path| path.is_file())
        .ok_or_else(|| trf!("Missing theme {name} (adw-gtk-theme)", name))
}

/// qt5ct.conf and qt6ct.conf: Fusion drawn with our palette (at `colors`), fonts and icons.
pub fn qt_config(all: &Json, colors: &Path) -> Result<String, String> {
    let points = points(all)?;
    Ok(format!(
        "# Written by `fuze appearance` from the active theme. Edits are overwritten.\n\
         [Appearance]\n\
         color_scheme_path={}\n\
         custom_palette=true\n\
         icon_theme={}\n\
         standard_dialogs=xdgdesktopportal\n\
         style=Fusion\n\
         \n\
         [Fonts]\n\
         fixed=\"{},{}\"\n\
         general=\"{},{points}\"\n",
        colors.display(),
        text(all, "/theme/icons/name")?,
        text(all, "/theme/font/mono")?,
        mono_points(all, POINTS_PER_PIXEL)?,
        text(all, "/theme/font/ui")?,
    ))
}

const GHOSTTY_INCLUDE: &str = "config-file = ?fuze";

/// A Ghostty theme for one palette: window, text, cursor, selection and the 16 terminal colors.
pub fn ghostty_theme(palette: &Json) -> Result<String, String> {
    let color = |name: &str| token(palette, name).map(|hex| hex[..7].to_owned());
    let mut theme = format!(
        "# Written by `fuze appearance` from the active theme. Edits are overwritten.\n\
         background = {}\nforeground = {}\ncursor-color = {}\ncursor-text = {}\n\
         selection-background = {}\nselection-foreground = {}\n",
        color("surface")?,
        color("text")?,
        color("accent")?,
        color("accent_text")?,
        color("accent")?,
        color("accent_text")?,
    );
    // Terminal colors 0 to 15: the theme's ansi_0 to ansi_15.
    for index in 0..16 {
        theme.push_str(&format!(
            "palette = {index}={}\n",
            color(&format!("ansi_{index}"))?
        ));
    }
    Ok(theme)
}

/// What Ghostty's config includes: the theme of each mode, and the theme's monospace font.
pub fn ghostty_config(all: &Json) -> Result<String, String> {
    Ok(format!(
        "# Written by `fuze appearance` from the active theme. Edits are overwritten.\n\
         theme = light:{},dark:{}\nfont-family = {}\nfont-size = {}\n\
         # Ligatures off: -> and != stay the characters typed.\n\
         font-feature = -calt\nfont-feature = -liga\n\
         adjust-cell-height = {}%\n\
         window-padding-x = {}\nwindow-padding-y = {}\n\
         window-padding-balance = true\nwindow-padding-color = extend-always\n\
         # Translucent, Ghostty paints no background at all: it is a GTK window, so the glass\n\
         # of the GTK stylesheet is already under it, the same as Files and Settings. Its own\n\
         # background on top doubled the veil (0.96 for 0.8, measured).\n\
         background-opacity = {}\n\
         alpha-blending = native\n\
         window-decoration = auto\n\
         cursor-style = block\ncursor-style-blink = false\n\
         # Tiling resizes windows all the time: no size label each time.\n\
         resize-overlay = never\n\
         mouse-hide-while-typing = true\n\
         # Copy and paste as on Windows; Ctrl+C still interrupts when nothing is selected.\n\
         keybind = performable:ctrl+c=copy_to_clipboard\nkeybind = performable:ctrl+v=paste_from_clipboard\n\
         # Over SSH, a server that does not know Ghostty still gets a terminal it understands.\n\
         shell-integration-features = cursor,no-sudo,title,path,ssh-env,ssh-terminfo\n\
         # The desktop's icons, for the prompt (ADR 0019).\n\
         font-codepoint-map = U+{:X}-U+{:X}={}\n\
         # fish in the terminal only: the login shell stays bash, for scripts, SSH and agents.\n\
         command = fish\n\
         # The theme changes by itself: no toast in every terminal each time.\n\
         app-notifications = no-config-reload\n",
        gtk_theme("light"),
        gtk_theme("dark"),
        text(all, "/theme/font/mono")?,
        mono_points(all, GHOSTTY_POINTS_PER_PIXEL)?,
        (number(all, "/theme/terminal/line_height")? * 100.0).round(),
        number(all, "/theme/terminal/padding_x")?,
        number(all, "/theme/terminal/padding_y")?,
        if translucent(all) { 0.0 } else { 1.0 },
        crate::icon_font::FIRST,
        crate::icon_font::FIRST + 0xFF,
        crate::icon_font::FAMILY,
    ))
}

/// The user's Ghostty config with our include added, or `None` when it is already there.
pub fn with_ghostty_include(user: &str) -> Option<String> {
    if user.lines().any(|line| line.trim() == GHOSTTY_INCLUDE) {
        return None;
    }
    let separator = if user.is_empty() || user.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    Some(format!("{user}{separator}{GHOSTTY_INCLUDE}\n"))
}

fn write_ghostty(config: &Path, all: &Json, theme: &Json) -> Result<(), String> {
    let dir = config.join("ghostty");
    let mut files = Vec::new();
    for mode in ["dark", "light"] {
        let palette = palette(theme, mode)?;
        files.push((
            dir.join("themes").join(gtk_theme(mode)),
            ghostty_theme(palette)?,
        ));
    }
    files.push((dir.join("fuze"), ghostty_config(all)?));
    let user = std::fs::read_to_string(dir.join("config.ghostty")).unwrap_or_default();
    if let Some(updated) = with_ghostty_include(&user) {
        files.push((dir.join("config.ghostty"), updated));
    }
    // Only what changed: a mode switch changes none of it (Ghostty picks the theme itself).
    let mut changed = false;
    for (path, text) in files {
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            write(&path, &text)?;
            changed = true;
        }
    }
    // Ghostty rereads its config on SIGUSR2. None running is not an error.
    if changed {
        let _ = Command::new("pkill")
            .args(["-USR2", "-x", "ghostty"])
            .status();
    }
    Ok(())
}

/// The fontconfig rule that makes the generic families the theme's fonts, each followed by the
/// theme's symbols then emoji: fontconfig takes the first that draws the character, and a symbol
/// that is text by default must not reach the emoji font.
pub fn fontconfig(all: &Json) -> Result<String, String> {
    let symbols = text(all, "/theme/font/symbols")?;
    let emoji = text(all, "/theme/font/emoji")?;
    let alias = |generic: &str, families: &[&str]| {
        let families: String = families
            .iter()
            .map(|family| format!("<family>{family}</family>"))
            .collect();
        format!(
            "  <alias binding=\"same\">\n    <family>{generic}</family>\n    <prefer>{families}</prefer>\n  </alias>\n"
        )
    };
    Ok(format!(
        "<?xml version=\"1.0\"?>\n<!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\">\n\
         <!-- Written by `fuze appearance` from the active theme. Edits are overwritten. -->\n\
         <fontconfig>\n{}{}{}</fontconfig>\n",
        alias(
            "sans-serif",
            &[text(all, "/theme/font/ui")?, symbols, emoji]
        ),
        alias(
            "monospace",
            &[text(all, "/theme/font/mono")?, symbols, emoji]
        ),
        alias("emoji", &[emoji]),
    ))
}

/// The qt5ct and qt6ct color scheme of the active palette.
pub fn qt_colors(all: &Json) -> Result<String, String> {
    let palette = all
        .pointer("/theme/color")
        .ok_or(tr("missing theme colors"))?;
    let row = |disabled: bool| -> Result<String, String> {
        let colors = QT_ROLES
            .iter()
            .map(|(normal, off)| qt_color(token(palette, if disabled { off } else { normal })?))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(colors.join(", "))
    };
    let active = row(false)?;
    Ok(format!(
        "[ColorScheme]\nactive_colors={active}\ninactive_colors={active}\ndisabled_colors={}\n",
        row(true)?
    ))
}

/// The user's gtk.css with our import added on top, or `None` when it is already there.
pub fn with_import(user_css: &str) -> Option<String> {
    if user_css.lines().any(|line| line.trim() == IMPORT) {
        return None;
    }
    Some(format!("{IMPORT}\n{user_css}"))
}

// Through a rename: qt5ct and qt6ct watch their folder, and a running app must never read half a file.
fn write(path: &Path, text: &str) -> Result<(), String> {
    fuze::write_atomic(path, text.as_bytes(), false)
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn write_gtk(dir: &Path, css: &str) -> Result<(), String> {
    write(&dir.join("fuze.css"), css)?;
    let user = std::fs::read_to_string(dir.join("gtk.css")).unwrap_or_default();
    match with_import(&user) {
        Some(updated) => write(&dir.join("gtk.css"), &updated),
        None => Ok(()),
    }
}

/// Writes every file and the GSettings values. Fails on the first thing refused. `all` is the
/// exported settings (active palette), `theme` the theme domain with both palettes.
pub fn apply(all: &Json, theme: &Json) -> Result<(), String> {
    let config = fuze::xdg_dir("XDG_CONFIG_HOME", ".config");
    let mut gtk4 = gtk4_stylesheet(theme)?;
    if translucent(all) {
        gtk4.push_str(&translucent_stylesheet(theme)?);
    }
    write_gtk(&config.join("gtk-4.0"), &gtk4)?;
    for mode in ["dark", "light"] {
        let dir = fuze::xdg_dir("XDG_DATA_HOME", ".local/share")
            .join("themes")
            .join(gtk_theme(mode));
        for (name, svg) in crate::windows::drawings(theme, mode)? {
            write(&dir.join(format!("gtk-3.0/window-{name}.svg")), &svg)?;
        }
        let gtk3 = gtk3_stylesheet(theme, mode, &base_stylesheet(mode, "gtk-3.0")?)?;
        write(&dir.join("gtk-3.0/gtk.css"), &gtk3)?;
        // Plain GTK 4 apps also need the named theme under our gtk-4.0 stylesheet.
        let gtk4 = format!(
            "{HEADER}@import url(\"file://{}\");\n",
            base_stylesheet(mode, "gtk-4.0")?.display()
        );
        write(&dir.join("gtk-4.0/gtk.css"), &gtk4)?;
    }
    write(
        &config.join("fontconfig/conf.d/50-fuze.conf"),
        &fontconfig(all)?,
    )?;
    write_ghostty(&config, all, theme)?;
    for qt in ["qt5ct", "qt6ct"] {
        let colors = config.join(qt).join("colors/fuze.conf");
        write(&colors, &qt_colors(all)?)?;
        write(
            &config.join(qt).join(format!("{qt}.conf")),
            &qt_config(all, &colors)?,
        )?;
    }
    // Every fish that greeted with the Fuze head repaints it in the new mode's color: they all
    // see this universal variable change (ADR 0019). No fish, nothing to tell.
    let _ = Command::new("fish")
        .args([
            "-c",
            &format!("set -U __fuze_mode {}", text(all, "/appearance/mode")?),
        ])
        .status();
    crate::windows::apply(all)?;
    // Last: GTK 3 reloads its theme when the theme name changes, so it must be written by then.
    for (key, value) in gsettings(all)? {
        let status = Command::new("gsettings")
            .args(["set", INTERFACE, key, &value])
            .status()
            .map_err(|error| format!("gsettings: {error}"))?;
        if !status.success() {
            return Err(trf!("gsettings refused {key} = {value}", key, value));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn palette(base: &str) -> Json {
        let names = NAMED_COLORS.iter().map(|(_, token)| *token);
        let roles = QT_ROLES.iter().flat_map(|(on, off)| [*on, *off]);
        let mut palette = serde_json::Map::new();
        for name in names.chain(roles).chain(["control_outline"]) {
            palette.insert(name.to_owned(), json!(base));
        }
        palette.insert("surface".into(), json!("#1a1a1a"));
        palette.insert("sidebar".into(), json!("#242424"));
        for index in 0..16 {
            palette.insert(format!("ansi_{index}"), json!(base));
        }
        palette.insert("view".into(), json!("#ff00ff"));
        palette.insert("shade".into(), json!("#00000040"));
        Json::Object(palette)
    }

    fn settings(mode: &str) -> Json {
        json!({
            "appearance": { "mode": mode, "accent": "slate", "translucent": true },
            "datetime": { "clock": "24h" },
            "theme": {
                "font": { "ui": "Inter", "mono": "JetBrains Mono", "symbols": "Noto Sans Symbols 2", "emoji": "Noto Color Emoji", "size": 13, "mono_scale": 1.154 },
                "cursor": { "name": "Adwaita", "size": 24 },
                "icons": { "name": "Fuze" },
                "gnome": { "accent": "slate" },
                "window": { "radius": 14 },
                "terminal": { "padding_x": 16, "padding_y": 12, "line_height": 0.08 },
                "animation": { "enabled": true },
                "translucency": { "apps": 0.8, "sidebar": 1.0 },
                "color": palette("#dcdcdc"),
            }
        })
    }

    fn theme() -> Json {
        json!({
            "window": { "radius": 14, "titlebar_button_size": 14, "titlebar_button_gap": 9, "titlebar_padding": 12, "headerbar_padding": 6, "control_icon_size": 6, "control_stroke": 1, "control_outline_width": 0.5, "control_style": "monochrome", "decoration": "macos" },
            "translucency": { "apps": 0.8, "sidebar": 1.0 },
            "radius": { "small": 8, "medium": 10, "large": 14 },
            "slider": { "height": 6, "grow": 1.5, "track": 0.15 },
            "animation": { "enabled": true, "fade": 160, "pace": 1.0 },
            "color": { "dark": palette("#dcdcdc"), "light": palette("#2a2a2a") },
        })
    }

    #[test]
    fn dark_mode_maps_to_libadwaita_and_adw_gtk3() {
        let values = gsettings(&settings("dark")).unwrap();
        assert!(values.contains(&("color-scheme", "prefer-dark".into())));
        assert!(values.contains(&("gtk-theme", "fuze-dark".into())));
        let light = gsettings(&settings("light")).unwrap();
        assert!(light.contains(&("color-scheme", "prefer-light".into())));
        assert!(light.contains(&("gtk-theme", "fuze".into())));
    }

    #[test]
    fn fonts_convert_pixels_to_points() {
        let values = gsettings(&settings("dark")).unwrap();
        assert!(values.contains(&("font-name", "Inter 9.75".into())));
        assert!(values.contains(&("monospace-font-name", "JetBrains Mono 11.25".into())));
        assert!(values.contains(&("cursor-size", "24".into())));
    }

    // Files paints its list with the view color, Settings its pages with the window color: the
    // two must be the same token or the apps show two grays side by side.
    #[test]
    fn windows_and_views_share_one_gray_in_every_toolkit() {
        let source = |name: &str| NAMED_COLORS.iter().find(|(n, _)| *n == name).unwrap().1;
        for pair in [
            ("view_bg_color", "window_bg_color"),
            ("headerbar_bg_color", "window_bg_color"),
            ("dialog_bg_color", "window_bg_color"),
        ] {
            assert_eq!(source(pair.0), source(pair.1), "{pair:?}");
        }
        let css = gtk4_stylesheet(&theme()).unwrap();
        assert!(css.contains("--view-bg-color: #1a1a1a;"));
        assert!(css.contains("--window-bg-color: #1a1a1a;"));
        let base = Path::new("/usr/share/themes/adw-gtk3-dark/gtk-3.0/gtk.css");
        let gtk3 = gtk3_stylesheet(&theme(), "dark", base).unwrap();
        assert!(
            gtk3.contains(
                "@import url(\"file:///usr/share/themes/adw-gtk3-dark/gtk-3.0/gtk.css\");"
            )
        );
        assert!(gtk3.contains("@define-color view_bg_color #1a1a1a;"));
        assert!(
            gtk3.contains(".sidebar .view:not(:selected) { background-color: @sidebar_bg_color; }")
        );
        // Qt's Base (views) and Window roles, 10th and 11th.
        let qt = qt_colors(&settings("dark")).unwrap();
        let active: Vec<&str> = qt
            .lines()
            .nth(1)
            .unwrap()
            .trim_start_matches("active_colors=")
            .split(", ")
            .collect();
        assert_eq!(active.len(), 21);
        assert_eq!((active[9], active[10]), ("#ff1a1a1a", "#ff1a1a1a"));
    }

    /// A transition on a size moves the layout a whole pixel per frame: what grows shakes, and
    /// so do its neighbours. Growth goes through `transform`, drawn without a new layout.
    #[test]
    fn no_transition_resizes_the_layout() {
        let mut css = gtk4_stylesheet(&theme()).unwrap();
        css.push_str(&translucent_stylesheet(&theme()).unwrap());
        for rule in css.split("transition:").skip(1) {
            let properties = rule.split([';', '}']).next().unwrap();
            for layout in [
                "width",
                "height",
                "margin",
                "padding",
                "border-width",
                "font-size",
            ] {
                assert!(
                    !properties.contains(layout),
                    "transition on {layout}: {properties}"
                );
            }
        }
    }

    #[test]
    fn animations_off_reach_gtk_apps_and_sliders() {
        let mut all = settings("dark");
        let on = gsettings(&all).unwrap();
        all["theme"]["animation"]["enabled"] = json!(false);
        let off = gsettings(&all).unwrap();
        assert!(on.contains(&("enable-animations", "true".into())));
        assert!(off.contains(&("enable-animations", "false".into())));
        let mut theme = theme();
        theme["animation"]["enabled"] = json!(false);
        let css = gtk4_stylesheet(&theme).unwrap();
        assert!(css.contains("transition: transform 0ms"));
    }

    #[test]
    fn gtk4_holds_both_palettes_for_live_switching() {
        let css = gtk4_stylesheet(&theme()).unwrap();
        assert!(css.contains("@media (prefers-color-scheme: dark)"));
        assert!(css.contains("@media (prefers-color-scheme: light)"));
        assert!(css.contains("--window-fg-color: #dcdcdc;"));
        assert!(css.contains("--window-fg-color: #2a2a2a;"));
        assert!(css.contains("--window-radius: 14px;"));
        assert!(css.contains("--fuze-radius-small: 8px;"));
        assert!(css.contains("window.csd { border-radius: 0; }"));
        // Sliders: the theme's track, no knob, thicker while held.
        assert!(css.contains("scale.horizontal > trough { min-height: 6px; }"));
        assert!(css.contains("scale.horizontal:hover > trough, scale.horizontal > trough:active { transform: scaleY(1.5); }"));
        assert!(css.contains("background-size: 14px 14px;"));
        assert!(css.contains("-gtk-icon-size: 0; -gtk-icon-source: none;"));
        assert!(css.contains("--fuze-radius-large: 14px;"));
        assert!(css.contains("  @define-color accent_bg_color #dcdcdc;"));
        // Every libadwaita color is set; none is left to Adwaita's tinted grays.
        for (name, _) in NAMED_COLORS {
            assert_eq!(
                css.matches(&format!("--{}:", name.replace('_', "-")))
                    .count(),
                2,
                "{name}"
            );
        }
    }

    #[test]
    fn translucent_colors_are_written_for_gtk3_and_qt() {
        assert_eq!(css_color("#00000040").unwrap(), "rgba(0, 0, 0, 0.251)");
        assert_eq!(css_color("#1a1a1a").unwrap(), "#1a1a1a");
        assert_eq!(qt_color("#00000040").unwrap(), "#40000000");
        assert!(css_color("#12").is_err());
    }

    #[test]
    fn qt_takes_fonts_icons_and_the_palette_file() {
        let conf = qt_config(&settings("dark"), Path::new("/c/qt6ct/colors/fuze.conf")).unwrap();
        assert!(conf.contains("color_scheme_path=/c/qt6ct/colors/fuze.conf\n"));
        assert!(conf.contains("custom_palette=true\n"));
        assert!(conf.contains("style=Fusion\n"));
        assert!(conf.contains("icon_theme=Fuze\n"));
        assert!(conf.contains("general=\"Inter,9.75\"\n"));
        assert!(conf.contains("fixed=\"JetBrains Mono,11.25\"\n"));
    }

    #[test]
    fn ghostty_takes_both_palettes_fonts_and_one_include() {
        let theme = ghostty_theme(&palette("#dcdcdc")).unwrap();
        assert!(theme.contains("background = #1a1a1a\n"));
        assert!(theme.contains("foreground = #dcdcdc\n"));
        assert_eq!(theme.matches("palette = ").count(), 16);
        assert!(theme.contains("palette = 15=#dcdcdc\n"));
        // A translucent token keeps its color: Ghostty takes #rrggbb only.
        let mut shaded = palette("#dcdcdc");
        shaded["accent"] = json!("#ffffff80");
        assert!(
            ghostty_theme(&shaded)
                .unwrap()
                .contains("cursor-color = #ffffff\n")
        );
        let config = ghostty_config(&settings("dark")).unwrap();
        assert!(config.contains("theme = light:fuze,dark:fuze-dark\n"));
        assert!(config.contains("font-family = JetBrains Mono\n"));
        assert!(config.contains("font-size = 15\n"));
        assert!(config.contains("adjust-cell-height = 8%\n"));
        assert!(config.contains("window-padding-x = 16\n"));
        assert!(config.contains("command = fish\n"));
        assert!(config.contains("background-opacity = 0\n"));
        assert!(config.contains("alpha-blending = native\n"));
        assert!(config.contains("font-codepoint-map = U+10F000-U+10F0FF=Fuze Icons\n"));
        assert!(config.contains("app-notifications = no-config-reload\n"));
        let added = with_ghostty_include("font-size = 14").unwrap();
        assert_eq!(added, "font-size = 14\nconfig-file = ?fuze\n");
        assert_eq!(with_ghostty_include(&added), None);
        assert_eq!(with_ghostty_include("").unwrap(), "config-file = ?fuze\n");
    }

    #[test]
    fn translucent_windows_clear_their_views_and_keep_their_text() {
        let css = translucent_stylesheet(&theme()).unwrap();
        assert!(css.contains("window { background-color: rgba(26, 26, 26, 0.8); }"));
        assert!(css.contains("floating-sheet > sheet, bottom-sheet > sheet { background-color: rgba(26, 26, 26, 1); }"));
        assert!(css.contains("--window-bg-color: transparent;"));
        assert!(css.contains("--view-bg-color: transparent;"));
        assert!(css.contains("--sidebar-bg-color: rgba(36, 36, 36, 1);"));
        assert!(!css.contains("--card-bg-color"));
        // Off, the terminal's background is opaque too.
        let mut all = settings("dark");
        assert!(
            ghostty_config(&all)
                .unwrap()
                .contains("background-opacity = 0\n")
        );
        all["appearance"]["translucent"] = json!(false);
        assert!(
            ghostty_config(&all)
                .unwrap()
                .contains("background-opacity = 1\n")
        );
    }

    #[test]
    fn generic_font_families_are_the_theme_fonts() {
        let rule = fontconfig(&settings("dark")).unwrap();
        assert!(rule.contains("<family>sans-serif</family>\n    <prefer><family>Inter</family><family>Noto Sans Symbols 2</family><family>Noto Color Emoji</family>"));
        assert!(
            rule.contains("<family>emoji</family>\n    <prefer><family>Noto Color Emoji</family>")
        );
        assert!(
            rule.contains(
                "<family>monospace</family>\n    <prefer><family>JetBrains Mono</family>"
            )
        );
    }

    #[test]
    fn import_is_added_once_and_keeps_the_user_css() {
        let added = with_import("window { padding: 1px; }\n").unwrap();
        assert!(added.starts_with(IMPORT));
        assert!(added.ends_with("window { padding: 1px; }\n"));
        assert_eq!(with_import(&added), None);
    }

    #[test]
    fn rejects_unknown_mode_and_missing_tokens() {
        assert!(gsettings(&settings("sepia")).is_err());
        assert!(gsettings(&json!({ "appearance": { "mode": "dark" } })).is_err());
        let mut missing = theme();
        missing["color"]["dark"]
            .as_object_mut()
            .unwrap()
            .remove("sidebar");
        assert!(gtk3_stylesheet(&missing, "dark", Path::new("/x")).is_err());
        assert!(gtk4_stylesheet(&json!({ "window": { "radius": 1 }, "color": {} })).is_err());
        assert!(gtk4_stylesheet(&json!({ "window": { "radius": 1 } })).is_err());
    }
}
