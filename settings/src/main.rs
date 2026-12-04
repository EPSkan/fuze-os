mod accounts;
mod app_list;
mod appearance;
mod autostart;
mod bluetooth;
mod catalog;
mod display_arrangement;
mod displays;
mod dock;
mod fonts;
mod heads;
mod keyboard;
mod live;
mod network;
mod pads;
mod pages;
mod shortcut;
mod sound;
mod system;
mod toggle;
mod users;
mod wallpaper;
mod wallpaper_tile;
mod window;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use fuze_settings::{brand, controls, fuze, glyph, i18n, rows};
use serde_json::Value as Json;

use fuze::{Fuze, lookup};
use i18n::tr;
use pages::{Control, Row};

const APP_ID: &str = "be.fuze.Settings";

/// What every row needs: the command, the last values it knows, and where to report an error.
pub struct Context {
    pub fuze: Fuze,
    values: RefCell<Json>,
    pub toasts: adw::ToastOverlay,
}

impl Context {
    /// Store a value; on failure tell the user and return false so the row can revert.
    pub fn store(&self, key: &str, value: &str) -> bool {
        match self.fuze.set(key, value) {
            Ok(()) => {
                self.reload();
                true
            }
            Err(message) => {
                self.toasts.add_toast(adw::Toast::new(&message));
                false
            }
        }
    }

    /// Show a failed command's message; success says nothing.
    pub fn report(&self, result: Result<(), String>) {
        if let Err(message) = result {
            self.toasts.add_toast(adw::Toast::new(&message));
        }
    }

    /// Run a subcommand; on failure tell the user and return false so the row can revert.
    pub fn call(&self, args: &[&str]) -> bool {
        self.fuze
            .call(args)
            .map_err(|message| self.report(Err(message)))
            .is_ok()
    }

    /// A subcommand's JSON; on failure tell the user and give nothing.
    pub fn fetch(&self, args: &[&str]) -> Option<Json> {
        self.fuze
            .json(args)
            .map_err(|message| self.report(Err(message)))
            .ok()
    }

    /// A subcommand's JSON list, empty when it fails (the user is told).
    pub fn list(&self, args: &[&str]) -> Vec<Json> {
        match self.fetch(args) {
            Some(Json::Array(items)) => items,
            _ => Vec::new(),
        }
    }

    /// Read the settings again: the shell, a schedule or a hand edit may have changed them.
    pub fn reload(&self) {
        match self.fuze.load() {
            Ok(all) => {
                glyph::set_tokens(lookup(&all, "theme.icon").cloned().unwrap_or_default());
                self.values.replace(all);
            }
            Err(message) => self.toasts.add_toast(adw::Toast::new(&message)),
        }
    }

    pub fn value(&self, key: &str) -> Json {
        lookup(&self.values.borrow(), key)
            .cloned()
            .unwrap_or(Json::Null)
    }
}

