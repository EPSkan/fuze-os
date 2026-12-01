//! Which scales a screen's mode can take, and reading the modes Hyprland lists.

use fuze::tr as trf;

/// Scales offered, in 1/120 steps as Hyprland counts them: 1, 1.25, 1.33, 1.5, 1.6, 1.67, 1.75, 2,
/// 2.25, 2.5, 3.
const SCALE_STEPS: [u32; 11] = [120, 150, 160, 180, 192, 200, 210, 240, 270, 300, 360];

/// Usual scales and the readable fallback, when they give a whole-pixel logical size.
pub fn valid_scales(width: u32, height: u32) -> Vec<f64> {
    let fallback = (f64::from(width.min(height)) * 120.0 / FALLBACK_SHORT_EDGE).round() as u32;
    let mut steps = SCALE_STEPS.to_vec();
    if fallback > *SCALE_STEPS.last().unwrap() {
        steps.push(fallback);
    }
    steps
        .iter()
        .filter(|&&step| {
            (u64::from(width) * 120).is_multiple_of(u64::from(step))
                && (u64::from(height) * 120).is_multiple_of(u64::from(step))
        })
        .map(|&step| f64::from(step) / 120.0)
        .collect()
}

/// Logical pixels per inch a screen aims for at its scale: the Mac's (1440p at 27", a Retina
/// screen at 2x). A laptop is seen closer, so a little denser.
const DESKTOP_PPI: f64 = 110.0;
const LAPTOP_PPI: f64 = 125.0;
const FALLBACK_SHORT_EDGE: f64 = 1080.0;
const MIN_PPI: f64 = 40.0;
const MAX_PPI: f64 = 500.0;
/// A short side this long (a 45" 16:9 panel) is a TV or a projector, seen from across the room.
const FAR_SHORT_SIDE_MM: f64 = 560.0;

/// The scale that gives this screen the desktop's usual size, from its pixels and the size its
/// EDID reports in millimetres: the whole-pixel scale nearest its density over the target, never
/// under 1. A size that cannot be this screen's (none, centimetres of an aspect ratio, a shape
/// other than the pixels') uses a readable 1080-pixel logical short edge, and so does a TV or a
/// projector, whose density says nothing of the distance it is read from. Missing dimensions
/// cannot tell a portable panel from a large desktop screen; readability takes priority.
pub fn density_scale(width: u32, height: u32, width_mm: u32, height_mm: u32, laptop: bool) -> f64 {
    let (w, h) = (f64::from(width), f64::from(height));
    let (wm, hm) = (f64::from(width_mm), f64::from(height_mm));
    let ppi = w * 25.4 / wm;
    let trusted = (50.0..FAR_SHORT_SIDE_MM).contains(&wm.min(hm))
        && (MIN_PPI..=MAX_PPI).contains(&ppi)
        && ((w / h) / (wm / hm) - 1.0).abs() <= 0.1;
    let wanted = if trusted {
        ppi / if laptop { LAPTOP_PPI } else { DESKTOP_PPI }
    } else {
        w.min(h) / FALLBACK_SHORT_EDGE
    };
    valid_scales(width, height)
        .into_iter()
        .min_by(|a, b| (a - wanted).abs().total_cmp(&(b - wanted).abs()))
        .unwrap_or(1.0)
}

/// `fuze displays density`: the scale for `<width>x<height>` pixels and millimetres.
pub fn density(pixels: &str, millimetres: &str, laptop: bool) -> Result<f64, String> {
    let size = |text: &str| mode_size(text).ok_or(trf!("'{text}': use <width>x<height>", text));
    let ((width, height), (width_mm, height_mm)) = (size(pixels)?, size(millimetres)?);
    if width == 0 || height == 0 {
        return Err(fuze::i18n::tr("pixel dimensions must be positive"));
    }
    Ok(density_scale(width, height, width_mm, height_mm, laptop))
}

/// "2560x1440@59.95Hz" or "2560x1440@59.95" -> (2560, 1440).
pub fn mode_size(mode: &str) -> Option<(u32, u32)> {
    let (size, _) = mode.split_once('@').unwrap_or((mode, ""));
    let (width, height) = size.split_once('x')?;
    Some((width.trim().parse().ok()?, height.trim().parse().ok()?))
}

