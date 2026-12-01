//! The Users page: the people's accounts, renamed, given a picture, made administrators, given a
//! new password or deleted, through `fuze users` (AccountsService, with polkit asking an
//! administrator); and the fingerprints of the person using the computer (fprintd), when the
//! computer has a reader.

use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::controls::{CONFIRMED, confirm, fields, secret};
use crate::{Context, i18n::tr};

const AVATAR_SIZE: i32 = 36;

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let accounts = context.list(&["users", "list"]);
    let group = adw::PreferencesGroup::new();
    for account in &accounts {
        group.add(&account_row(page, context, account));
    }
    let add = crate::rows::add(&tr("Add a user…"));
    add.connect_activated({
        let (page, context) = (page.clone(), context.clone());
        move |row| add_dialog(row, &page, &context)
    });
    group.add(&add);
    page.add(&group);
    fingerprints(page, context);
}

/// The picture an account shows (its own, Didier by default), or its initials on the accent,
/// flat (style.css), when the file cannot be read.
pub fn avatar(name: &str, picture: &str) -> adw::Avatar {
    let avatar = adw::Avatar::new(AVATAR_SIZE, Some(name), true);
    if !picture.is_empty()
        && let Ok(texture) = gtk::gdk::Texture::from_filename(picture)
    {
        avatar.set_custom_image(Some(&texture));
    }
    avatar
}

fn account_row(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    account: &Json,
) -> adw::ExpanderRow {
    let login = account["login"].as_str().unwrap_or_default().to_owned();
    let name = account["name"].as_str().unwrap_or(&login).to_owned();
    let me = account["me"] == true;
    let mut subtitle = vec![login.clone()];
    if account["admin"] == true {
        subtitle.push(tr("Administrator"));
    }
    if me {
        subtitle.push(tr("You"));
    }
    let row = adw::ExpanderRow::builder()
        .title(&name)
        .subtitle(subtitle.join(" · "))
        .use_markup(false)
        .build();
    row.add_prefix(&avatar(
        &name,
        account["avatar"].as_str().unwrap_or_default(),
    ));

    let full_name = adw::EntryRow::builder()
        .title(tr("Full name"))
        .text(&name)
        .show_apply_button(true)
        .build();
    full_name.connect_apply({
        let (page, context, login) = (page.clone(), context.clone(), login.clone());
        move |entry| {
            crate::run(
                &page,
                &context,
                &["users", "rename", &login, &entry.text()],
                None,
            );
        }
    });
    row.add_row(&full_name);

    let picture = crate::rows::plain(&tr("Picture"), None);
    let choose = gtk::Button::builder()
        .label(tr("Choose…"))
        .valign(gtk::Align::Center)
        .build();
    choose.connect_clicked({
        let (page, context, login) = (page.clone(), context.clone(), login.clone());
        move |button| choose_picture(button, &page, &context, &login)
    });
    picture.add_suffix(&choose);
    if account["picture"]
        .as_str()
        .is_some_and(|path| !path.is_empty())
    {
        let remove = ["users", "picture", login.as_str(), ""];
        picture.add_suffix(&crate::app_list::button(
            page,
            context,
            &tr("Remove"),
            &remove,
        ));
    }
    row.add_row(&picture);

    let admin = crate::toggle::new(account["admin"] == true, &context.value("theme"), {
        let (page, context, login) = (page.clone(), context.clone(), login.clone());
        move |on| {
            let on = on.to_string();
            crate::run(&page, &context, &["users", "admin", &login, &on], None);
            true
        }
    });
    let admin = crate::toggle::row(&tr("Administrator"), &admin);
    admin.set_subtitle(&tr("Can install apps and change settings for everyone"));
    row.add_row(&admin);

    let password = adw::ButtonRow::builder()
        .title(tr("Change the password…"))
        .build();
    password.connect_activated({
        let (page, context, login, name) =
            (page.clone(), context.clone(), login.clone(), name.clone());
        move |row| {
            ask(row, &name, me, {
                let (page, context, login) = (page.clone(), context.clone(), login.clone());
                move |secret| {
                    crate::run(
                        &page,
                        &context,
                        &["users", "password", &login],
                        Some(secret),
                    )
                }
            })
        }
    });
    row.add_row(&password);

    if !me {
        let remove = adw::ButtonRow::builder()
            .title(tr("Delete this user…"))
            .css_classes(["destructive-action"])
            .build();
        remove.connect_activated({
            let (page, context, login, name) =
                (page.clone(), context.clone(), login.clone(), name.clone());
            move |row| {
                let dialog = confirm(
                    &tr("Delete this user?"),
                    &tr("Delete"),
                    adw::ResponseAppearance::Destructive,
                );
                dialog.set_body(&format!(
                    "{name}: {}",
                    tr("the account and all its files go away.")
                ));
                let (page, context, login) = (page.clone(), context.clone(), login.clone());
                dialog.connect_response(Some(CONFIRMED), move |_, _| {
                    crate::run(&page, &context, &["users", "remove", &login], None);
                });
                dialog.present(Some(row));
            }
        });
        row.add_row(&remove);
    }
    row
}

