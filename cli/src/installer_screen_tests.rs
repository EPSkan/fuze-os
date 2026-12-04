use super::*;
use ratatui::buffer::Buffer;
use std::fs;

fn draw(
    theme: &Value,
    (width, height): (u16, u16),
    step: usize,
    title: &str,
    page: &Page<'_>,
) -> (Buffer, Targets) {
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
    let mut targets = Targets::default();
    terminal
        .draw(|frame| targets = render(frame, theme, step, title, page, &Logo::new(theme).unwrap()))
        .unwrap();
    (terminal.backend().buffer().clone(), targets)
}

fn text(buffer: &Buffer) -> String {
    buffer.content.iter().map(|cell| cell.symbol()).collect()
}

fn theme() -> Value {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::create_dir_all(root.join("config")).unwrap();
    fs::create_dir_all(root.join("themes/fuze")).unwrap();
    fs::write(root.join("config/appearance.toml"), "theme = \"fuze\"\n").unwrap();
    fs::write(
        root.join("themes/fuze/theme.toml"),
        include_str!("../../themes/fuze/theme.toml"),
    )
    .unwrap();
    crate::config::Store::new(root.into(), root.join("user"))
        .get("theme")
        .unwrap()
}

#[test]
fn shared_logo_renders_without_an_image_protocol_and_hides_in_compact_layout() {
    let theme = theme();
    for (width, height, sidebar) in [(108, 38, true), (80, 24, false)] {
        let (buffer, targets) = draw(
            &theme,
            (width, height),
            0,
            "Language",
            &Page::Message {
                message: "",
                button: "Continue",
            },
        );
        assert_eq!(targets.logo.is_some(), sidebar);
        if let Some(area) = targets.logo {
            let filled = (area.y..area.bottom())
                .flat_map(|y| (area.x..area.right()).map(move |x| (x, y)))
                .filter(|&(x, y)| matches!(buffer[(x, y)].symbol(), "█" | "▀" | "▄"))
                .count();
            assert!(filled > 0 && filled < usize::from(area.width * area.height));
            assert!(area.right() <= width && area.bottom() <= height);
            assert!(
                targets
                    .items
                    .iter()
                    .all(|(target, _)| target.intersection(area).is_empty())
            );
        }
    }
}

#[test]
fn rendered_password_stays_secret_and_mouse_targets_fit() {
    let theme = theme();
    let (buffer, targets) = draw(
        &theme,
        (80, 24),
        4,
        "Password",
        &Page::Input {
            value: "secret-password",
            secret: true,
            cursor: 15,
            error: None,
        },
    );
    let text = text(&buffer);
    assert!(!text.contains("secret-password"));
    assert!(text.contains("••••"));
    assert!(
        targets
            .items
            .iter()
            .all(|(area, _)| area.right() <= 80 && area.bottom() <= 24)
    );
}
#[test]
fn forms_keep_mouse_targets_in_bounds_and_erase_warning_visible() {
    let theme = theme();
    for (width, height) in [(80, 24), (108, 38), (150, 45)] {
        let (_, targets) = draw(
            &theme,
            (width, height),
            4,
            "Account",
            &Page::Input {
                value: "alex",
                secret: false,
                cursor: 5,
                error: None,
            },
        );
        assert!(
            targets
                .items
                .iter()
                .all(|(area, _)| area.right() <= width && area.bottom() <= height)
        );
        let (buffer, targets) = draw(
            &theme,
            (width, height),
            5,
            "Confirm",
            &Page::Confirm {
                message: "EFI: /dev/nvme0n1p1\nTarget: /dev/nvme0n1p3\nUsername: alex\nLanguage: Français · France\nKeyboard: Belge\nTime zone: Europe · Brussels\nPassword: None\nProtection: None\n\nErase this partition? Other partitions are preserved.",
                yes: false,
                labels: &["Back", "Install"],
            },
        );
        let text = text(&buffer);
        assert!(text.contains("Erase this partition?"));
        assert!(text.contains("Other partitions are preserved."));
        assert!(targets.items.iter().any(|(_, hit)| matches!(hit, Hit::No)));
        assert!(targets.items.iter().any(|(_, hit)| matches!(hit, Hit::Yes)));
    }
}

