use crate::{Context, i18n::tr};
use ::fuze::tr as trf;
use adw::prelude::*;
use serde_json::Value as Json;
use std::rc::Rc;

pub const ENTRY: crate::window::Entry = crate::window::custom(
    "accounts",
    "Accounts",
    "users",
    crate::window::Content::Page(fill),
    &["Calendars", "Contacts"],
);

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let Some(listing) = context.fetch(&["accounts", "list", "--json"]) else {
        return;
    };
    let add = adw::PreferencesGroup::new();
    let row = crate::rows::plain(&tr("Add an account"), None);
    for (provider, label) in [("google", tr("Google")), ("icloud", tr("iCloud"))] {
        let button = gtk::Button::builder()
            .label(label)
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();
        button.connect_clicked({
            let (page, context) = (page.clone(), context.clone());
            move |_| connect(&page, &context, provider, None)
        });
        row.add_suffix(&button);
    }
    add.add(&row);
    page.add(&add);
    for account in listing["accounts"].as_array().into_iter().flatten() {
        account_group(page, context, account);
    }
    let refresh = gtk::Button::with_label(&tr("Synchronize now"));
    refresh.connect_clicked({
        let (page, context) = (page.clone(), context.clone());
        move |_| crate::run(&page, &context, &["accounts", "sync", "--json"], None)
    });
    add.add(&refresh);
    let installed = gtk::glib::find_program_in_path("fuze-contacts").is_some();
    let contacts = gtk::Button::with_label(&if installed {
        tr("Open Contacts")
    } else {
        tr("Install Contacts")
    });
    contacts.connect_clicked({
        let (page, context) = (page.clone(), context.clone());
        move |_| {
            if !installed {
                crate::run(&page, &context, &["contacts", "install", "--json"], None);
            } else if let Err(error) = std::process::Command::new("fuze-contacts").spawn() {
                context.report(Err(trf!("Cannot open Contacts: {error}", error)));
            }
        }
    });
    add.add(&contacts);
    let file = gtk::Button::builder()
        .label(tr("Open the file"))
        .css_classes(["flat"])
        .build();
    file.connect_clicked({
        let (page, context) = (page.clone(), context.clone());
        move |_| crate::run(&page, &context, &["accounts", "open-file", "--json"], None)
    });
    add.add(&file);
}
fn account_group(page: &adw::PreferencesPage, context: &Rc<Context>, account: &Json) {
    let id = account["id"].as_str().unwrap_or_default().to_owned();
    let group = adw::PreferencesGroup::builder()
        .title(account["email"].as_str().unwrap_or_default())
        .build();
    let provider = if account["provider"] == "google" {
        tr("Google")
    } else {
        tr("iCloud")
    };
    let status = crate::rows::plain(&provider, None);
    let cache = &account["cache"];
    status.set_subtitle(
        &if let Some(error) = cache["error"].as_str().filter(|s| !s.is_empty()) {
            trf!("Synchronization failed: {error}", error)
        } else if let Some(time) = cache["synced_at"].as_i64() {
            gtk::glib::DateTime::from_unix_local(time)
                .and_then(|d| d.format("%x %X"))
                .map(|date| trf!("Last synchronization: {date}", date))
                .unwrap_or_default()
        } else {
            tr("Not synchronized")
        },
    );
    let reconnect = gtk::Button::builder()
        .label(tr("Reconnect"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();
    reconnect.connect_clicked({
        let (page, context, account) = (page.clone(), context.clone(), account.clone());
        move |_| {
            connect(
                &page,
                &context,
                if account["provider"] == "google" {
                    "google"
                } else {
                    "icloud"
                },
                Some(&account),
            )
        }
    });
    status.add_suffix(&reconnect);
    let disconnect = gtk::Button::builder()
        .label(tr("Disconnect"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();
    disconnect.connect_clicked({
        let (page, context, id, apple) = (
            page.clone(),
            context.clone(),
            id.clone(),
            account["provider"] == "icloud",
        );
        move |_| {
            if apple {
                context.toasts.add_toast(adw::Toast::new(&tr(
                    "Revoke the app-specific password on your Apple Account",
                )));
            }
            crate::run(
                &page,
                &context,
                &["accounts", "disconnect", &id, "--json"],
                None,
            );
        }
    });
    status.add_suffix(&disconnect);
    group.add(&status);
    for (key, label) in [("calendars", tr("Calendars")), ("contacts", tr("Contacts"))] {
        let switch = crate::toggle::new(account[key] == true, &context.value("theme"), {
            let (page, context, id, account) =
                (page.clone(), context.clone(), id.clone(), account.clone());
            move |on| {
                if on && account["provider"] == "google" {
                    let mut account = account.clone();
                    account[key] = serde_json::json!(true);
                    connect(&page, &context, "google", Some(&account));
                    return false;
                }
                let (flag, on) = (format!("--{key}"), on.to_string());
                crate::run(
                    &page,
                    &context,
                    &["accounts", "set", &id, &flag, &on, "--json"],
                    None,
                );
                true
            }
        });
        switch.set_tooltip_text(Some(&label));
        group.add(&crate::toggle::row(&label, &switch));
    }
    if account["calendars"] == true {
        let calendars = cache["calendars"].as_array().cloned().unwrap_or_default();
        let mut checks = Vec::new();
        for calendar in &calendars {
            let cid = calendar["id"].as_str().unwrap_or_default().to_owned();
            let selected = account["selection_set"] != true
                || account["visible"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v == &cid));
            let check = gtk::CheckButton::builder().active(selected).build();
            check.set_tooltip_text(Some(calendar["name"].as_str().unwrap_or_default()));
            let row = crate::rows::plain(calendar["name"].as_str().unwrap_or_default(), None);
            row.add_suffix(&check);
            row.set_activatable_widget(Some(&check));
            checks.push((cid, check.clone()));
            group.add(&row);
        }
        for (_, check) in &checks {
            check.connect_toggled({
                let (page, context, id) = (page.clone(), context.clone(), id.clone());
                let checks: Vec<_> = checks
                    .iter()
                    .map(|(id, check)| (id.clone(), check.downgrade()))
                    .collect();
                move |_| {
                    let mut command = vec!["accounts", "select", &id];
                    command.extend(
                        checks
                            .iter()
                            .filter(|(_, c)| c.upgrade().is_some_and(|c| c.is_active()))
                            .map(|(id, _)| id.as_str()),
                    );
                    command.push("--json");
                    crate::run(&page, &context, &command, None);
                }
            });
        }
    }
    page.add(&group);
}
fn connect(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    provider: &'static str,
    account: Option<&Json>,
) {
    let dialog = adw::Dialog::builder()
        .title(tr("Connect an account"))
        .build();
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    let content = adw::PreferencesPage::new();
    let group = adw::PreferencesGroup::new();
    content.add(&group);
    let email = adw::EntryRow::builder()
        .title(tr("Email address"))
        .text(
            account
                .and_then(|a| a["email"].as_str())
                .unwrap_or_default(),
        )
        .build();
    let password = crate::controls::secret(&tr("App-specific password"));
    if provider == "icloud" {
        group.add(&email);
        group.add(&password);
        group.add(&gtk::LinkButton::with_label(
            "https://account.apple.com/account/manage",
            &tr("Create an app-specific password"),
        ));
    }
    let calendars = crate::toggle::new(
        account.is_none_or(|a| a["calendars"] == true),
        &context.value("theme"),
        |_| true,
    );
    let contacts = crate::toggle::new(
        account.is_some_and(|a| a["contacts"] == true),
        &context.value("theme"),
        |_| true,
    );
    group.add(&crate::toggle::row(&tr("Calendars"), &calendars));
    group.add(&crate::toggle::row(&tr("Contacts"), &contacts));
    let submit = gtk::Button::builder()
        .label(tr("Connect"))
        .css_classes(["suggested-action"])
        .build();
    group.add(&submit);
    let pending = Rc::new(std::cell::RefCell::new(None::<gtk::gio::Subprocess>));
    dialog.connect_closed({
        let pending = pending.clone();
        move |_| {
            if let Some(process) = pending.borrow_mut().take() {
                process.force_exit();
            }
        }
    });
    submit.connect_clicked({
        let content = content.clone();
        let (page, context, dialog, account) = (
            page.clone(),
            context.clone(),
            dialog.clone(),
            account.cloned(),
        );
        move |_| {
            if pending.borrow().is_some() {
                return;
            }
            if provider == "icloud"
                && (email.text().trim().is_empty() || password.text().trim().is_empty())
            {
                return;
            }
            let (calendars, contacts, address) = (
                calendars.is_active().to_string(),
                contacts.is_active().to_string(),
                email.text(),
            );
            let mut command = vec![
                "accounts",
                "connect",
                provider,
                "--calendars",
                &calendars,
                "--contacts",
                &contacts,
            ];
            if let Some(account) = &account {
                command.extend(["--account", account["id"].as_str().unwrap_or_default()]);
            }
            let input = if provider == "icloud" {
                command.extend(["--email", address.trim()]);
                Some(password.text().to_string())
            } else {
                None
            };
            command.push("--json");
            password.set_text("");
            let process = match context.fuze.spawn(
                &command,
                gtk::gio::SubprocessFlags::STDIN_PIPE
                    | gtk::gio::SubprocessFlags::STDOUT_PIPE
                    | gtk::gio::SubprocessFlags::STDERR_PIPE,
            ) {
                Ok(process) => process,
                Err(error) => {
                    context.report(Err(error));
                    return;
                }
            };
            pending.replace(Some(process.clone()));
            content.remove(&group);
            let progress = adw::PreferencesGroup::new();
            let waiting = if provider == "google" {
                tr("Complete the connection in your browser")
            } else {
                tr("iCloud")
            };
            let status = crate::rows::plain(&tr("Connecting…"), Some(&waiting));
            progress.add(&status);
            let cancel = gtk::Button::with_label(&tr("Cancel"));
            cancel.connect_clicked({
                let dialog = dialog.clone();
                move |_| {
                    dialog.close();
                }
            });
            progress.add(&cancel);
            content.add(&progress);
            let (pending, dialog, page, context) = (
                pending.clone(),
                dialog.clone(),
                page.clone(),
                context.clone(),
            );
            let owner = process.identifier().map(|id| id.to_string());
            gtk::glib::spawn_future_local(async move {
                let result = process.communicate_utf8_future(input).await;
                if pending.borrow_mut().take().is_none() {
                    if provider == "google"
                        && let Some(owner) = owner
                    {
                        let finish = format!(
                            "fuze.pads.finish_authentication({})",
                            serde_json::to_string(&owner).unwrap()
                        );
                        let _ = std::process::Command::new("hyprctl")
                            .args(["eval", &finish])
                            .status();
                    }
                    return;
                }
                let result = match result {
                    Ok(_) if process.is_successful() => Ok(()),
                    Ok((_, error)) => Err(crate::fuze::message(&error.unwrap_or_default())),
                    Err(error) => Err(error.to_string()),
                };
                dialog.close();
                if let Some(window) = page.root().and_downcast::<gtk::Window>() {
                    window.present();
                }
                context.report(result);
                crate::window::refresh(&page, &context);
            });
        }
    });
    view.set_content(Some(&content));
    dialog.set_child(Some(&view));
    dialog.present(Some(page));
}
