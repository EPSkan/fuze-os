//! Renders settings as a Lua chunk, so the compositor config reads them without parsing TOML itself.

use std::fmt::Write;

use serde_json::Value as Json;

const KEYWORDS: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "global", "goto",
    "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

/// A chunk that evaluates to the value: `return { ... }`.
pub fn chunk(value: &Json) -> String {
    let mut out = String::from("return ");
    write_value(&mut out, value, 0);
    out.push('\n');
    out
}

fn write_value(out: &mut String, value: &Json, depth: usize) {
    match value {
        Json::Null => out.push_str("nil"),
        Json::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Json::Number(number) => out.push_str(&number.to_string()),
        Json::String(text) => write_string(out, text),
        Json::Array(items) => write_table(out, depth, items.iter().map(|item| (None, item))),
        Json::Object(map) => write_table(
            out,
            depth,
            map.iter().map(|(key, item)| (Some(key.as_str()), item)),
        ),
    }
}

fn write_table<'a>(
    out: &mut String,
    depth: usize,
    entries: impl Iterator<Item = (Option<&'a str>, &'a Json)>,
) {
    let indent = "  ".repeat(depth + 1);
    out.push('{');
    let mut empty = true;
    for (key, item) in entries {
        empty = false;
        out.push('\n');
        out.push_str(&indent);
        if let Some(key) = key {
            write_key(out, key);
            out.push_str(" = ");
        }
        write_value(out, item, depth + 1);
        out.push(',');
    }
    if !empty {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
    }
    out.push('}');
}

fn write_key(out: &mut String, key: &str) {
    let mut chars = key.chars();
    let identifier = chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !KEYWORDS.contains(&key);
    if identifier {
        out.push_str(key);
    } else {
        out.push('[');
        write_string(out, key);
        out.push(']');
    }
}

fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                write!(out, "\\u{{{:x}}}", c as u32).expect("writing to a String cannot fail")
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn renders_nested_values() {
        let value = json!({"windows": {"gaps": 8, "ratio": 0.82, "on": true, "pads": ["a", "b"]}});
        assert_eq!(
            chunk(&value),
            "return {\n  windows = {\n    gaps = 8,\n    on = true,\n    pads = {\n      \"a\",\n      \"b\",\n    },\n    ratio = 0.82,\n  },\n}\n"
        );
    }

    #[test]
    fn quotes_keys_that_are_not_plain_names() {
        let value = json!({"end": 1, "my-key": 2, "2x": 3, "ok_1": 4});
        let lua = chunk(&value);
        for expected in [
            "[\"end\"] = 1",
            "[\"my-key\"] = 2",
            "[\"2x\"] = 3",
            "ok_1 = 4",
        ] {
            assert!(lua.contains(expected), "{expected} in {lua}");
        }
    }

    #[test]
    fn escapes_strings() {
        let lua = chunk(&json!("say \"hi\"\\\n\u{1}"));
        assert_eq!(lua, "return \"say \\\"hi\\\"\\\\\\n\\u{1}\"\n");
    }

    #[test]
    fn empty_tables_stay_compact() {
        assert_eq!(chunk(&json!({})), "return {}\n");
    }
}