/// A password typed twice, after the current one for your own account (the login keyring changes
/// with it): `then` gets the current and the new one a line each, or the new one alone.
fn ask(over: &impl IsA<gtk::Widget>, body: &str, current: bool, then: impl Fn(String) + 'static) {
    let old = secret(&tr("Current password"));
    old.set_visible(current);
    let first = secret(&tr("Password"));
    let second = secret(&tr("Again"));
    let dialog = confirm(
        &tr("New password"),
        &tr("Change"),
        adw::ResponseAppearance::Suggested,
    );
    dialog.set_body(body);
    dialog.set_extra_child(Some(&fields(&[
        old.upcast_ref(),
        first.upcast_ref(),
        second.upcast_ref(),
    ])));
    dialog.set_response_enabled(CONFIRMED, false);
    let check = {
        let (dialog, old, first, second) =
            (dialog.clone(), old.clone(), first.clone(), second.clone());
        move || {
            let ok = (!current || !old.text().is_empty())
                && !first.text().is_empty()
                && first.text() == second.text();
            dialog.set_response_enabled(CONFIRMED, ok);
        }
    };
    old.connect_changed({
        let check = check.clone();
        move |_| check()
    });
    first.connect_changed({
        let check = check.clone();
        move |_| check()
    });
    second.connect_changed(move |_| check());
    dialog.connect_response(Some(CONFIRMED), move |_, _| {
        then(if current {
            format!("{}\n{}", old.text(), first.text())
        } else {
            first.text().into()
        });
    });
    dialog.present(Some(over));
}

fn add_dialog(over: &adw::ActionRow, page: &adw::PreferencesPage, context: &Rc<Context>) {
    let name = adw::EntryRow::builder().title(tr("Full name")).build();
    let login = adw::EntryRow::builder().title(tr("Login")).build();
    let password = secret(&tr("Password"));
    let again = secret(&tr("Again"));
    let admin = crate::toggle::new(false, &context.value("theme"), |_| true);
    let fields = fields(&[
        name.upcast_ref(),
        login.upcast_ref(),
        password.upcast_ref(),
        again.upcast_ref(),
        crate::toggle::row(&tr("Administrator"), &admin).upcast_ref(),
    ]);
    // The login follows the name until typed by hand: "Ada Lovelace" -> "ada".
    name.connect_changed({
        let login = login.clone();
        move |name| {
            let suggestion: String = name
                .text()
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_lowercase()
                .chars()
                .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                .collect();
            login.set_text(&suggestion);
        }
    });
    let dialog = confirm(
        &tr("New user"),
        &tr("Add"),
        adw::ResponseAppearance::Suggested,
    );
    dialog.set_extra_child(Some(&fields));
    dialog.set_response_enabled(CONFIRMED, false);
    let check = {
        let (dialog, name, login, password, again) = (
            dialog.clone(),
            name.clone(),
            login.clone(),
            password.clone(),
            again.clone(),
        );
        move || {
            let ok = !name.text().is_empty()
                && !login.text().is_empty()
                && !password.text().is_empty()
                && password.text() == again.text();
            dialog.set_response_enabled(CONFIRMED, ok);
        }
    };
    for entry in [
        &name.clone().upcast::<adw::EntryRow>(),
        &login.clone().upcast(),
        &password.clone().upcast(),
        &again.clone().upcast(),
    ] {
        let check = check.clone();
        entry.connect_changed(move |_| check());
    }
    let (page, context) = (page.clone(), context.clone());
    dialog.connect_response(Some(CONFIRMED), move |_, _| {
        let (login, name) = (login.text(), name.text());
        let mut command = vec!["users", "add", &login, &name];
        if admin.is_active() {
            command.push("--admin");
        }
        crate::run(&page, &context, &command, Some(password.text().into()));
    });
    dialog.present(Some(over));
}