#[test]
fn first_screen_has_no_exit_button_or_decorative_markers() {
    let theme = theme();
    let (buffer, targets) = draw(
        &theme,
        (150, 45),
        0,
        "Language",
        &Page::Pick {
            query: "",
            labels: &["French (France)"],
            selected: 0,
            offset: 0,
            searchable: true,
        },
    );
    assert!(
        !targets
            .items
            .iter()
            .any(|(_, hit)| matches!(hit, Hit::Back))
    );
    let text = text(&buffer);
    assert!(!text.contains("Installation"));
    for marker in ["→", "›", "⌕", "·", "01 / 06", "1 / 1"] {
        assert!(!text.contains(marker), "unexpected marker: {marker}");
    }
}

#[test]
fn confirmation_focus_does_not_swap_primary_and_secondary_styles() {
    let theme = theme();
    for yes in [false, true] {
        let (buffer, targets) = draw(
            &theme,
            (108, 38),
            5,
            "Confirm",
            &Page::Confirm {
                message: "All files will be deleted.",
                yes,
                labels: &["Back", "Install"],
            },
        );
        for (hit, background, focused) in
            [(Hit::No, "card", !yes), (Hit::Yes, "installer_accent", yes)]
        {
            let (area, _) = targets
                .items
                .iter()
                .find(|(_, candidate)| {
                    matches!((&hit, candidate), (Hit::No, Hit::No) | (Hit::Yes, Hit::Yes))
                })
                .unwrap();
            let cell = &buffer[(
                area.x + area.width / 2,
                area.y + token(&theme, "button_padding_y"),
            )];
            assert_eq!(cell.bg, style(&theme, background).fg.unwrap());
            assert_eq!(cell.modifier.contains(Modifier::UNDERLINED), focused);
        }
    }
}

#[test]
fn input_keeps_the_error_beside_the_field_and_the_password_secret() {
    let theme = theme();
    for (width, height) in [(80, 24), (108, 38)] {
        let (buffer, _) = draw(
            &theme,
            (width, height),
            4,
            "Confirm password",
            &Page::Input {
                value: "hidden-password",
                secret: true,
                cursor: 15,
                error: Some("The passwords do not match."),
            },
        );
        let text = text(&buffer);
        assert!(text.contains("The passwords do not match."));
        assert!(!text.contains("hidden-password"));
        assert!(text.contains("••••"));
    }
}

#[test]
fn button_labels_have_equal_horizontal_and_vertical_margins() {
    let theme = theme();
    for label in ["Continuer", "Retour", "Installer", "Redémarrer"] {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(30, 7)).unwrap();
        let mut targets = Targets::default();
        terminal
            .draw(|frame| {
                button(
                    frame,
                    &theme,
                    &mut targets,
                    Rect::new(
                        4,
                        2,
                        token(&theme, "button_width"),
                        token(&theme, "button_height"),
                    ),
                    Line::from(label),
                    true,
                    Hit::Continue,
                );
            })
            .unwrap();
        let area = targets.items[0].0;
        let buffer = terminal.backend().buffer();
        let letters: Vec<(u16, u16)> = (area.y..area.bottom())
            .flat_map(|y| (area.x..area.right()).map(move |x| (x, y)))
            .filter(|&(x, y)| buffer[(x, y)].symbol() != " ")
            .collect();
        let (left, top) = *letters.first().unwrap();
        let (right, bottom) = *letters.last().unwrap();
        assert_eq!(left - area.x, area.right() - right - 1, "{label}");
        assert_eq!(top - area.y, area.bottom() - bottom - 1, "{label}");
    }
}

#[test]
fn logo_cells_follow_the_brand_outline() {
    let theme = theme();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(17, 7)).unwrap();
    terminal
        .draw(|frame| {
            Logo::new(&theme)
                .unwrap()
                .render(frame, &theme, frame.area())
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    for (x, y, symbol) in [
        (5, 1, "█"),
        (15, 1, "▀"),
        (1, 5, "█"),
        (2, 6, "▀"),
        (8, 5, " "),
        (16, 6, " "),
    ] {
        assert_eq!(buffer[(x, y)].symbol(), symbol, "({x}, {y})");
    }
}
