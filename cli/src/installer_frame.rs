use super::{Logo, outline, slice, style, token};
use fuze::i18n::tr;
use ratatui::{
    Frame,
    layout::Rect,
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, Paragraph},
};
use serde_json::Value;

pub fn render(
    frame: &mut Frame,
    theme: &Value,
    step: usize,
    logo: &Logo,
) -> (Rect, bool, Option<Rect>) {
    let full = frame.area();
    frame.render_widget(
        Block::default().style(style(theme, "text").bg(style(theme, "background").fg.unwrap())),
        full,
    );
    let margin = token(theme, "margin").min(full.width / 2);
    let width = token(theme, "width").min(full.width.saturating_sub(margin * 2));
    let height = token(theme, "height").min(full.height);
    let area = Rect::new(
        (full.width - width) / 2,
        (full.height - height) / 2,
        width,
        height,
    );
    let panel =
        outline(theme, false).style(style(theme, "text").bg(style(theme, "surface").fg.unwrap()));
    let inner = panel.inner(area);
    frame.render_widget(panel, area);
    let compact =
        width < token(theme, "sidebar_min_width") || height < token(theme, "compact_height");
    let steps = [
        tr("Language"),
        tr("Keyboard"),
        tr("Time zone"),
        tr("Disk"),
        tr("User"),
        tr("Confirm"),
    ];
    let accent = style(theme, "installer_accent").add_modifier(Modifier::BOLD);
    let muted = style(theme, "text_dim");
    let pad = token(theme, "panel_padding").min(inner.width / 2);
    let mut brand = None;
    let content = if compact {
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("FUZE", accent),
                Span::styled(format!("   {}", steps[step.min(5)]), muted),
            ])),
            slice(inner, 0, 1),
        );
        Rect::new(
            inner.x + pad,
            inner.y,
            inner.width.saturating_sub(pad * 2),
            inner.height,
        )
    } else {
        let side = Rect::new(
            inner.x,
            inner.y,
            token(theme, "sidebar_width"),
            inner.height,
        );
        frame.render_widget(
            Block::default().style(style(theme, "text").bg(style(theme, "sidebar").fg.unwrap())),
            side,
        );
        let nav = Rect::new(
            side.x + pad,
            side.y,
            side.width.saturating_sub(pad * 2),
            side.height,
        );
        let columns = token(theme, "logo_columns").min(nav.width);
        let area = Rect::new(
            nav.x + (nav.width - columns) / 2,
            nav.y + token(theme, "brand_y"),
            columns,
            token(theme, "logo_rows"),
        );
        logo.render(frame, theme, area);
        brand = Some(area);
        for (index, label) in steps.iter().enumerate() {
            frame.render_widget(
                Paragraph::new(label.as_str()).style(if index == step { accent } else { muted }),
                slice(
                    nav,
                    token(theme, "nav_y") + index as u16 * token(theme, "nav_gap"),
                    1,
                ),
            );
        }
        Rect::new(
            side.right() + pad,
            inner.y,
            inner.width.saturating_sub(side.width + pad * 2),
            inner.height,
        )
    };
    (content, compact, brand)
}
