//! The Settings window, laid out as macOS lays out its own: a sidebar of pages in sections, each
//! with its icon, a search field above them; on the right the page, opening on its icon
//! and title, with rows that lead to sub-pages and back.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use adw::prelude::*;

use crate::glyph;
use crate::i18n::tr;
use crate::{Context, heads, pages};

/// The pages a head of Fuze or Doug drifts over: two, so it stays a joke.
const HEADS_OVER: [&str; 2] = ["general", "sound"];

/// What a sidebar entry opens.
#[derive(Clone, Copy)]
pub(crate) enum Content {
    /// A page of settings rows (pages.rs).
    Rows,
    /// A page that shows the system as it is (networks, screens, users…), filled by its module.
    Page(fn(&adw::PreferencesPage, &Rc<Context>)),
}

pub(crate) struct Entry {
    id: &'static str,
    /// Empty for a page of rows: its title is the page's (pages.rs).
    title: &'static str,
    glyph: &'static str,
    content: Content,
    /// Sub-pages listed at the end of the page, by id.
    links: &'static [&'static str],
    /// Words a search finds this page by, besides what its rows say.
    keywords: &'static [&'static str],
    /// Other pages of rows (pages.rs) it shows in its sections, so a search finds them here.
    shows: &'static [&'static str],
}

pub(crate) const fn custom(
    id: &'static str,
    title: &'static str,
    glyph: &'static str,
    content: Content,
    keywords: &'static [&'static str],
) -> Entry {
    Entry {
        id,
        title,
        glyph,
        content,
        links: &[],
        keywords,
        shows: &[],
    }
}

const fn rows(id: &'static str, glyph: &'static str) -> Entry {
    Entry {
        id,
        title: "",
        glyph,
        content: Content::Rows,
        links: &[],
        keywords: &[],
        shows: &[],
    }
}

impl Entry {
    fn rows(&self) -> Option<&'static pages::Page> {
        pages::PAGES.iter().find(|page| page.id == self.id)
    }

    fn title(&self) -> &'static str {
        if self.title.is_empty() {
            self.rows().map_or(self.id, |page| page.title)
        } else {
            self.title
        }
    }
}

/// The sidebar, section by section.
const SIDEBAR: &[&[Entry]] = &[
    &[
        custom(
            "wifi",
            "Wi-Fi",
            "wifi",
            Content::Page(crate::network::fill),
            &["Network", "Password"],
        ),
        custom(
            "bluetooth",
            "Bluetooth",
            "bluetooth",
            Content::Page(crate::bluetooth::fill),
            &["Nearby devices"],
        ),
        custom(
            "network",
            "Network",
            "ethernet",
            Content::Page(crate::network::fill_wired),
            &["Ethernet", "Wired"],
        ),
    ],
    &[
        Entry {
            id: "general",
            title: "General",
            glyph: "cog",
            content: Content::Page(crate::system::general),
            links: &[],
            keywords: &[
                "About",
                "Version",
                "Date & Time",
                "Time zone",
                "Set the time automatically",
                "Optional apps",
                "Install",
                "Apps at Login",
                "Add an app",
            ],
            shows: &["language", "datetime", "apps"],
        },
        Entry {
            links: &["fonts"],
            ..rows("appearance", "contrast")
        },
        Entry {
            content: Content::Page(crate::wallpaper::fill),
            keywords: &["Lock screen", "Dark mode", "Video"],
            ..rows("wallpaper", "image")
        },
        rows("windows", "windows"),
        Entry {
            content: Content::Page(crate::pads::page),
            keywords: &["Add an app", "Apps in pads"],
            ..rows("scratchpads", "stack")
        },
        Entry {
            content: Content::Page(crate::dock::page),
            keywords: &["Apps in the Dock", "Add an app"],
            ..rows("dock", "dock")
        },
        Entry {
            id: "displays",
            title: "Displays",
            glyph: "monitor",
            content: Content::Page(crate::displays::fill),
            links: &["display_options"],
            keywords: &["Arrangement", "Resolution", "Scale", "Colors"],
            shows: &[],
        },
    ],
    &[
        crate::accounts::ENTRY,
        rows("notifications", "bell"),
        Entry {
            content: Content::Page(crate::sound::fill),
            keywords: &["Output", "Input", "Volume"],
            ..rows("sound", "speaker-high")
        },
        custom(
            "energy",
            "Energy",
            "gauge",
            Content::Page(crate::system::energy),
            &["Power mode", "Performance", "Power saver"],
        ),
        rows("lock", "key"),
    ],
    &[custom(
        "users",
        "Users",
        "users",
        Content::Page(crate::users::fill),
        &["Administrator", "Add a user…", "Change the password…"],
    )],
    &[
        Entry {
            content: Content::Page(crate::keyboard::page),
            links: &["shortcuts"],
            keywords: &["Layout", "Variant", "AZERTY", "QWERTY"],
            ..rows("keyboard", "keyboard")
        },
        rows("pointer", "mouse"),
        rows("accessibility", "accessibility"),
    ],
];