fn main() -> gtk::glib::ExitCode {
    // Used by test/unit.d/settings.sh to check every row against the shipped defaults.
    match std::env::args().nth(1).as_deref() {
        Some("--list-keys") => {
            pages::keys().for_each(|key| println!("{key}"));
            return gtk::glib::ExitCode::SUCCESS;
        }
        // Used by test/unit.d/i18n.sh: the texts held as data, the ones in tr("...") calls aside.
        Some("--list-strings") => {
            pages::strings()
                .chain(window::strings())
                .chain(users::strings())
                .for_each(|text| println!("{text}"));
            return gtk::glib::ExitCode::SUCCESS;
        }
        _ => {}
    }
    // `fuze-settings wifi` opens on that page, also when the window is already open (the bar's
    // shortcuts to Settings use it).
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gtk::gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    app.connect_startup(|app| {
        gtk::Widget::set_default_direction(
            if ::fuze::i18n::export()["metadata"]["direction"] == "rtl" {
                gtk::TextDirection::Rtl
            } else {
                gtk::TextDirection::Ltr
            },
        );
        appearance::watch_style(app);
        let style = gtk::CssProvider::new();
        style.load_from_string(include_str!("style.css"));
        gtk::style_context_add_provider_for_display(
            &gtk::gdk::Display::default().expect("a display"),
            &style,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    });
    app.connect_command_line(|app, line| {
        // Launched again while open: bring the window back instead of opening a second one.
        match app.active_window() {
            Some(window) => window.present(),
            None => build_window(app),
        }
        if let Some(page) = line.arguments().get(1).and_then(|arg| arg.to_str()) {
            window::show(page);
        }
        gtk::glib::ExitCode::SUCCESS
    });
    app.run()
}

fn build_window(app: &adw::Application) {
    let toasts = adw::ToastOverlay::new();
    // Each page reads the settings as it shows (window::refresh).
    let context = Rc::new(Context {
        fuze: Fuze::new(),
        values: RefCell::new(Json::Null),
        toasts: toasts.clone(),
    });
    context.reload();
    window::build(app, context, toasts);
}

/// Empty a page built from the system, before filling it again with what is there now.
pub fn clear(page: &adw::PreferencesPage) {
    fn collect(child: Option<gtk::Widget>, groups: &mut Vec<adw::PreferencesGroup>) {
        let mut child = child;
        while let Some(current) = child {
            match current.clone().downcast::<adw::PreferencesGroup>() {
                Ok(group) => groups.push(group),
                Err(other) => collect(other.first_child(), groups),
            }
            child = current.next_sibling();
        }
    }
    let mut groups = Vec::new();
    collect(page.first_child(), &mut groups);
    for group in groups {
        page.remove(&group);
    }
}

/// Run a `fuze` command off the main thread (joining a network or pairing takes seconds), then
/// fill the page again to show the system as it is now. `input` goes to the command's stdin.
pub fn run(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    args: &[impl AsRef<str>],
    input: Option<String>,
) {
    let args: Vec<String> = args.iter().map(|arg| arg.as_ref().to_owned()).collect();
    run_with(page, context, move |fuze| {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        match input {
            Some(input) => fuze.call_with_input(&args, &input),
            None => fuze.call(&args),
        }
    });
}

/// `run` for work of more than one command.
pub fn run_with(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    work: impl FnOnce(&Fuze) -> Result<(), String> + Send + 'static,
) {
    page.set_sensitive(false);
    let (page, after) = (page.clone(), context.clone());
    context.fuze.background(work, move |result| {
        after.report(result);
        page.set_sensitive(true);
        window::refresh(&page, &after);
    });
}

fn build_page(page: &adw::PreferencesPage, groups: &[pages::Group], context: &Rc<Context>) {
    for group in groups {
        let widget = adw::PreferencesGroup::builder()
            .title(tr(group.title))
            .build();
        for row in group.rows {
            widget.add(&build_row(row, context));
        }
        page.add(&widget);
    }
}

fn build_row(row: &'static Row, context: &Rc<Context>) -> gtk::Widget {
    let value = context.value(row.key);
    // Set while the app itself moves a widget back, so that move is not stored again.
    let reverting = Rc::new(Cell::new(false));
    match &row.control {
        Control::Switch | Control::SwitchOf(..) => {
            let (off, on) = match row.control {
                Control::SwitchOf(off, on) => (off, on),
                _ => ("false", "true"),
            };
            // Hyprland stores some as numbers (0, 1): compare as text.
            let active = value.as_bool().unwrap_or(false)
                || value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned)
                    == on;
            let switch = toggle::new(active, &context.value("theme"), {
                let context = context.clone();
                move |active| context.store(row.key, if active { on } else { off })
            });
            let widget = toggle::row(&tr(row.title), &switch);
            widget.set_subtitle(&tr(row.subtitle));
            widget.upcast()
        }
        Control::Choice(choices) => choice_row(
            row,
            context,
            choices
                .iter()
                .map(|(value, label)| ((*value).to_owned(), tr(label)))
                .collect(),
            None,
            // Judged on the source words, so a row keeps its shape in every language.
            controls::segmentable(&choices.iter().map(|(_, label)| *label).collect::<Vec<_>>()),
        ),
        Control::Accent(choices) => {
            let theme = context.value("theme");
            let names: Vec<&str> = choices.iter().map(|(name, _)| *name).collect();
            let labels: Vec<String> = choices.iter().map(|(_, label)| tr(label)).collect();
            let current = names.iter().position(|name| value == *name);
            // An accent with no color of its own (slate) is the text's, as the theme draws it.
            let color = move |index: usize, widget: &gtk::Widget| {
                let mode = if adw::StyleManager::default().is_dark() {
                    "dark"
                } else {
                    "light"
                };
                theme["accents"][names[index]][mode]["accent"]
                    .as_str()
                    .and_then(|hex| gtk::gdk::RGBA::parse(hex).ok())
                    .unwrap_or_else(|| widget.color())
            };
            let context = context.clone();
            let widget = rows::plain(&tr(row.title), Some(&tr(row.subtitle)));
            widget.add_suffix(&controls::swatches(&labels, color, current, move |index| {
                context.store(row.key, choices[index].0)
            }));
            widget.upcast()
        }
        Control::Language => choice_row(
            row,
            context,
            system::languages(context),
            Some(speak_again),
            false,
        ),
        Control::Shortcut => shortcut::row(row, context),
        Control::App(role) => app_row(row, role, context),
        Control::Slider { step } => {
            let (min, max) = pages::range(row.key);
            let widget = rows::plain(&tr(row.title), Some(&tr(row.subtitle)));
            let context = context.clone();
            let (level, scale) = controls::level(
                (min, max),
                *step,
                value.as_f64().unwrap_or(min),
                move |number| {
                    context.store(row.key, &number_text(number));
                },
            );
            widget.add_suffix(&level);
            widget.add_suffix(&scale);
            widget.upcast()
        }
        Control::Number { step } => {
            let (min, max) = pages::range(row.key);
            let widget = adw::SpinRow::with_range(min, max, *step);
            widget.set_title(&tr(row.title));
            widget.set_use_markup(false);
            widget.set_subtitle(&tr(row.subtitle));
            widget.set_value(value.as_f64().unwrap_or(min));
            let context = context.clone();
            let previous = Cell::new(widget.value());
            widget.connect_value_notify(move |widget| {
                if reverting.get() {
                    return;
                }
                let number = widget.value();
                if context.store(row.key, &number_text(number)) {
                    previous.set(number);
                } else {
                    reverting.set(true);
                    widget.set_value(previous.get());
                    reverting.set(false);
                }
            });
            widget.upcast()
        }
        Control::Text => {
            let widget = adw::EntryRow::builder()
                .title(tr(row.title))
                .use_markup(false)
                .text(value.as_str().unwrap_or_default())
                .show_apply_button(true)
                .build();
            let context = context.clone();
            widget.connect_apply(move |widget| {
                if !context.store(row.key, &widget.text()) {
                    widget.set_text(context.value(row.key).as_str().unwrap_or_default());
                }
            });
            widget.upcast()
        }
    }
}

