use adw::prelude::*;
use fuze::tr as trf;
use fuze_settings::{
    controls,
    fuze::{Fuze, lookup},
    i18n::tr,
};
use serde_json::{Value as Json, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct App {
    fuze: Fuze,
    window: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    list: gtk::ListBox,
    detail: adw::PreferencesPage,
    search: gtk::SearchEntry,
    status: gtk::Label,
    contacts: RefCell<Vec<Json>>,
    shown: RefCell<Vec<Json>>,
    accounts: RefCell<Vec<Json>>,
    busy: Cell<bool>,
    needs_sync: Cell<bool>,
}
fn main() -> gtk::glib::ExitCode {
    let application = adw::Application::builder()
        .application_id("be.fuze.Contacts")
        .build();
    application.connect_startup(|_| {
        gtk::Widget::set_default_direction(
            if fuze::i18n::export()["metadata"]["direction"] == "rtl" {
                gtk::TextDirection::Rtl
            } else {
                gtk::TextDirection::Ltr
            },
        );
    });
    application.connect_activate(|application| {
        if let Some(window) = application.active_window() {
            window.present();
            return;
        }
        let fuze = Fuze::new();
        let theme = fuze.load().unwrap_or_else(|_| json!({}));
        let size = |key| lookup(&theme, key).and_then(Json::as_i64).unwrap_or(0) as i32;
        let window = adw::ApplicationWindow::builder()
            .application(application)
            .title(tr("Contacts"))
            .default_width(size("theme.contacts.window_width"))
            .default_height(size("theme.contacts.window_height"))
            .build();
        let toasts = adw::ToastOverlay::new();
        window.set_content(Some(&toasts));
        let view = adw::ToolbarView::new();
        toasts.set_child(Some(&view));
        let header = adw::HeaderBar::new();
        view.add_top_bar(&header);
        let add = gtk::Button::with_label(&tr("New contact"));
        header.pack_start(&add);
        let refresh = gtk::Button::with_label(&tr("Synchronize now"));
        header.pack_end(&refresh);
        let settings = gtk::Button::with_label(&tr("Accounts"));
        header.pack_end(&settings);
        settings.connect_clicked(|_| {
            let _ = std::process::Command::new("fuze-settings")
                .arg("accounts")
                .spawn();
        });
        let body = gtk::Paned::new(gtk::Orientation::Horizontal);
        body.set_position(size("theme.contacts.sidebar_width"));
        view.set_content(Some(&body));
        let sidebar = gtk::Box::new(gtk::Orientation::Vertical, size("theme.contacts.gap"));
        sidebar.set_width_request(size("theme.contacts.sidebar_width"));
        let search = gtk::SearchEntry::new();
        search.set_margin_start(size("theme.contacts.gap"));
        search.set_margin_end(size("theme.contacts.gap"));
        search.set_placeholder_text(Some(&tr("Search")));
        sidebar.append(&search);
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::Single);
        let scroll = gtk::ScrolledWindow::builder()
            .child(&list)
            .vexpand(true)
            .build();
        sidebar.append(&scroll);
        body.set_start_child(Some(&sidebar));
        let detail = adw::PreferencesPage::new();
        body.set_end_child(Some(&detail));
        let status = gtk::Label::builder().wrap(true).xalign(0.0).build();
        status.set_margin_start(size("theme.contacts.gap"));
        status.set_margin_end(size("theme.contacts.gap"));
        status.set_margin_bottom(size("theme.contacts.gap"));
        view.add_bottom_bar(&status);
        let app = Rc::new(App {
            fuze,
            window,
            toasts,
            list,
            detail,
            search,
            status,
            contacts: RefCell::new(Vec::new()),
            shown: RefCell::new(Vec::new()),
            accounts: RefCell::new(Vec::new()),
            busy: Cell::new(false),
            needs_sync: Cell::new(true),
        });
        app.search.connect_search_changed({
            let app = app.clone();
            move |_| app.filter()
        });
        app.list.connect_row_selected({
            let app = app.clone();
            move |_, row| {
                if let Some(row) = row {
                    let contact = app.shown.borrow().get(row.index() as usize).cloned();
                    if let Some(contact) = contact {
                        app.form(Some(contact));
                    }
                }
            }
        });
        add.connect_clicked({
            let app = app.clone();
            move |_| app.form(None)
        });
        refresh.connect_clicked({
            let app = app.clone();
            move |_| app.load(true)
        });
        app.window.present();
        app.load(false);
    });
    application.run()
}
impl App {
    fn load(self: &Rc<Self>, sync: bool) {
        if self.busy.replace(true) {
            return;
        }
        self.status.set_text(&tr("Synchronizing…"));
        let app = self.clone();
        let fuze = self.fuze.clone();
        let stale = sync && self.needs_sync.replace(false);
        gtk::glib::spawn_future_local(async move {
            let result = gtk::gio::spawn_blocking(move || {
                let error = if sync {
                    let mut args = vec!["accounts", "sync", "--json"];
                    if stale {
                        args.push("--if-stale");
                    }
                    fuze.call(&args).err()
                } else {
                    None
                };
                fuze.json(&["contacts", "list", "--json"])
                    .map(|data| (data, error))
            })
            .await
            .unwrap_or_else(|_| Err(tr("The command stopped unexpectedly")));
            app.busy.set(false);
            match result {
                Ok((data, error)) => {
                    app.contacts
                        .replace(data["contacts"].as_array().cloned().unwrap_or_default());
                    app.accounts
                        .replace(data["accounts"].as_array().cloned().unwrap_or_default());
                    let failures = data["accounts"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|a| a["error"].as_str())
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>();
                    app.status.set_text(&if let Some(error) = error {
                        error
                    } else if !failures.is_empty() {
                        failures.join(" · ")
                    } else if app.accounts.borrow().is_empty() {
                        tr("Enable Contacts in Accounts")
                    } else {
                        data["accounts"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|account| account["synced_at"].as_i64())
                            .min()
                            .and_then(|time| gtk::glib::DateTime::from_unix_local(time).ok())
                            .and_then(|date| date.format("%x %X").ok())
                            .map(|date| trf!("Last synchronization: {date}", date))
                            .unwrap_or_else(|| tr("Not synchronized"))
                    });
                    app.filter();
                    if !sync && app.needs_sync.get() {
                        app.load(true);
                    }
                }
                Err(error) => app.status.set_text(&error),
            }
        });
    }
    fn filter(self: &Rc<Self>) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let query = self.search.text().to_lowercase();
        let mut shown = self
            .contacts
            .borrow()
            .iter()
            .filter(|c| {
                ["name", "email", "phone"].iter().any(|key| {
                    c[key]
                        .as_str()
                        .unwrap_or_default()
                        .to_lowercase()
                        .contains(&query)
                })
            })
            .cloned()
            .collect::<Vec<_>>();
        shown.sort_by_key(|c| c["name"].as_str().unwrap_or_default().to_lowercase());
        self.shown.replace(shown.clone());
        for contact in &shown {
            let unnamed = tr("Unnamed contact");
            let row = fuze_settings::rows::plain(
                contact["name"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&unnamed),
                contact["email"].as_str(),
            );
            self.list.append(&row);
        }
        if let Some(row) = self.list.row_at_index(0) {
            self.list.select_row(Some(&row));
        } else {
            self.form(None);
        }
    }
    fn form(self: &Rc<Self>, contact: Option<Json>) {
        clear_groups(&self.detail);
        let group = adw::PreferencesGroup::builder()
            .title(if contact.is_some() {
                tr("Contact")
            } else {
                tr("New contact")
            })
            .build();
        self.detail.add(&group);
        let accounts = self.accounts.borrow().clone();
        if accounts.is_empty() {
            group.set_description(Some(&tr("Enable Contacts in Accounts")));
            return;
        }
        let labels = accounts
            .iter()
            .map(|a| {
                let provider = if a["provider"] == "google" {
                    tr("Google")
                } else {
                    tr("iCloud")
                };
                trf!(
                    "{email} ({provider})",
                    email = a["email"].as_str().unwrap_or_default(),
                    provider = provider
                )
            })
            .collect::<Vec<_>>();
        // A new contact goes to the first account unless another is picked.
        let selected = contact.as_ref().map_or(Ok(0), |contact| {
            let account = contact["account"].as_str().unwrap_or_default();
            accounts
                .iter()
                .position(|a| a["id"] == account)
                .ok_or(account)
        });
        let selector = controls::combo(&tr("Account"), &labels, selected, |_| true);
        selector.set_sensitive(contact.is_none());
        group.add(&selector);
        let mut entries = Vec::new();
        for (key, label) in [
            ("given_name", tr("First name")),
            ("family_name", tr("Last name")),
            ("email", tr("Email address")),
            ("phone", tr("Phone number")),
        ] {
            let entry = adw::EntryRow::builder()
                .title(label)
                .text(
                    contact
                        .as_ref()
                        .and_then(|c| c[key].as_str())
                        .unwrap_or_default(),
                )
                .build();
            group.add(&entry);
            entries.push((key, entry));
        }
        let save = gtk::Button::builder()
            .label(tr("Save"))
            .css_classes(["suggested-action"])
            .build();
        group.add(&save);
        save.connect_clicked({
            let (app, contact) = (self.clone(), contact.clone());
            move |_| {
                if app.busy.get() {
                    return;
                }
                let Some(account) = accounts
                    .get(selector.selected() as usize)
                    .and_then(|a| a["id"].as_str())
                else {
                    return;
                };
                let fields = entries
                    .iter()
                    .map(|(key, entry)| (key.to_string(), json!(entry.text().as_str())))
                    .collect::<serde_json::Map<_, _>>();
                let mut command = vec![
                    "contacts".into(),
                    "save".into(),
                    account.to_owned(),
                    "--json".into(),
                ];
                if let Some(contact) = &contact {
                    command.extend([
                        "--id".into(),
                        contact["id"].as_str().unwrap_or_default().into(),
                        "--etag".into(),
                        contact["etag"].as_str().unwrap_or_default().into(),
                    ]);
                }
                app.execute(command, Some(Json::Object(fields).to_string()));
            }
        });
        if let Some(contact) = contact {
            let delete = gtk::Button::builder()
                .label(tr("Delete contact"))
                .css_classes(["destructive-action"])
                .build();
            group.add(&delete);
            delete.connect_clicked({
                let app = self.clone();
                move |_| {
                    let dialog = controls::confirm(
                        &tr("Delete this contact?"),
                        &tr("Delete"),
                        adw::ResponseAppearance::Destructive,
                    );
                    dialog.set_body(&tr("This also deletes it from the connected account"));
                    let (app, contact) = (app.clone(), contact.clone());
                    gtk::glib::spawn_future_local(async move {
                        if dialog.choose_future(Some(&app.window)).await.as_str()
                            == controls::CONFIRMED
                        {
                            app.execute(
                                vec![
                                    "contacts".into(),
                                    "delete".into(),
                                    contact["account"].as_str().unwrap_or_default().into(),
                                    contact["id"].as_str().unwrap_or_default().into(),
                                    contact["etag"].as_str().unwrap_or_default().into(),
                                    "--json".into(),
                                ],
                                None,
                            );
                        }
                    });
                }
            });
        }
    }
    fn execute(self: &Rc<Self>, command: Vec<String>, input: Option<String>) {
        if self.busy.replace(true) {
            return;
        }
        self.detail.set_sensitive(false);
        let app = self.clone();
        let work = move |fuze: &Fuze| {
            let args = command.iter().map(String::as_str).collect::<Vec<_>>();
            match input {
                Some(input) => fuze.call_with_input(&args, &input),
                None => fuze.call(&args),
            }
        };
        self.fuze.background(work, move |result| {
            app.detail.set_sensitive(true);
            app.busy.set(false);
            match result {
                Ok(()) => app.load(false),
                Err(error) => {
                    app.status.set_text(&error);
                    app.toasts.add_toast(adw::Toast::new(&error));
                }
            }
        });
    }
}
fn clear_groups(page: &adw::PreferencesPage) {
    fn collect(widget: Option<gtk::Widget>, groups: &mut Vec<adw::PreferencesGroup>) {
        let mut child = widget;
        while let Some(current) = child {
            if let Ok(group) = current.clone().downcast::<adw::PreferencesGroup>() {
                groups.push(group);
            } else {
                collect(current.first_child(), groups);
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
