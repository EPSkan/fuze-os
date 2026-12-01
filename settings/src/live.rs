//! Pages that show the system live, and the details of what they list.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

use crate::Context;
use crate::i18n::tr;

/// A page shows what is there now: built again each time it shows and, for the system pages that
/// change by themselves (networks in range, devices nearby, screens plugged in), each time
/// `fuze … watch` says so.
pub fn follow(page: &adw::PreferencesPage, id: &str, context: &Rc<Context>) {
    let domain = match id {
        "wifi" | "network" => Some("network"),
        "bluetooth" => Some("bluetooth"),
        "displays" => Some("displays"),
        _ => None,
    };
    let watcher: Rc<RefCell<Option<gtk::gio::Subprocess>>> = Rc::default();
    page.connect_map({
        let (context, watcher) = (context.clone(), watcher.clone());
        move |page| {
            crate::window::refresh(page, &context);
            let Some(domain) = domain else { return };
            let flags =
                gtk::gio::SubprocessFlags::STDIN_PIPE | gtk::gio::SubprocessFlags::STDOUT_PIPE;
            let process = match context.fuze.spawn(&[domain, "watch"], flags) {
                Ok(process) => process,
                Err(message) => return context.report(Err(message)),
            };
            let lines = gtk::gio::DataInputStream::new(&process.stdout_pipe().expect("piped"));
            watcher.replace(Some(process));
            let (page, context) = (page.clone(), context.clone());
            gtk::glib::spawn_future_local(async move {
                // The first line is what the page was just built from.
                let mut seen = false;
                while let Ok(Some(_)) = lines
                    .read_line_utf8_future(gtk::glib::Priority::DEFAULT)
                    .await
                {
                    // A command under way rebuilds the page when it ends.
                    if std::mem::replace(&mut seen, true) && page.is_sensitive() {
                        crate::window::refresh(&page, &context);
                    }
                }
            });
        }
    });
    page.connect_unmap(move |_| {
        if let Some(process) = watcher.take() {
            process.force_exit();
        }
    });
}

/// The (i) of a device or a network: its facts on a sheet, as macOS shows them, and what can be
/// done to it. Each action is a label and the `fuze` command it runs; the first one forgets.
pub fn details(
    page: &adw::PreferencesPage,
    context: &Rc<Context>,
    facts: Vec<(String, String)>,
    actions: Vec<(String, Vec<&str>)>,
) -> gtk::Button {
    let actions: Vec<(String, Vec<String>)> = actions
        .into_iter()
        .map(|(label, args)| (label, args.into_iter().map(str::to_owned).collect()))
        .collect();
    let button = gtk::Button::builder()
        .child(&crate::glyph::GlyphIcon::new("info", "settings"))
        .tooltip_text(tr("Details"))
        .valign(gtk::Align::Center)
        .css_classes(["flat", "circular"])
        .build();
    let (page, context) = (page.clone(), context.clone());
    button.connect_clicked(move |button| {
        let list = crate::controls::fields(&[]);
        for (title, value) in &facts {
            list.append(&crate::rows::fact(title, value));
        }
        let dialog = crate::controls::notice("", &tr("Done"));
        dialog.set_extra_child(Some(&list));
        // Done comes after the actions.
        dialog.remove_response("close");
        for (index, (label, _)) in actions.iter().enumerate() {
            dialog.add_response(&index.to_string(), label);
        }
        dialog.add_response("close", &tr("Done"));
        dialog.set_response_appearance("0", adw::ResponseAppearance::Destructive);
        dialog.set_response_appearance("close", adw::ResponseAppearance::Suggested);
        let (page, context, actions) = (page.clone(), context.clone(), actions.clone());
        dialog.connect_response(None, move |_, response| {
            let chosen = response
                .parse::<usize>()
                .ok()
                .and_then(|index| actions.get(index));
            if let Some((_, args)) = chosen {
                crate::run(&page, &context, args, None);
            }
        });
        dialog.present(Some(button));
    });
    button
}