fn choice_row(
    row: &'static Row,
    context: &Rc<Context>,
    choices: Vec<(String, String)>,
    after: Option<fn()>,
    side_by_side: bool,
) -> gtk::Widget {
    let value = context.value(row.key);
    let (stored, labels): (Vec<String>, Vec<String>) = choices.into_iter().unzip();
    // Choices store strings ("dwindle") or numbers (Hyprland's 0, 1, 2): compare as text.
    let stored_now = value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| value.to_string());
    let current = stored
        .iter()
        .position(|stored| *stored == stored_now)
        .ok_or(stored_now.as_str());
    let context = context.clone();
    let pick = move |index: usize| {
        let held = context.store(row.key, &stored[index]);
        if let (true, Some(after)) = (held, after) {
            gtk::glib::idle_add_local_once(after);
        }
        held
    };
    if side_by_side {
        let widget = rows::plain(&tr(row.title), Some(&tr(row.subtitle)));
        widget.add_suffix(&controls::segments(&labels, current.ok(), pick));
        return widget.upcast();
    }
    let widget = controls::combo(&tr(row.title), &labels, current, pick);
    widget.set_subtitle(&tr(row.subtitle));
    widget.upcast()
}

/// The interface language, once stored: every text of the window reads again in it, the window
/// built anew on the page that offers the language.
fn speak_again() {
    ::fuze::i18n::reload();
    let Some(app) = gtk::gio::Application::default().and_downcast::<adw::Application>() else {
        return;
    };
    let old = app.active_window();
    build_window(&app);
    if let Some(old) = old {
        old.close();
    }
    window::show("general");
}

/// A default app, picked from the installed ones; picking makes it the system's default too.
fn app_row(row: &'static Row, role: &'static str, context: &Rc<Context>) -> gtk::Widget {
    let apps = context.list(&["apps"]);
    let current = context.value(row.key);
    let current = text(&current).trim_end_matches(".desktop");
    let names: Vec<&str> = apps.iter().map(|app| text(&app["name"])).collect();
    let selected = apps
        .iter()
        .position(|app| text(&app["id"]) == current)
        .ok_or(current);
    let ids: Vec<String> = apps.iter().map(|app| text(&app["id"]).to_owned()).collect();
    let context = context.clone();
    let widget = controls::combo(&tr(row.title), &names, selected, move |index| {
        context.call(&["default-app", role, &ids[index]])
    });
    widget.set_subtitle(&tr(row.subtitle));
    widget.upcast()
}

pub fn text(value: &Json) -> &str {
    value.as_str().unwrap_or_default()
}

/// Integer settings refuse "35.0": whole numbers go without a decimal point, others rounded to the
/// hundredth (a slider's 0.15 arrives as 0.15000000000000002).
fn number_text(number: f64) -> String {
    if number.fract() == 0.0 {
        format!("{number:.0}")
    } else {
        format!("{:.2}", number).trim_end_matches('0').to_owned()
    }
}

#[cfg(test)]
mod slider_tests;
