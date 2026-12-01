//! Apps at Login: what opens with the session, added from the installed apps or removed, through
//! `fuze autostart` and `fuze apps`. Read again every time the page shows.

use std::rc::Rc;

use adw::prelude::*;

use crate::Context;
use crate::i18n::tr;

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let opening = context.list(&["autostart", "list"]);
    let kept = opening
        .iter()
        .map(|app| {
            let id = app["id"].as_str().unwrap_or_default();
            let row = crate::rows::plain(app["name"].as_str().unwrap_or(id), None);
            (id, row, vec!["autostart", "remove", id])
        })
        .collect();
    let group = adw::PreferencesGroup::builder()
        .title(tr("Apps at Login"))
        .build();
    let apps = context.list(&["apps"]);
    crate::app_list::fill(page, context, &group, &apps, kept, &["autostart", "add"]);
    page.add(&group);
}