fn choose_picture(
    button: &gtk::Button,
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    login: &str,
) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&tr("Pictures")));
    for mime in ["image/png", "image/jpeg"] {
        filter.add_mime_type(mime);
    }
    let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let dialog = gtk::FileDialog::builder()
        .title(tr("Choose a picture"))
        .filters(&filters)
        .initial_folder(&gtk::gio::File::for_path(
            crate::fuze::share_path().join("avatars"),
        ))
        .build();
    let window = button.root().and_downcast::<gtk::Window>();
    let (page, context, login) = (page.clone(), context.clone(), login.to_owned());
    dialog.open(
        window.as_ref(),
        None::<&gtk::gio::Cancellable>,
        move |chosen| {
            let Some(path) = chosen.ok().and_then(|file| file.path()) else {
                return;
            };
            let path = path.to_string_lossy();
            crate::run(&page, &context, &["users", "picture", &login, &path], None);
        },
    );
}

// MARK: Fingerprints

/// fprintd's finger names, as people say them.
const FINGERS: &[(&str, &str)] = &[
    ("right-index-finger", "Right index finger"),
    ("left-index-finger", "Left index finger"),
    ("right-thumb", "Right thumb"),
    ("left-thumb", "Left thumb"),
    ("right-middle-finger", "Right middle finger"),
    ("left-middle-finger", "Left middle finger"),
    ("right-ring-finger", "Right ring finger"),
    ("left-ring-finger", "Left ring finger"),
    ("right-little-finger", "Right little finger"),
    ("left-little-finger", "Left little finger"),
];

/// The finger names, for the translation check (i18n.sh).
pub fn strings() -> impl Iterator<Item = &'static str> {
    FINGERS.iter().map(|(_, label)| *label)
}

fn finger_label(finger: &str) -> String {
    FINGERS
        .iter()
        .find(|(name, _)| *name == finger)
        .map_or_else(|| finger.to_owned(), |(_, label)| tr(label))
}

