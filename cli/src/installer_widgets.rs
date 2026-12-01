use super::{Result, flow, phase_text};
use crossterm::event::{
    self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use fuze::i18n::tr;
use serde_json::Value as Json;
use std::{
    cell::{Cell, RefCell},
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[path = "installer_screen.rs"]
mod screen;
use screen::{Hit, Page, Screen, Targets};
const SEARCH_MIN_CHOICES: usize = 8;
const MAX_LOG_BYTES: usize = 1024 * 1024;

pub struct Choice {
    pub value: String,
    pub label: String,
    pub keywords: String,
}

pub struct Ui {
    pub work: PathBuf,
    screen: RefCell<Option<Screen>>,
    step: Cell<usize>,
}
impl Ui {
    pub fn new() -> Result<Self> {
        let work = std::env::temp_dir().join(format!("fuze-installer-tui-{}", std::process::id()));
        fs::create_dir(&work)?;
        fs::set_permissions(&work, fs::Permissions::from_mode(0o700))?;
        Ok(Self {
            work,
            screen: RefCell::new(None),
            step: Cell::new(0),
        })
    }
    pub fn set_step(&self, step: usize) {
        self.step.set(step);
    }
    fn draw(&self, title: &str, page: &Page<'_>) -> Result<Targets> {
        let mut slot = self.screen.borrow_mut();
        if slot.is_none() {
            *slot = Some(Screen::new()?);
        }
        slot.as_mut()
            .ok_or_else(|| tr("missing terminal"))?
            .draw(self.step.get(), title, page)
    }
    pub fn input(&self, title: &str, value: &str, secret: bool) -> Result<Option<String>> {
        self.validated_input(title, value, secret, |_| Ok(None))
    }
    pub fn validated_input(
        &self,
        title: &str,
        value: &str,
        secret: bool,
        validate: impl Fn(&str) -> Result<Option<String>>,
    ) -> Result<Option<String>> {
        let mut value = value.to_string();
        let mut cursor = value.chars().count();
        let mut error = None;
        loop {
            let targets = self.draw(
                title,
                &Page::Input {
                    value: &value,
                    secret,
                    cursor,
                    error: error.as_deref(),
                },
            )?;
            let action = action(event::read()?, &targets);
            if matches!(
                action,
                Action::Text(_) | Action::Erase | Action::Delete | Action::Clear
            ) {
                error = None;
            }
            match action {
                Action::Back => return Ok(None),
                Action::Continue => {
                    error = validate(&value)?;
                    if error.is_none() {
                        return Ok(Some(value));
                    }
                }
                Action::Erase => {
                    if cursor > 0 {
                        cursor -= 1;
                        value.remove(byte_index(&value, cursor));
                    }
                }
                Action::Delete => {
                    if cursor < value.chars().count() {
                        value.remove(byte_index(&value, cursor));
                    }
                }
                Action::Left => cursor = cursor.saturating_sub(1),
                Action::Right => cursor = (cursor + 1).min(value.chars().count()),
                Action::Home => cursor = 0,
                Action::End => cursor = value.chars().count(),
                Action::Text(text) => insert(&mut value, &mut cursor, &text),
                Action::Clear => {
                    value.clear();
                    cursor = 0;
                }
                _ => {}
            }
        }
    }
    pub fn confirm(
        &self,
        title: &str,
        message: &str,
        default: bool,
        labels: [&str; 2],
    ) -> Result<Option<bool>> {
        let mut yes = default;
        loop {
            let targets = self.draw(
                title,
                &Page::Confirm {
                    message,
                    yes,
                    labels: &labels,
                },
            )?;
            match action(event::read()?, &targets) {
                Action::Back => return Ok(None),
                Action::Continue => return Ok(Some(yes)),
                Action::Hit(Hit::Yes) => return Ok(Some(true)),
                Action::Hit(Hit::No) => return Ok(Some(false)),
                Action::Next | Action::Previous | Action::Left | Action::Right => yes = !yes,
                _ => {}
            }
        }
    }
    pub fn message(&self, message: &str) -> Result {
        self.notice("", message, &tr("Continue"))
    }
    pub fn notice(&self, title: &str, message: &str, button: &str) -> Result {
        loop {
            let targets = self.draw(title, &Page::Message { message, button })?;
            if matches!(
                action(event::read()?, &targets),
                Action::Continue | Action::Back
            ) {
                return Ok(());
            }
        }
    }
    pub fn pick(&self, title: &str, choices: &[Choice]) -> Result<Option<String>> {
        if choices.is_empty() {
            return Err(tr("no choices available").into());
        }
        let mut query = String::new();
        let mut selected = 0usize;
        let mut offset = 0usize;
        let mut last_click: Option<(usize, Instant)> = None;
        let double_click = Duration::from_millis(
            crate::config::Store::from_env().number("theme.installer.double_click_ms")? as u64,
        );
        loop {
            let filtered = search(choices, &query);
            selected = selected.min(filtered.len().saturating_sub(1));
            let labels: Vec<&str> = filtered
                .iter()
                .map(|index| choices[*index].label.as_str())
                .collect();
            if selected < offset {
                offset = selected;
            }
            let targets = self.draw(
                title,
                &Page::Pick {
                    query: &query,
                    labels: &labels,
                    selected,
                    offset,
                    searchable: choices.len() >= SEARCH_MIN_CHOICES || !query.is_empty(),
                },
            )?;
            let height = targets.list_height.max(1);
            if selected >= offset + height {
                offset = selected - height + 1;
                continue;
            }
            let action = action(event::read()?, &targets);
            if !matches!(
                action,
                Action::Hit(Hit::Row(_)) | Action::Hover(_) | Action::None
            ) {
                last_click = None;
            }
            match action {
                Action::Back if self.step.get() > 0 => return Ok(None),
                Action::Continue => {
                    if let Some(index) = filtered.get(selected) {
                        return Ok(Some(choices[*index].value.clone()));
                    }
                }
                Action::Next | Action::Right => {
                    selected = (selected + 1).min(filtered.len().saturating_sub(1))
                }
                Action::Previous | Action::Left => selected = selected.saturating_sub(1),
                Action::Scroll(down) => {
                    scroll(&mut offset, &mut selected, filtered.len(), height, down);
                }
                Action::Hover(index) => {
                    if selected != index {
                        last_click = None;
                        selected = index;
                    }
                }
                Action::Hit(Hit::Row(index)) => {
                    if last_click.is_some_and(|(previous, when)| {
                        previous == index && when.elapsed() <= double_click
                    }) && let Some(choice) = filtered.get(index)
                    {
                        return Ok(Some(choices[*choice].value.clone()));
                    }
                    selected = index;
                    last_click = Some((index, Instant::now()));
                }
                Action::Text(text) => {
                    query.push_str(&text);
                    selected = 0;
                    offset = 0;
                }
                Action::Erase => {
                    query.pop();
                    selected = 0;
                    offset = 0;
                }
                Action::Clear => {
                    query.clear();
                    selected = 0;
                    offset = 0;
                }
                _ => {}
            }
        }
    }
    fn progress(&self, percent: usize, label: &str) -> Result {
        self.draw("", &Page::Progress { label, percent })?;
        Ok(())
    }
    pub fn install(&self, source: &Path, repo: &str, update_repo: &str, request: &Json) -> Result {
        let mut child = Command::new(std::env::current_exe()?)
            .args(["install", "apply", "--source"])
            .arg(source)
            .args(["--repo", repo, "--update-repo", update_repo])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .ok_or_else(|| tr("missing installer input"))?
            .write_all(serde_json::to_string(request)?.as_bytes())?;
        let mut error = child
            .stderr
            .take()
            .ok_or_else(|| tr("missing installer errors"))?;
        let log = std::thread::spawn(move || {
            let mut saved = Vec::new();
            let mut buffer = [0; 4096];
            while let Ok(count) = error.read(&mut buffer) {
                if count == 0 {
                    break;
                }
                let room = MAX_LOG_BYTES.saturating_sub(saved.len());
                saved.extend_from_slice(&buffer[..count.min(room)]);
            }
            saved
        });
        self.set_step(6);
        let events = BufReader::new(
            child
                .stdout
                .take()
                .ok_or_else(|| tr("missing installer events"))?,
        );
        let mut completed = false;
        for line in events.lines() {
            let event: Json = serde_json::from_str(&line?)?;
            if event["state"] == "complete" {
                completed = true;
                self.progress(100, &tr("Installation completed"))?;
            } else if let Some(phase) = event["phase"].as_str() {
                let index = flow::PHASES
                    .iter()
                    .position(|p| *p == phase)
                    .ok_or_else(|| tr("unknown installation phase"))?;
                self.progress(
                    (index + usize::from(event["state"] == "done")) * 100 / flow::PHASES.len(),
                    &phase_text(phase),
                )?;
            }
        }
        let status = child.wait()?;
        let error = log.join().map_err(|_| "could not read installer errors")?;
        if !status.success() || !completed {
            self.message(&format!(
                "{}\n\n{}",
                tr("Installation stopped"),
                String::from_utf8_lossy(&error)
            ))?;
            return Err(tr("installation did not complete").into());
        }
        Ok(())
    }
}
impl Drop for Ui {
    fn drop(&mut self) {
        self.screen.get_mut().take();
        let _ = fs::remove_dir_all(&self.work);
    }
}
fn byte_index(value: &str, cursor: usize) -> usize {
    value
        .char_indices()
        .nth(cursor)
        .map(|(index, _)| index)
        .unwrap_or(value.len())
}
fn insert(value: &mut String, cursor: &mut usize, text: &str) {
    value.insert_str(byte_index(value, *cursor), text);
    *cursor += text.chars().count();
}
fn search(choices: &[Choice], query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    choices
        .iter()
        .enumerate()
        .filter(|(_, choice)| {
            let text =
                format!("{} {} {}", choice.value, choice.label, choice.keywords).to_lowercase();
            query.split_whitespace().all(|word| text.contains(word))
        })
        .map(|(index, _)| index)
        .collect()
}
fn scroll(offset: &mut usize, selected: &mut usize, count: usize, height: usize, down: bool) {
    *offset = if down {
        offset.saturating_add(1).min(count.saturating_sub(height))
    } else {
        offset.saturating_sub(1)
    };
    *selected = (*selected).clamp(*offset, (*offset + height - 1).min(count.saturating_sub(1)));
}
enum Action {
    Back,
    Continue,
    Next,
    Previous,
    Scroll(bool),
    Text(String),
    Erase,
    Delete,
    Left,
    Right,
    Home,
    End,
    Clear,
    Hit(Hit),
    Hover(usize),
    None,
}
fn action(event: Event, targets: &Targets) -> Action {
    match event {
        Event::Key(key) if key.kind != KeyEventKind::Release => match key.code {
            KeyCode::Esc => Action::Back,
            KeyCode::Enter => Action::Continue,
            KeyCode::Down | KeyCode::Tab => Action::Next,
            KeyCode::Up | KeyCode::BackTab => Action::Previous,
            KeyCode::Backspace => Action::Erase,
            KeyCode::Delete => Action::Delete,
            KeyCode::Left => Action::Left,
            KeyCode::Right => Action::Right,
            KeyCode::Home => Action::Home,
            KeyCode::End => Action::End,
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Clear,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Back,
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                Action::Text(c.to_string())
            }
            _ => Action::None,
        },
        Event::Paste(text) => Action::Text(text),
        Event::Mouse(mouse) => match mouse.kind {
            MouseEventKind::Moved => match targets.at(mouse.column, mouse.row) {
                Some(Hit::Row(index)) => Action::Hover(index),
                _ => Action::None,
            },
            MouseEventKind::Down(MouseButton::Left) => match targets.at(mouse.column, mouse.row) {
                Some(Hit::Back) => Action::Back,
                Some(Hit::Continue) => Action::Continue,
                Some(hit) => Action::Hit(hit),
                None => Action::None,
            },
            MouseEventKind::ScrollDown => Action::Scroll(true),
            MouseEventKind::ScrollUp => Action::Scroll(false),
            _ => Action::None,
        },
        _ => Action::None,
    }
}
#[cfg(test)]
#[path = "installer_widgets_tests.rs"]
mod tests;