/// Every text the window shows from its tables, for the translation check (i18n.sh).
pub fn strings() -> impl Iterator<Item = &'static str> {
    SIDEBAR
        .iter()
        .flat_map(|section| section.iter())
        .chain(SUBPAGES)
        .flat_map(|entry| std::iter::once(entry.title).chain(entry.keywords.iter().copied()))
        .filter(|text| !text.is_empty())
}

/// Pages reached from another page's links.
const SUBPAGES: &[Entry] = &[
    Entry {
        content: Content::Page(crate::fonts::page),
        keywords: &["Interface", "Monospace", "Inter"],
        ..rows("fonts", "text")
    },
    rows("shortcuts", "command"),
    rows("display_options", "sliders"),
];

fn entry(id: &str) -> &'static Entry {
    SIDEBAR
        .iter()
        .flat_map(|section| section.iter())
        .chain(SUBPAGES)
        .find(|entry| entry.id == id)
        .unwrap_or_else(|| panic!("no entry '{id}'"))
}

/// Every text a page answers a search with, translated: its title, its rows, its keywords, and
/// the pages it links to.
fn searchable(entry: &Entry) -> Vec<String> {
    let mut words: Vec<String> = vec![tr(entry.title())];
    words.extend(entry.keywords.iter().map(|word| tr(word)));
    let pages = entry
        .rows()
        .into_iter()
        .chain(entry.shows.iter().map(|id| pages::page(id)));
    for page in pages {
        for group in page.groups {
            words.push(tr(group.title));
            for row in group.rows {
                words.push(tr(row.title));
                words.push(tr(row.subtitle));
            }
        }
    }
    for link in entry.links {
        words.extend(searchable(self::entry(link)));
    }
    words
}

/// Lower case, accents dropped: "regl" finds "Réglages", "ECRAN" finds "Écran".
fn fold(text: &str) -> String {
    gtk::glib::normalize(text, gtk::glib::NormalizeMode::All)
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect::<String>()
        .to_lowercase()
}

