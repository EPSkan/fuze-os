//! The Keyboard page: the layout and its variant picked from XKB's list (`fuze system
//! languages`), then the rows of pages.rs (repeat, Num Lock, advanced options).

use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value as Json;

use crate::Context;
use crate::i18n::tr;

pub fn page(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let layouts: Vec<Json> = context
        .fetch(&["system", "languages"])
        .and_then(|all| all["layouts"].as_array().cloned())
        .unwrap_or_default();
    let group = adw::PreferencesGroup::builder().title(tr("Layout")).build();
    let current = context.value("input.keyboard.layout");
    let current = crate::text(&current);
    // First choice: the layout picked at install (stored empty).
    let mut codes = vec![String::new()];
    let mut names = vec![tr("As chosen at install")];
    for layout in &layouts {
        codes.push(layout["code"].as_str().unwrap_or_default().to_owned());
        names.push(layout["name"].as_str().unwrap_or_default().to_owned());
    }
    let selected = codes.iter().position(|code| code == current).ok_or(current);
    group.add(&crate::controls::combo(&tr("Layout"), &names, selected, {
        let (page, context) = (page.clone(), context.clone());
        move |index| {
            // A new layout starts on its standard variant, and offers its own.
            let stored = context.store("input.keyboard.variant", "")
                && context.store("input.keyboard.layout", &codes[index]);
            if stored {
                crate::window::refresh(&page, &context);
            }
            stored
        }
    }));

    // The variants of the layout in use, the plain layout first.
    let mut codes = vec![String::new()];
    let mut names = vec![tr("Standard")];
    if let Some(layout) = layouts.iter().find(|layout| layout["code"] == current) {
        for variant in layout["variants"].as_array().into_iter().flatten() {
            codes.push(variant["code"].as_str().unwrap_or_default().to_owned());
            names.push(variant["name"].as_str().unwrap_or_default().to_owned());
        }
    }
    let variant = context.value("input.keyboard.variant");
    let variant = crate::text(&variant);
    let selected = codes.iter().position(|code| code == variant).ok_or(variant);
    let variant_row = crate::controls::combo(&tr("Variant"), &names, selected, {
        let context = context.clone();
        move |index| context.store("input.keyboard.variant", &codes[index])
    });
    // An install-time layout has no variants to offer here.
    variant_row.set_sensitive(!current.is_empty());
    group.add(&variant_row);
    page.add(&group);

    crate::build_page(page, crate::pages::page("keyboard").groups, context);
}
