//! Where screens sit in the layout, as `fuze displays list` describes them. Two screens in use
//! on the same logical pixels would each show the pointer and take every click.

use serde_json::Value as Json;

use super::{arrange, key, stored};

/// In use with a picture of its own, so it takes room in the layout.
pub fn showing(entry: &Json) -> bool {
    entry["enabled"] == true && entry["mirror"].is_null()
}

pub fn number(entry: &Json, field: &str) -> i64 {
    entry[field].as_i64().unwrap_or(0)
}

fn overlap(a: &Json, b: &Json) -> bool {
    number(a, "x") < number(b, "x") + number(b, "width")
        && number(b, "x") < number(a, "x") + number(a, "width")
        && number(a, "y") < number(b, "y") + number(b, "height")
        && number(b, "y") < number(a, "y") + number(a, "height")
}

pub fn crowded(list: Json) -> bool {
    Json::Array(separated(list.clone())) != list
}

/// Where the compositor really puts screens whose rules claim one place (`separate` in
/// monitors.lua): a later screen goes to the right of them all.
pub fn separated(list: Json) -> Vec<Json> {
    let mut list = list.as_array().cloned().unwrap_or_default();
    for index in 1..list.len() {
        if showing(&list[index])
            && list[..index]
                .iter()
                .any(|other| showing(other) && overlap(other, &list[index]))
        {
            let right = list
                .iter()
                .filter(|entry| showing(entry))
                .map(|entry| number(entry, "x") + number(entry, "width"))
                .max();
            list[index]["x"] = right.into();
        }
    }
    list
}

/// After `screen` changed size (mode, scale, rotation): the screens that sat on its right or below
/// move by as much, so none overlaps it and none drifts away from it.
pub fn reflow(monitors: &[Json], before: &[Json], after: Vec<Json>, screen: &Json) -> Vec<Json> {
    let (old, new) = (stored(monitors, before), stored(monitors, &after));
    let (old, new) = (old.as_array().unwrap(), new.as_array().unwrap());
    let changed = |list: &[Json]| {
        list.iter()
            .find(|entry| entry["key"] == key(screen).1)
            .cloned()
    };
    let (Some(was), Some(now)) = (changed(old), changed(new)) else {
        return after;
    };
    let (dw, dh) = (
        number(&now, "width") - number(&was, "width"),
        number(&now, "height") - number(&was, "height"),
    );
    let in_use: Vec<&Json> = new.iter().filter(|entry| showing(entry)).collect();
    if (dw, dh) == (0, 0) || in_use.len() < 2 {
        return after;
    }
    let placements: Vec<(&Json, i64, i64)> = in_use
        .iter()
        .filter_map(|entry| {
            let monitor = monitors
                .iter()
                .find(|monitor| key(monitor).1 == entry["key"])?;
            let (x, y) = (number(entry, "x"), number(entry, "y"));
            let right = x >= number(&was, "x") + number(&was, "width");
            let below = y >= number(&was, "y") + number(&was, "height");
            Some((
                monitor,
                x + if right { dw } else { 0 },
                y + if below { dh } else { 0 },
            ))
        })
        .collect();
    arrange(&after, &placements)
}
