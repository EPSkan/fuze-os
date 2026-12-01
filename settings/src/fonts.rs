//! The Fonts page: the interface and monospace families picked from the installed fonts
//! (`fuze fonts`), then the size row of pages.rs.

use std::rc::Rc;

use adw::prelude::*;

use crate::Context;
use crate::i18n::tr;

pub fn page(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let families: Vec<String> = context
        .list(&["fonts"])
        .iter()
        .filter_map(|family| family.as_str().map(str::to_owned))
        .collect();
    let group = adw::PreferencesGroup::new();
    for (key, title) in [
        ("theme.font.ui", tr("Interface")),
        ("theme.font.mono", tr("Monospace")),
    ] {
        let current = context.value(key);
        let current = crate::text(&current);
        let current = families
            .iter()
            .position(|family| family == current)
            .ok_or(current);
        let (context, chosen) = (context.clone(), families.clone());
        let row = crate::controls::combo(&title, &families, current, move |index| {
            context.store(key, &chosen[index])
        });
        group.add(&row);
    }
    page.add(&group);
    crate::build_page(page, crate::pages::page("fonts").groups, context);
}
