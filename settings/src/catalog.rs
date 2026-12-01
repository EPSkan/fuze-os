//! Apps: the default apps (pages.rs), then the optional ones of the catalog (ADR 0047), each with
//! Install or Remove, through `fuze apps`. Read again every time the page shows.

use std::rc::Rc;

use adw::prelude::*;

use crate::Context;
use crate::i18n::tr;

pub fn fill(page: &adw::PreferencesPage, context: &Rc<Context>) {
    crate::build_page(page, crate::pages::page("apps").groups, context);
    let group = adw::PreferencesGroup::builder()
        .title(tr("Optional apps"))
        .build();
    for entry in context.list(&["apps", "catalog", "--json"]) {
        let app = entry["app"].as_str().unwrap_or_default();
        let row = crate::rows::plain(entry["name"].as_str().unwrap_or(app), None);
        let (label, verb) = if entry["installed"] == true {
            (tr("Remove"), "remove")
        } else {
            (tr("Install"), "install")
        };
        row.add_suffix(&crate::app_list::button(
            page,
            context,
            &label,
            &["apps", verb, app],
        ));
        group.add(&row);
    }
    page.add(&group);
}