/// Shown only on a computer with a reader: there is nothing to set up without one.
fn fingerprints(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let Ok(state) = context.fuze.json(&["users", "fingerprints", "list"]) else {
        return;
    };
    if state["reader"] != true {
        return;
    }
    let enrolled: Vec<String> = state["fingers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|finger| finger.as_str().map(str::to_owned))
        .collect();
    let group = adw::PreferencesGroup::builder()
        .title(tr("Fingerprints"))
        .description(tr("Unlock the computer with a finger"))
        .build();
    for finger in &enrolled {
        let row = crate::rows::plain(&finger_label(finger), None);
        let remove = ["users", "fingerprints", "remove", finger.as_str()];
        row.add_suffix(&crate::app_list::button(
            page,
            context,
            &tr("Remove"),
            &remove,
        ));
        group.add(&row);
    }
    let free: Vec<&'static (&'static str, &'static str)> = FINGERS
        .iter()
        .filter(|(name, _)| !enrolled.iter().any(|finger| finger == name))
        .collect();
    if !free.is_empty() {
        let add = crate::rows::add(&tr("Add a fingerprint…"));
        add.connect_activated({
            let (page, context) = (page.clone(), context.clone());
            move |row| enroll_dialog(row, &page, &context, free.clone())
        });
        group.add(&add);
    }
    page.add(&group);
}

/// Pick a finger, then touch the reader until fprintd has enough of it.
fn enroll_dialog(
    over: &adw::ActionRow,
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    free: Vec<&'static (&'static str, &'static str)>,
) {
    let labels: Vec<String> = free.iter().map(|(_, label)| tr(label)).collect();
    let finger = crate::controls::combo(&tr("Finger"), &labels, Ok(0), |_| true);
    let dialog = confirm(
        &tr("New fingerprint"),
        &tr("Start"),
        adw::ResponseAppearance::Suggested,
    );
    dialog.set_extra_child(Some(&fields(&[finger.upcast_ref()])));
    let (over_widget, page, context) = (over.clone(), page.clone(), context.clone());
    dialog.connect_response(Some(CONFIRMED), move |_, _| {
        if let Some((name, _)) = free.get(finger.selected() as usize) {
            touching(&over_widget, &page, &context, name);
        }
    });
    dialog.present(Some(over));
}

/// The enrolling view: what to do next, until fprintd is done.
fn touching(
    over: &adw::ActionRow,
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    finger: &str,
) {
    let progress = gtk::Label::builder()
        .label(tr("Touch the reader with your finger"))
        .wrap(true)
        .justify(gtk::Justification::Center)
        .css_classes(["title-4"])
        .build();
    let dialog = crate::controls::notice(&finger_label(finger), &tr("Cancel"));
    dialog.set_extra_child(Some(&progress));
    let process = match context.fuze.spawn(
        &["users", "fingerprints", "enroll", finger],
        gtk::gio::SubprocessFlags::STDOUT_PIPE,
    ) {
        Ok(process) => process,
        Err(message) => {
            progress.set_label(&message);
            dialog.present(Some(over));
            return;
        }
    };
    let lines = gtk::gio::DataInputStream::new(&process.stdout_pipe().expect("piped"));
    gtk::glib::spawn_future_local({
        let (dialog, progress, page, context) = (
            dialog.clone(),
            progress.clone(),
            page.clone(),
            context.clone(),
        );
        async move {
            let mut touches = 0;
            while let Ok(Some(line)) = lines
                .read_line_utf8_future(gtk::glib::Priority::DEFAULT)
                .await
            {
                if line.starts_with("stage") {
                    touches += 1;
                }
                progress.set_label(&event_text(&line, touches));
            }
            // The end: fprintd is done, one way or the other.
            dialog.set_response_label("close", &tr("Close"));
            crate::window::refresh(&page, &context);
        }
    });
    let (page, context) = (page.clone(), context.clone());
    dialog.connect_response(None, move |_, _| {
        process.force_exit();
        crate::window::refresh(&page, &context);
    });
    dialog.present(Some(over));
}

/// What a line from `fuze users fingerprints enroll` tells the person.
fn event_text(event: &str, touches: u32) -> String {
    match event
        .split_once(' ')
        .map_or((event, ""), |(kind, reason)| (kind, reason))
    {
        ("stage", _) => format!("{} ({touches})", tr("Again, a little differently")),
        ("done", _) => tr("Fingerprint added"),
        ("retry", "finger-not-centered") => tr("Center your finger on the reader"),
        ("retry", "swipe-too-short") => tr("Swipe more slowly"),
        ("retry", _) => tr("Lift your finger and touch again"),
        (_, "duplicate") => tr("This finger is already enrolled"),
        _ => tr("The fingerprint was not added"),
    }
}
