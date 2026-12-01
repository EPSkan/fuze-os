//! The apps kept in the dock (`dock.pinned`): pinned, unpinned and moved one at a time, by the dock
//! itself (drag, right click) and by Settings, so neither rewrites a list the other just changed.

use clap::Subcommand;
use fuze::tr as trf;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const PINNED: &str = "dock.pinned";

#[derive(Subcommand)]
pub enum DockAction {
    /// Keep an app (desktop entry id) in the dock, at the end.
    Pin { app: String },
    /// Take an app out of the dock.
    Unpin { app: String },
    /// Put an app at this place among the pinned ones, from 0; pinning it if it is not.
    Move { app: String, index: usize },
}

fn pinned_with(pinned: &[String], app: &str) -> Vec<String> {
    let mut list = pinned.to_vec();
    if !list.iter().any(|id| id == app) {
        list.push(app.to_owned());
    }
    list
}

fn pinned_without(pinned: &[String], app: &str) -> Vec<String> {
    pinned.iter().filter(|id| *id != app).cloned().collect()
}

fn moved(pinned: &[String], app: &str, index: usize) -> Vec<String> {
    let mut list = pinned_without(pinned, app);
    list.insert(index.min(list.len()), app.to_owned());
    list
}

pub fn run(action: DockAction) -> Result {
    let store = crate::config::Store::from_env();
    let pinned: Vec<String> = store
        .list(PINNED)?
        .iter()
        .filter_map(|id| id.as_str().map(str::to_owned))
        .collect();
    // Pinning needs an installed app; taking one out works for an app gone since.
    let adding = match &action {
        DockAction::Pin { app } | DockAction::Move { app, .. } => Some(app),
        DockAction::Unpin { .. } => None,
    };
    if let Some(app) = adding.filter(|app| !pinned.contains(app))
        && crate::apps::find(app).is_none()
    {
        return Err(trf!("no installed app '{app}'", app).into());
    }
    let updated = match &action {
        DockAction::Pin { app } => pinned_with(&pinned, app),
        DockAction::Unpin { app } => pinned_without(&pinned, app),
        DockAction::Move { app, index } => moved(&pinned, app, *index),
    };
    crate::notify(&[store.set(PINNED, &serde_json::to_string(&updated)?)?]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn moving_puts_the_app_at_its_place_among_the_others() {
        let pinned = list(&["a", "b", "c"]);
        assert_eq!(moved(&pinned, "a", 2), list(&["b", "c", "a"]));
        assert_eq!(moved(&pinned, "c", 0), list(&["c", "a", "b"]));
        assert_eq!(moved(&pinned, "b", 99), list(&["a", "c", "b"]));
        assert_eq!(
            moved(&list(&["a", "b"]), "new", 1),
            list(&["a", "new", "b"])
        );
    }

    #[test]
    fn pinning_twice_keeps_one_and_unpinning_removes_it() {
        assert_eq!(pinned_with(&list(&["a"]), "b"), list(&["a", "b"]));
        assert_eq!(pinned_with(&list(&["a"]), "a"), list(&["a"]));
        assert_eq!(pinned_without(&list(&["a", "b"]), "a"), list(&["b"]));
    }
}
