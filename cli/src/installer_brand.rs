use super::{Result, style, token};
use fuze::i18n::{share_path, tr};
use kurbo::{Affine, BezPath, Point, Shape};
use ratatui::{Frame, layout::Rect, widgets::Paragraph};
use serde_json::Value;
use std::io::Write;

const SOURCE: &str = include_str!("../../rootfs/usr/share/fuze/brand/fuze-head.svg");
const IMAGE_ID: u32 = 78;

pub struct Logo {
    cells: String,
    picture: Option<String>,
    kitty: bool,
    placement: Option<(Rect, (u16, u16))>,
}
impl Logo {
    pub fn new(theme: &Value) -> Result<Self> {
        let view =
            numbers(attribute(SOURCE, "viewBox").ok_or_else(|| tr("missing logo viewBox"))?)?;
        let mut transforms = vec![Affine::IDENTITY];
        let mut outline = BezPath::new();
        for tag in SOURCE
            .split('<')
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        {
            if tag.starts_with("g ") {
                let mut transform = *transforms
                    .last()
                    .ok_or_else(|| tr("missing logo transform"))?;
                if let Some(source) = attribute(tag, "transform") {
                    for operation in source.split(')').filter(|part| !part.trim().is_empty()) {
                        let (name, values) = operation
                            .split_once('(')
                            .ok_or_else(|| tr("invalid logo transform"))?;
                        let values = numbers(values)?;
                        transform *= match name.trim() {
                            "translate" => {
                                Affine::translate((values[0], *values.get(1).unwrap_or(&0.0)))
                            }
                            "scale" => Affine::scale_non_uniform(
                                values[0],
                                *values.get(1).unwrap_or(&values[0]),
                            ),
                            _ => return Err(tr("unsupported logo transform").into()),
                        };
                    }
                }
                transforms.push(transform);
            } else if tag == "/g" {
                transforms.pop();
            } else if tag.starts_with("path ") {
                let mut path =
                    BezPath::from_svg(attribute(tag, "d").ok_or_else(|| tr("missing logo path"))?)?;
                path.apply_affine(
                    *transforms
                        .last()
                        .ok_or_else(|| tr("missing logo transform"))?,
                );
                outline.extend(path);
            }
        }
        let columns = token(theme, "logo_columns");
        let rows = token(theme, "logo_rows");
        let filled = |x: u16, y: u16| {
            outline.winding(Point::new(
                view[0] + (f64::from(x) + 0.5) * view[2] / f64::from(columns),
                view[1] + (f64::from(y) + 0.5) * view[3] / f64::from(rows * 2),
            )) != 0
        };
        let cells = (0..rows)
            .map(|y| {
                (0..columns)
                    .map(|x| match (filled(x, y * 2), filled(x, y * 2 + 1)) {
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                        _ => ' ',
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Self {
            cells,
            picture: None,
            kitty: false,
            placement: None,
        })
    }
    pub fn enable_images(&mut self, theme: &Value, kitty: bool) -> Result {
        let picture = std::fs::read(share_path().join("terminal/logo-dark.png"))?;
        self.kitty = kitty;
        if kitty {
            self.cells = crate::greeting::placeholders(
                token(theme, "logo_columns").into(),
                token(theme, "logo_rows").into(),
            )
            .ok_or_else(|| tr("invalid logo dimensions"))?;
        }
        self.picture = Some(if kitty {
            crate::greeting::transmit(
                &picture,
                token(theme, "logo_columns").into(),
                token(theme, "logo_rows").into(),
                IMAGE_ID,
            )
        } else {
            format!(
                "\x1b]1337;File=inline=1;size={};width={};height={};preserveAspectRatio=1:{}\x07",
                picture.len(),
                token(theme, "logo_columns"),
                token(theme, "logo_rows"),
                crate::greeting::base64(&picture)
            )
        });
        Ok(())
    }
    pub fn render(&self, frame: &mut Frame, theme: &Value, area: Rect) {
        frame.render_widget(
            Paragraph::new(if self.picture.is_some() && !self.kitty {
                ""
            } else {
                &self.cells
            })
            .style(if self.kitty {
                style(theme, "sidebar").fg(ratatui::style::Color::Indexed(IMAGE_ID as u8))
            } else {
                style(theme, "installer_accent").bg(style(theme, "sidebar").fg.unwrap())
            }),
            area,
        );
    }
    pub fn write(&mut self, area: Option<Rect>, size: (u16, u16)) -> Result {
        let placement = area.map(|area| (area, size));
        if placement != self.placement && area.is_none() && self.kitty {
            write!(std::io::stdout(), "\x1b_Ga=d,d=I,i={IMAGE_ID},q=2\x1b\\")?;
        }
        if placement != self.placement
            && let (Some(area), Some(picture)) = (area, &self.picture)
        {
            let mut output = std::io::stdout().lock();
            write!(
                output,
                "\x1b7\x1b[{};{}H{}\x1b8",
                area.y + 1,
                area.x + 1,
                picture
            )?;
            output.flush()?;
        }
        self.placement = placement;
        Ok(())
    }
}
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.split_once(&format!("{name}=\""))?.1.split('"').next()
}
fn numbers(source: &str) -> Result<Vec<f64>> {
    Ok(source
        .split([',', ' '])
        .filter(|value| !value.is_empty())
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()?)
}