pub fn build(app: &adw::Application, context: Rc<Context>, toasts: adw::ToastOverlay) {
    let navigation = adw::NavigationView::new();
    let built: Rc<RefCell<HashMap<&'static str, adw::NavigationPage>>> = Rc::default();

    let sidebar = gtk::ListBox::builder()
        .css_classes(["navigation-sidebar"])
        .build();
    let mut order: Vec<&'static Entry> = Vec::new();
    for (index, section) in SIDEBAR.iter().enumerate() {
        for entry in *section {
            let row = gtk::ListBoxRow::new();
            row.set_widget_name(&index.to_string());
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            line.append(&glyph::GlyphIcon::new(entry.glyph, "settings"));
            line.append(
                &gtk::Label::builder()
                    .label(tr(entry.title()))
                    .xalign(0.0)
                    .build(),
            );
            row.set_child(Some(&line));
            sidebar.append(&row);
            order.push(entry);
        }
    }
    // A gap between sections, as macOS draws them.
    sidebar.set_header_func(|row, before| {
        let starts_section = before.is_some_and(|before| before.widget_name() != row.widget_name());
        row.set_header(
            starts_section
                .then(|| gtk::Box::builder().height_request(12).build())
                .as_ref(),
        );
    });

    let search = gtk::SearchEntry::builder()
        .placeholder_text(tr("Search"))
        .margin_start(10)
        .margin_end(10)
        .margin_bottom(6)
        .build();
    let words: Vec<String> = order
        .iter()
        .map(|entry| fold(&searchable(entry).join("\n")))
        .collect();
    sidebar.set_filter_func({
        let search = search.clone();
        move |row| {
            let wanted = fold(search.text().trim());
            wanted.is_empty() || words[row.index() as usize].contains(wanted.trim())
        }
    });
    search.connect_search_changed({
        let sidebar = sidebar.clone();
        move |_| sidebar.invalidate_filter()
    });
    // Enter opens the first page that matches.
    search.connect_activate({
        let sidebar = sidebar.clone();
        move |_| {
            let mut index = 0;
            while let Some(row) = sidebar.row_at_index(index) {
                if row.is_child_visible() {
                    sidebar.select_row(Some(&row));
                    return;
                }
                index += 1;
            }
        }
    });

    let open = {
        let (navigation, built, context) = (navigation.clone(), built.clone(), context.clone());
        Rc::new(move |entry: &'static Entry, root: bool| {
            if !root {
                return dialog(entry, &context).present(Some(&navigation));
            }
            let page = built
                .borrow_mut()
                .entry(entry.id)
                .or_insert_with(|| navigation_page(entry, &context))
                .clone();
            navigation.replace(&[page]);
        })
    };
    LINK_OPENER.with(|opener| opener.replace(Some(open.clone() as Opener)));
    SIDEBAR_LIST.with(|list| list.replace(Some(sidebar.clone())));

    let split = adw::NavigationSplitView::new();
    sidebar.connect_row_selected({
        let (split, open) = (split.clone(), open.clone());
        move |_, row| {
            let Some(row) = row else { return };
            open(order[row.index() as usize], true);
            split.set_show_content(true);
        }
    });

    let column = gtk::Box::new(gtk::Orientation::Vertical, 0);
    column.append(&search);
    column.append(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .child(&sidebar)
            .build(),
    );
    let side = adw::ToolbarView::new();
    side.add_top_bar(&adw::HeaderBar::builder().show_title(false).build());
    side.set_content(Some(&column));
    split.set_sidebar(Some(&adw::NavigationPage::new(&side, &tr("Settings"))));
    split.set_content(Some(&adw::NavigationPage::new(
        &navigation,
        &tr("Settings"),
    )));
    split.set_min_sidebar_width(240.0);
    sidebar.select_row(sidebar.row_at_index(0).as_ref());

    toasts.set_child(Some(&split));
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(tr("Settings"))
        .default_width(920)
        .default_height(720)
        .content(&toasts)
        .build();
    let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        640.0,
        adw::LengthUnit::Sp,
    ));
    breakpoint.add_setter(&split, "collapsed", Some(&true.to_value()));
    window.add_breakpoint(breakpoint);
    window.present();
    // Nothing typed yet: the search field waits for a click, as on macOS.
    gtk::prelude::GtkWindowExt::set_focus(&window, None::<&gtk::Widget>);
}

