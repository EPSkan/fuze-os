//! The Scratchpads page: the apps kept in pads, added from the installed apps or removed, through
//! `fuze pads` and `fuze apps`.

use std::rc::Rc;

use adw::prelude::*;

use crate::Context;
use crate::i18n::tr;

pub fn page(page: &adw::PreferencesPage, context: &Rc<Context>) {
    crate::build_page(page, crate::pages::page("scratchpads").groups, context);
    let list = adw::PreferencesGroup::builder()
        .title(tr("Apps in pads"))
        // The shortcuts as they are set (Keyboard, Shortcuts), not as shipped.
        .description(format!(
            "{} : {}",
            tr("Last pad"),
            crate::shortcut::label(
                context
                    .value("bindings.pad_toggle")
                    .as_str()
                    .unwrap_or_default()
            )
        ))
        .build();
    page.add(&list);
    let apps = context.list(&["apps"]);
    let pads = context.list(&["pads", "list"]);
    let kept = pads
        .iter()
        .map(|pad| {
            let app = pad["app"].as_str().unwrap_or_default();
            let known = apps.iter().find(|known| known["id"] == app);
            let subtitle = if known.is_some() {
                crate::shortcut::label(pad["key"].as_str().unwrap_or_default())
            } else {
                // Spotify, say, has no ARM build: the pad stays listed, and does not open.
                tr("Not installed")
            };
            let row = crate::rows::plain(
                known
                    .and_then(|known| known["name"].as_str())
                    .unwrap_or(app),
                Some(&subtitle),
            );
            let name = pad["name"].as_str().unwrap_or_default();
            (app, row, vec!["pads", "remove", name])
        })
        .collect();
    crate::app_list::fill(page, context, &list, &apps, kept, &["pads", "add-app"]);
}
