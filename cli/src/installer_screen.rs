use super::Result;
use crossterm::{
    event::{DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture},
    execute,
    terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate},
};
use fuze::i18n::tr;
use ratatui::{
    DefaultTerminal, Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Gauge, Padding, Paragraph, Wrap},
};
use serde_json::Value;

#[path = "installer_brand.rs"]
mod brand;
#[path = "installer_frame.rs"]
mod chrome;
use brand::Logo;

pub enum Page<'a> {
    Pick {
        query: &'a str,
        labels: &'a [&'a str],
        selected: usize,
        offset: usize,
        searchable: bool,
    },
    Input {
        value: &'a str,
        secret: bool,
        cursor: usize,
        error: Option<&'a str>,
    },
    Confirm {
        message: &'a str,
        yes: bool,
        labels: &'a [&'a str; 2],
    },
    Message {
        message: &'a str,
        button: &'a str,
    },
    Progress {
        label: &'a str,
        percent: usize,
    },
}
#[derive(Clone)]
pub enum Hit {
    Back,
    Continue,
    Row(usize),
    Yes,
    No,
}
#[derive(Default)]
pub struct Targets {
    pub items: Vec<(Rect, Hit)>,
    pub list_height: usize,
    pub logo: Option<Rect>,
}
impl Targets {
    pub fn at(&self, x: u16, y: u16) -> Option<Hit> {
        self.items
            .iter()
            .find(|(r, _)| r.contains((x, y).into()))
            .map(|(_, h)| h.clone())
    }
}
pub struct Screen {
    pub terminal: DefaultTerminal,
    pub theme: Value,
    logo: Logo,
    console: bool,
}
impl Screen {
    pub fn new() -> Result<Self> {
        let theme = crate::config::Store::from_env().get("theme")?;
        let mut logo = Logo::new(&theme)?;
        if std::env::var("FUZE_TERMINAL_IMAGES").is_ok_and(|protocol| protocol == "iip") {
            logo.enable_images(&theme, false)?;
        } else if std::env::var("TERM_PROGRAM").is_ok_and(|program| program == "ghostty")
            && std::env::var_os("SSH_CONNECTION").is_none()
        {
            logo.enable_images(&theme, true)?;
        }
        let terminal = ratatui::try_init()?;
        execute!(std::io::stdout(), EnableMouseCapture, EnableBracketedPaste)?;
        let console = std::env::var("TERM").is_ok_and(|term| term == "linux");
        if console {
            // The Linux console rounds every color to its 16-color palette: its two reds (button
            // background, bright text) become the installer's.
            let red = theme["color"]["dark"]["installer_accent"]
                .as_str()
                .expect("theme color")
                .trim_start_matches('#');
            print!("\x1b]P1{red}\x1b]P9{red}");
        }
        Ok(Self {
            terminal,
            theme,
            logo,
            console,
        })
    }
    pub fn draw(&mut self, step: usize, title: &str, page: &Page<'_>) -> Result<Targets> {
        execute!(std::io::stdout(), BeginSynchronizedUpdate)?;
        let result = (|| {
            let mut targets = Targets::default();
            self.terminal.draw(|frame| {
                targets = render(frame, &self.theme, step, title, page, &self.logo);
                if self.console {
                    // The Linux console paints an underline in one fixed color (cyan) instead of
                    // drawing it, which hides focus on the red button: reverse the label there.
                    for cell in &mut frame.buffer_mut().content {
                        if cell.modifier.contains(Modifier::UNDERLINED) {
                            cell.modifier =
                                (cell.modifier - Modifier::UNDERLINED) | Modifier::REVERSED;
                        }
                    }
                }
            })?;
            self.logo
                .write(targets.logo, crossterm::terminal::size()?)?;
            Ok(targets)
        })();
        execute!(std::io::stdout(), EndSynchronizedUpdate)?;
        result
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(
            std::io::stdout(),
            DisableMouseCapture,
            DisableBracketedPaste
        );
        if self.console {
            print!("\x1b]R");
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
        let _ = ratatui::try_restore();
    }
}
fn token(theme: &Value, name: &str) -> u16 {
    fuze::json_f64(theme, &format!("/installer/{name}")).expect("installer layout token") as u16
}
fn responsive_token(theme: &Value, compact: bool, name: &str) -> u16 {
    let key = if compact {
        format!("compact_{name}")
    } else {
        name.to_owned()
    };
    token(theme, &key)
}
fn style(theme: &Value, name: &str) -> Style {
    Style::default().fg(theme["color"]["dark"][name]
        .as_str()
        .expect("theme color")
        .parse::<Color>()
        .expect("valid theme color"))
}
fn slice(area: Rect, y: u16, height: u16) -> Rect {
    Rect::new(
        area.x,
        area.y.saturating_add(y),
        area.width,
        height.min(area.height.saturating_sub(y)),
    )
}
fn outline(theme: &Value, active: bool) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(style(
            theme,
            if active {
                "installer_accent"
            } else {
                "border_inactive"
            },
        ))
}
fn button(
    frame: &mut Frame,
    theme: &Value,
    targets: &mut Targets,
    area: Rect,
    text: Line<'static>,
    active: bool,
    hit: Hit,
) {
    let trim = area.width.saturating_sub(text.width() as u16) % 2;
    let area = Rect {
        x: area.x + trim,
        width: area.width - trim,
        ..area
    };
    let ink = if active {
        style(theme, "accent_text").bg(style(theme, "installer_accent").fg.unwrap())
    } else {
        style(theme, "text").bg(style(theme, "card").fg.unwrap())
    };
    frame.render_widget(
        Paragraph::new(text)
            .centered()
            .style(ink)
            .block(Block::default().padding(Padding::vertical(token(theme, "button_padding_y")))),
        area,
    );
    targets.items.push((area, hit));
}
pub fn render(
    frame: &mut Frame,
    theme: &Value,
    step: usize,
    title: &str,
    page: &Page<'_>,
    logo: &Logo,
) -> Targets {
    let mut targets = Targets::default();
    let (area, compact, brand) = chrome::render(frame, theme, step, logo);
    targets.logo = brand;
    let muted = style(theme, "text_dim");
    let strong = style(theme, "text").add_modifier(Modifier::BOLD);
    let accent = style(theme, "installer_accent");
    let title_y = responsive_token(theme, compact, "title_y");
    frame.render_widget(
        Paragraph::new(title)
            .style(strong)
            .wrap(Wrap { trim: false }),
        slice(area, title_y, token(theme, "title_height")),
    );
    let head = responsive_token(theme, compact, "header_height");
    let foot = token(theme, "footer_height");
    let body = slice(area, head, area.height.saturating_sub(head + foot));
    let field_height = token(theme, "field_height");
    let field = slice(body, 0, field_height);
    let field_block = outline(theme, true).padding(Padding::horizontal(1));
    match page {
        Page::Pick {
            query,
            labels,
            selected,
            offset,
            searchable,
        } => {
            if *searchable {
                frame.render_widget(
                    Paragraph::new(if query.is_empty() {
                        tr("Search")
                    } else {
                        query.to_string()
                    })
                    .style(if query.is_empty() { muted } else { strong })
                    .block(outline(theme, false).padding(Padding::horizontal(1))),
                    field,
                );
            }
            let row_height = token(theme, "row_height");
            let start = if *searchable {
                field_height + token(theme, "list_gap")
            } else {
                0
            };
            let list = slice(body, start, body.height.saturating_sub(start + 1));
            targets.list_height = usize::from(list.height / row_height);
            for (index, label) in labels
                .iter()
                .enumerate()
                .skip(*offset)
                .take(targets.list_height)
            {
                let row = slice(list, (index - offset) as u16 * row_height, row_height);
                let active = index == *selected;
                let ink = if active {
                    accent.add_modifier(Modifier::BOLD)
                } else {
                    style(theme, "text")
                };
                frame.render_widget(
                    Paragraph::new(format!(" {label}")).style(ink),
                    Rect { height: 1, ..row },
                );
                targets.items.push((row, Hit::Row(index)));
            }
            if labels.is_empty() {
                frame.render_widget(Paragraph::new(tr("No results")).style(muted), list);
            }
        }
        Page::Input {
            value,
            secret,
            cursor,
            error,
        } => {
            let display = if *secret {
                "•".repeat(value.chars().count())
            } else {
                value.to_string()
            };
            let prefix: String = display.chars().take(*cursor).collect();
            let cursor_width = Line::from(prefix).width();
            let room = usize::from(field.width.saturating_sub(4));
            let scroll = cursor_width.saturating_sub(room.saturating_sub(1));
            frame.render_widget(
                Paragraph::new(display)
                    .scroll((0, scroll as u16))
                    .block(field_block),
                field,
            );
            if let Some(error) = error {
                let start = field_height + token(theme, "list_gap");
                frame.render_widget(
                    Paragraph::new(*error)
                        .style(accent)
                        .wrap(Wrap { trim: false }),
                    slice(body, start, body.height.saturating_sub(start)),
                );
            }
            frame.set_cursor_position((field.x + 2 + (cursor_width - scroll) as u16, field.y + 1));
        }
        Page::Confirm { message, .. } | Page::Message { message, .. } => {
            let lines: Vec<Line> = message
                .lines()
                .map(|line| {
                    if let Some((label, value)) = line.split_once(": ") {
                        Line::from(vec![
                            Span::styled(
                                format!(
                                    "{label:width$}",
                                    width = usize::from(token(theme, "summary_label_width"))
                                ),
                                muted,
                            ),
                            Span::styled(value, strong),
                        ])
                    } else {
                        Line::styled(
                            line,
                            if step == 6 {
                                accent.add_modifier(Modifier::BOLD)
                            } else {
                                style(theme, "text")
                            },
                        )
                    }
                })
                .collect();
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
        }
        Page::Progress { label, percent } => {
            frame.render_widget(Paragraph::new(*label).style(strong), slice(body, 0, 1));
            frame.render_widget(
                Gauge::default()
                    .gauge_style(accent.bg(style(theme, "card").fg.unwrap()))
                    .percent((*percent).min(100) as u16),
                slice(body, field_height, 1),
            );
        }
    }
    let buttons_y = area.y + area.height.saturating_sub(foot);
    let bw = token(theme, "button_width").min(area.width / 3);
    let bh = token(theme, "button_height");
    let left = Rect::new(area.x, buttons_y, bw, bh);
    let right = Rect::new(area.right().saturating_sub(bw), buttons_y, bw, bh);
    match page {
        Page::Progress { .. } => {}
        Page::Confirm { yes, labels, .. } => {
            button(
                frame,
                theme,
                &mut targets,
                left,
                Line::styled(
                    labels[0].to_owned(),
                    if !*yes {
                        Style::default().add_modifier(Modifier::UNDERLINED)
                    } else {
                        Style::default()
                    },
                ),
                false,
                Hit::No,
            );
            button(
                frame,
                theme,
                &mut targets,
                right,
                Line::styled(
                    labels[1].to_owned(),
                    if *yes {
                        Style::default().add_modifier(Modifier::UNDERLINED)
                    } else {
                        Style::default()
                    },
                ),
                true,
                Hit::Yes,
            );
        }
        Page::Message { button: label, .. } => button(
            frame,
            theme,
            &mut targets,
            right,
            (*label).to_owned().into(),
            true,
            Hit::Continue,
        ),
        _ => {
            if step > 0 {
                button(
                    frame,
                    theme,
                    &mut targets,
                    left,
                    tr("Back").into(),
                    false,
                    Hit::Back,
                );
            }
            button(
                frame,
                theme,
                &mut targets,
                right,
                tr("Continue").into(),
                true,
                Hit::Continue,
            );
        }
    }
    targets
}

#[cfg(test)]
#[path = "installer_screen_tests.rs"]
mod tests;
