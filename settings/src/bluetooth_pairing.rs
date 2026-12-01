//! Pairing stays in fuze; the dialog only displays requests and sends the user's answer.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use serde_json::{Value as Json, json};

use crate::controls::CONFIRMED;
use crate::{Context, i18n::tr};

type Dialog = Rc<RefCell<Option<(adw::AlertDialog, Rc<Cell<bool>>)>>>;

pub fn connect(page: &adw::PreferencesPage, context: &Rc<Context>, address: &str, name: &str) {
    let process = match context.fuze.spawn(
        &["bluetooth", "connect", address, "--json"],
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
    let input = process.stdin_pipe().expect("stdin pipe requested");
    let output =
        gtk::gio::DataInputStream::new(&process.stdout_pipe().expect("stdout pipe requested"));
    let errors =
        gtk::gio::DataInputStream::new(&process.stderr_pipe().expect("stderr pipe requested"));
    let dialog: Dialog = Rc::new(RefCell::new(None));
    let (page, context, name) = (page.clone(), context.clone(), name.to_owned());
    page.set_sensitive(false);
    gtk::glib::spawn_future_local(async move {
        loop {
            match output.read_line_future(gtk::glib::Priority::DEFAULT).await {
                Ok(Some(line)) => match serde_json::from_slice::<Json>(&line) {
                    Ok(event) => show(&page, &name, &event, &input, &dialog),
                    Err(error) => {
                        context.report(Err(error.to_string()));
                        break;
                    }
                },
                Ok(None) => break,
                Err(error) => {
                    context.report(Err(error.to_string()));
                    break;
                }
            }
        }
        close(&dialog);
        let _ = input.close(gtk::gio::Cancellable::NONE);
        let mut message = String::new();
        while let Ok(Some(line)) = errors.read_line_future(gtk::glib::Priority::DEFAULT).await {
            message.push_str(&String::from_utf8_lossy(&line));
            message.push('\n');
        }
        if let Err(error) = process.wait_future().await {
            context.report(Err(error.to_string()));
        } else if !process.is_successful() {
            context.report(Err(crate::fuze::message(&message)));
        }
        page.set_sensitive(true);
        crate::window::refresh(&page, &context);
    });
}

fn close(current: &Dialog) {
    if let Some((dialog, closing)) = current.borrow_mut().take() {
        closing.set(true);
        dialog.close();
    }
}

fn show(
    page: &adw::PreferencesPage,
    name: &str,
    event: &Json,
    input: &gtk::gio::OutputStream,
    current: &Dialog,
) {
    let kind = event["event"].as_str().unwrap_or_default();
    if kind == "display_code"
        && let Some((dialog, _)) = current.borrow().as_ref()
        && dialog.heading().as_deref()
            == Some(tr("Type this code on the Bluetooth keyboard, then press Enter").as_str())
    {
        dialog.set_body(&format!(
            "{}\n{}",
            name,
            event["code"].as_str().unwrap_or_default()
        ));
        return;
    }
    close(current);
    // Pairing without a code only waits: the device's row already says it is connecting.
    if matches!(kind, "complete" | "cancel" | "pairing") {
        return;
    }
    let entry = crate::controls::secret(&tr("Code"));
    entry.set_max_length(if kind == "request_passkey" { 6 } else { 16 });
    if kind == "request_passkey" {
        entry.set_input_purpose(gtk::InputPurpose::Digits);
    }
    let heading = match kind {
        "request_pin" => tr("Bluetooth PIN"),
        "request_passkey" => tr("Bluetooth passkey"),
        "confirm" => tr("Confirm this code on both devices"),
        "display_code" => tr("Type this code on the Bluetooth keyboard, then press Enter"),
        _ => return,
    };
    let dialog = if kind == "display_code" {
        crate::controls::notice(&heading, &tr("Cancel"))
    } else {
        crate::controls::confirm(&heading, &tr("Connect"), adw::ResponseAppearance::Suggested)
    };
    dialog.set_body(&match event["code"].as_str() {
        Some(code) => format!("{name}\n{code}"),
        None => name.to_owned(),
    });
    if kind == "request_pin" || kind == "request_passkey" {
        dialog.set_extra_child(Some(&crate::controls::fields(&[entry.upcast_ref()])));
        dialog.set_response_enabled(CONFIRMED, false);
        entry.connect_changed({
            let (dialog, numeric) = (dialog.clone(), kind == "request_passkey");
            move |entry| {
                let text = entry.text();
                dialog.set_response_enabled(
                    CONFIRMED,
                    !text.is_empty()
                        && text.is_ascii()
                        && (!numeric || text.bytes().all(|digit| digit.is_ascii_digit())),
                );
            }
        });
    }
    let closing = Rc::new(Cell::new(false));
    let response_entry = entry.clone();
    dialog.connect_response(None, {
        let (input, id, confirm, closing) = (input.clone(), event["id"].clone(), kind == "confirm", closing.clone());
        move |_, response| {
            if closing.get() { return; }
            let answer = if response == CONFIRMED {
                json!({"id":id,"value":if confirm { Json::Bool(true) } else { Json::String(response_entry.text().into()) }})
            } else { json!({"cancel":true}) };
            let _ = input.write_all(format!("{answer}\n").as_bytes(), gtk::gio::Cancellable::NONE);
        }
    });
    *current.borrow_mut() = Some((dialog.clone(), closing));
    dialog.present(Some(page));
    if kind == "request_pin" || kind == "request_passkey" {
        entry.grab_focus();
    }
}