/// Opens a page: as the root of the content (from the sidebar) or on top (from a link row).
type Opener = Rc<dyn Fn(&'static Entry, bool)>;

thread_local! {
    /// How a link row opens its sub-page: set once the window exists.
    static LINK_OPENER: RefCell<Option<Opener>> = const { RefCell::new(None) };
    static SIDEBAR_LIST: RefCell<Option<gtk::ListBox>> = const { RefCell::new(None) };
}

/// Open a page by id: a sidebar one is selected, a sub-page opens over its parent. Unknown ids
/// are ignored (an old link, a typo).
pub fn show(id: &str) {
    let position = SIDEBAR
        .iter()
        .flat_map(|section| section.iter())
        .position(|entry| entry.id == id);
    if let Some(position) = position {
        SIDEBAR_LIST.with(|list| {
            if let Some(list) = &*list.borrow() {
                list.select_row(list.row_at_index(position as i32).as_ref());
            }
        });
        return;
    }
    let Some(sub) = SUBPAGES.iter().find(|entry| entry.id == id) else {
        return;
    };
    if let Some(parent) = SIDEBAR
        .iter()
        .flat_map(|section| section.iter())
        .find(|entry| entry.links.contains(&id))
    {
        show(parent.id);
    }
    LINK_OPENER.with(|opener| {
        if let Some(open) = &*opener.borrow() {
            open(sub, false);
        }
    });
}

fn navigation_page(entry: &'static Entry, context: &Rc<Context>) -> adw::NavigationPage {
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    let page = refreshed(entry, context);
    if HEADS_OVER.contains(&entry.id) {
        view.set_content(Some(&heads::over(&page, &context.value("theme"))));
    } else {
        view.set_content(Some(&page));
    }
    adw::NavigationPage::builder()
        .child(&view)
        .title(tr(entry.title()))
        .tag(entry.id)
        .build()
}

/// A sub-page (About, Language & Region…) opens over the window as a dialog, as tall as its rows:
/// a whole pane for two rows would be mostly empty.
fn dialog(entry: &'static Entry, context: &Rc<Context>) -> adw::Dialog {
    let page = refreshed(entry, context);
    // The page scrolls inside itself: let it ask for its rows' height, up to most of a screen,
    // and the dialog follow it as rows arrive (system pages fill in when shown).
    fn grow(widget: &gtk::Widget) {
        if let Some(scroll) = widget.downcast_ref::<gtk::ScrolledWindow>() {
            scroll.set_propagate_natural_height(true);
            scroll.set_max_content_height(640);
        }
        let mut child = widget.first_child();
        while let Some(next) = child {
            grow(&next);
            child = next.next_sibling();
        }
    }
    grow(page.upcast_ref());
    let view = adw::ToolbarView::builder().width_request(620).build();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&page));
    adw::Dialog::builder()
        .title(tr(entry.title()))
        .follows_content_size(true)
        .child(&view)
        .build()
}

/// Build the page again from what is there now: the settings, and the system for the pages that
/// show it. Every page does it each time it shows, and after a command it ran (`crate::run`).
pub fn refresh(page: &adw::PreferencesPage, context: &Rc<Context>) {
    let entry = entry(&page.widget_name());
    crate::clear(page);
    context.reload();
    match entry.content {
        Content::Rows => crate::build_page(page, pages::page(entry.id).groups, context),
        Content::Page(fill) => fill(page, context),
    }
    if !entry.links.is_empty() {
        page.add(&links(entry.links));
    }
}

fn refreshed(entry: &'static Entry, context: &Rc<Context>) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.set_widget_name(entry.id);
    crate::live::follow(&page, entry.id, context);
    page
}

/// Rows that open sub-pages, each with its icon and a chevron.
fn links(ids: &'static [&'static str]) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    for id in ids {
        let target = entry(id);
        let row = crate::rows::link(&tr(target.title()), target.glyph);
        row.connect_activated(move |_| {
            LINK_OPENER.with(|opener| {
                if let Some(open) = &*opener.borrow() {
                    open(target, false);
                }
            });
        });
        group.add(&row);
    }
    group
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_ignores_case_and_accents() {
        assert_eq!(fold("Réglages"), fold("REGLAGES"));
        assert!(fold("Écran et luminosité").contains(&fold("ecran")));
    }

    #[test]
    fn every_entry_and_link_resolves_once() {
        let mut ids: Vec<&str> = SIDEBAR
            .iter()
            .flat_map(|section| section.iter())
            .chain(SUBPAGES)
            .map(|entry| entry.id)
            .collect();
        let count = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), count, "an id is used twice");
        for entry in SIDEBAR
            .iter()
            .flat_map(|section| section.iter())
            .chain(SUBPAGES)
        {
            for link in entry.links {
                super::entry(link);
            }
            if matches!(entry.content, Content::Rows) {
                pages::page(entry.id);
            }
            assert!(
                glyph::glyphs().contains_key(entry.glyph),
                "{}: no glyph '{}'",
                entry.id,
                entry.glyph
            );
        }
        // Every page of rows is reachable: an entry of its own, or shown inside another.
        let shown: Vec<&str> = SIDEBAR
            .iter()
            .flat_map(|section| section.iter())
            .flat_map(|entry| entry.shows.iter().copied())
            .collect();
        for page in pages::PAGES {
            assert!(
                ids.contains(&page.id) || shown.contains(&page.id),
                "page '{}' is in no menu",
                page.id
            );
        }
    }
}
