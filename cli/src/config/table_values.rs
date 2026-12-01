use super::Error;
use crate::tr as trf;
use serde_json::Value as Json;
use toml_edit::{Array, InlineTable, Value};

pub(super) fn json_to_value(value: &Json, key: &str) -> Result<Value, Error> {
    match value {
        Json::Bool(flag) => Ok(Value::from(*flag)),
        Json::String(text) => Ok(Value::from(text.as_str())),
        Json::Number(number) => number
            .as_i64()
            .map(Value::from)
            .or_else(|| number.as_f64().map(Value::from))
            .ok_or_else(|| Error::Unsupported(trf!("'{key}': number out of range", key))),
        Json::Array(items) => {
            let mut array = Array::new();
            for item in items {
                array.push(json_to_value(item, key)?);
            }
            Ok(Value::Array(array))
        }
        Json::Object(fields) => {
            let mut table = InlineTable::new();
            for (name, value) in fields {
                table.insert(name, json_to_value(value, key)?);
            }
            Ok(Value::InlineTable(table))
        }
        Json::Null => Err(Error::Unsupported(trf!(
            "'{key}': null is not a TOML value",
            key
        ))),
    }
}

pub(super) fn tables(
    tables: &[Json],
    previous: Option<&toml_edit::ArrayOfTables>,
    key: &str,
) -> Result<toml_edit::ArrayOfTables, Error> {
    let mut array = toml_edit::ArrayOfTables::new();
    for object in tables {
        let Json::Object(map) = object else {
            return Err(Error::Unsupported(trf!("'{key}' holds tables only", key)));
        };
        let mut table = previous
            .and_then(|items| {
                items.iter().find(|item| {
                    map.get("id").and_then(Json::as_str).is_some_and(|id| {
                        item.get("id").and_then(toml_edit::Item::as_str) == Some(id)
                    })
                })
            })
            .cloned()
            .unwrap_or_default();
        for (name, value) in map {
            let mut value = json_to_value(value, key)?;
            if let Some(old) = table.get(name).and_then(toml_edit::Item::as_value) {
                *value.decor_mut() = old.decor().clone();
            }
            table.insert(name, toml_edit::Item::Value(value));
        }
        array.push(table);
    }
    Ok(array)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn account_edits_preserve_comments_and_unknown_keys() {
        let mut doc = "# account list\n[[accounts]]\nid = \"one\"\ncontacts = false # my choice\nunknown = \"kept\"\n".parse::<toml_edit::DocumentMut>().unwrap();
        let previous = doc["accounts"].as_array_of_tables().unwrap();
        let changed = tables(
            &[serde_json::json!({"id":"one","contacts":true})],
            Some(previous),
            "accounts.accounts",
        )
        .unwrap();
        doc["accounts"] = toml_edit::Item::ArrayOfTables(changed);
        let text = doc.to_string();
        assert!(text.contains("contacts = true # my choice"));
        assert!(text.contains("unknown = \"kept\""));
        assert!(text.contains("# account list"));
    }
    #[test]
    fn table_entries_keep_selected_calendars_and_unknown_nested_fields() {
        let raw = serde_json::json!({"visible":["a","b"],"unknown":{"flag":true,"items":[3]}});
        let value = json_to_value(&raw, "accounts.accounts").unwrap();
        let mut table = toml_edit::Table::new();
        table.insert("account", toml_edit::Item::Value(value));
        assert_eq!(super::super::table_to_json(&table)["account"], raw);
        assert!(json_to_value(&Json::Null, "accounts.accounts").is_err());
    }
}