pub fn without_hz(mode: &str) -> &str {
    mode.trim_end_matches("Hz")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whole_pixel_scales_are_offered() {
        assert_eq!(
            valid_scales(2560, 1440),
            vec![
                1.0,
                1.25,
                1.3333333333333333,
                1.6,
                1.6666666666666667,
                2.0,
                2.5
            ]
        );
        assert!(valid_scales(3840, 2160).contains(&1.5));
        assert!(!valid_scales(2560, 1440).contains(&1.5));
    }

    #[test]
    fn a_screen_gets_the_scale_of_its_density() {
        // 27" 1440p, 24" 1080p, 27" 4K, 32" 4K: about 110 logical pixels per inch on a desktop.
        assert_eq!(density_scale(2560, 1440, 597, 336, false), 1.0);
        assert_eq!(density_scale(1920, 1080, 531, 299, false), 1.0);
        assert_eq!(density_scale(3840, 2160, 597, 336, false), 1.5);
        assert_eq!(density_scale(3840, 2160, 708, 398, false), 1.25);
        // A 13" and a 14" laptop, seen closer: about 125 (1536 x 960 logical on the 13", near the
        // Mac's 1440 x 900 there).
        assert_eq!(density_scale(2560, 1600, 286, 179, true), 200.0 / 120.0);
        assert_eq!(density_scale(1920, 1200, 302, 189, true), 160.0 / 120.0);
        // A 1080p screen too large for its pixels stays at 1, the least there is.
        assert_eq!(density_scale(1920, 1080, 698, 393, false), 1.0);
    }

    #[test]
    fn a_size_the_screen_cannot_have_is_guessed_from_its_pixels() {
        // No size, an aspect ratio given as centimetres, a size that does not match the pixels.
        assert_eq!(density_scale(1920, 1080, 0, 0, false), 1.0);
        assert_eq!(density_scale(3840, 2160, 16, 9, false), 2.0);
        assert_eq!(density_scale(2560, 1440, 600, 600, false), 160.0 / 120.0);
    }

    #[test]
    fn missing_or_incoherent_dimensions_prioritize_readability() {
        for (width, height, expected) in [
            (1920, 1080, 1.0),
            (1920, 1200, 1.0),
            (2560, 1440, 160.0 / 120.0),
            (2560, 1600, 1.6),
            (3840, 2160, 2.0),
            (3840, 2400, 2.0),
            (5120, 2880, 2.5),
            (6144, 3456, 3.2),
            (6016, 3384, 376.0 / 120.0),
            (3440, 1440, 160.0 / 120.0),
        ] {
            for (wm, hm) in [(0, 0), (600, 0), (0, 340), (16, 9), (6000, 3400), (60, 34)] {
                for laptop in [false, true] {
                    assert_eq!(density_scale(width, height, wm, hm, laptop), expected);
                    assert_eq!(density_scale(height, width, hm, wm, laptop), expected);
                }
            }
        }
        assert!(density("0x1080", "0x0", false).is_err());
        assert!(density("1920x0", "0x0", false).is_err());
        assert_eq!(density("3840x2400", "0x0", false), Ok(2.0));
    }

    #[test]
    fn reliable_dimensions_distinguish_diagonals_and_high_density_panels() {
        for (w, h, wm, hm, laptop, expected) in [
            (3840, 2400, 345, 215, false, 2.5),
            (2560, 1440, 310, 174, true, 200.0 / 120.0),
            (3840, 2160, 294, 165, true, 2.5),
            (5120, 2880, 597, 336, false, 2.0),
            (6016, 3384, 708, 398, false, 2.0),
        ] {
            assert_eq!(density_scale(w, h, wm, hm, laptop), expected);
            assert_eq!(density_scale(h, w, hm, wm, laptop), expected);
        }
    }

    #[test]
    fn a_tv_or_a_projector_gets_a_readable_short_edge() {
        // A 4K projector giving 1600 x 900 mm, a 55" 4K TV, a 65" 1080p TV.
        assert_eq!(density_scale(3840, 2160, 1600, 900, false), 2.0);
        assert_eq!(density_scale(3840, 2160, 1210, 680, false), 2.0);
        assert_eq!(density_scale(1920, 1080, 1430, 800, false), 1.0);
        // A 43" 4K and a 49" ultrawide are still desktop screens.
        assert_eq!(density_scale(3840, 2160, 952, 535, false), 1.0);
        assert_eq!(density_scale(5120, 1440, 1196, 336, false), 1.0);
    }

    #[test]
    fn reads_mode_sizes() {
        assert_eq!(mode_size("2560x1440@59.95Hz"), Some((2560, 1440)));
        assert_eq!(mode_size("1920x1080"), Some((1920, 1080)));
        assert_eq!(mode_size("preferred"), None);
    }
}
