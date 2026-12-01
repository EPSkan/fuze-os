//! Settings: shipped defaults merged with the user's overrides.
//!
//! Defaults live in `$FUZE_PATH/config/<domain>.toml` and follow package updates.
//! The `theme` domain is special: its defaults are the active theme, `$FUZE_PATH/themes/<name>/theme.toml`,
//! where `<name>` is the `appearance.theme` setting.
//! Overrides live in `$XDG_CONFIG_HOME/fuze/<domain>.toml` and hold only what the user changed.
//! Writes go through `toml_edit` so comments, ordering and unknown keys written by hand survive.

use crate::{i18n::tr, tr as trf};
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

mod table_values;

use crate::rules;
use serde_json::{Map, Number, Value as Json};
use toml_edit::{DocumentMut, Item, Table, TableLike, Value};

const THEME_DOMAIN: &str = "theme";
const THEME_SETTING: &str = "appearance.theme";

#[derive(Debug)]
pub enum Error {
    InvalidKey(String),
    UnknownKey(String),
    WrongType {
        key: String,
        expected: String,
        got: String,
    },
    Unsupported(String),
    Parse {
        path: PathBuf,
        message: String,
    },
    Io {
        path: PathBuf,
        source: io::Error,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidKey(key) => write!(
                f,
                "{}",
                trf!("invalid key '{key}', expected <domain>.<path>", key)
            ),
            Error::UnknownKey(key) => {
                write!(f, "{}", trf!("unknown setting '{key}'", key))
            }
            Error::WrongType { key, expected, got } => {
                write!(
                    f,
                    "{}",
                    trf!(
                        "'{key}' expects {expected}, got '{got}'",
                        key = key,
                        expected = expected,
                        got = got
                    )
                )
            }
            Error::Unsupported(message) => write!(f, "{message}"),
            Error::Parse { path, message } => write!(f, "{}: {message}", path.display()),
            Error::Io { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for Error {}

struct Key<'a> {
    text: &'a str,
    domain: &'a str,
    path: Vec<&'a str>,
}

impl<'a> Key<'a> {
    fn parse(text: &'a str) -> Result<Self, Error> {
        let mut parts = text.split('.');
        let domain = parts.next().unwrap_or_default();
        let path: Vec<&str> = parts.collect();
        let domain_ok = !domain.is_empty()
            && domain
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !domain_ok || path.iter().any(|part| part.is_empty()) {
            return Err(Error::InvalidKey(text.to_owned()));
        }
        Ok(Key { text, domain, path })
    }

    fn require_path(&self) -> Result<(), Error> {
        if self.path.is_empty() {
            return Err(Error::Unsupported(trf!(
                "'{key}' is a whole domain, name a setting inside it",
                key = self.text
            )));
        }
        Ok(())
    }
}

pub struct Store {
    root: PathBuf,
    user_dir: PathBuf,
}

impl Store {
    pub fn from_env() -> Self {
        let root = crate::i18n::share_path();
        Self::new(
            root,
            crate::xdg_dir("XDG_CONFIG_HOME", ".config").join("fuze"),
        )
    }

    pub fn new(root: PathBuf, user_dir: PathBuf) -> Self {
        Store { root, user_dir }
    }

    pub fn get(&self, key: &str) -> Result<Json, Error> {
        let key = Key::parse(key)?;
        let defaults = self.defaults(&key)?;
        let mut merged = table_to_json(defaults.as_table());
        if let Some(user) = load(&self.user_path(key.domain))? {
            merge(&mut merged, table_to_json(user.as_table()));
        }
        if key.domain == THEME_DOMAIN {
            crate::theme::palettes(&mut merged, &self.get("appearance")?);
        }
        key.path
            .iter()
            .try_fold(&merged, |value, part| value.get(part))
            .cloned()
            .ok_or_else(|| Error::UnknownKey(key.text.to_owned()))
    }

    /// A list setting. A file edited by hand can hold anything: another type is an error.
    pub fn list(&self, key: &str) -> Result<Vec<Json>, Error> {
        match self.get(key)? {
            Json::Array(items) => Ok(items),
            other => Err(wrong_value(key, &tr("a list"), &other)),
        }
    }

    pub fn number(&self, key: &str) -> Result<f64, Error> {
        let value = self.get(key)?;
        value
            .as_f64()
            .ok_or_else(|| wrong_value(key, &tr("a number"), &value))
    }

    pub fn set<'k>(&self, key: &'k str, raw: &str) -> Result<&'k str, Error> {
        let key = Key::parse(key)?;
        key.require_path()?;
        let defaults = self.defaults(&key)?;
        let default = lookup(defaults.as_table(), &key.path)
            .ok_or_else(|| Error::UnknownKey(key.text.to_owned()))?;
        let value = coerce(&key, default, raw)?;
        rules::check(key.text, raw).map_err(|expected| Error::WrongType {
            key: key.text.to_owned(),
            expected,
            got: raw.to_owned(),
        })?;

        let path = self.user_path(key.domain);
        let mut user = load(&path)?.unwrap_or_default();
        insert(user.as_table_mut(), &key, value)?;
        write_atomic(&path, &user.to_string()).map(|()| key.domain)
    }

    pub fn reset<'k>(&self, key: &'k str) -> Result<&'k str, Error> {
        let key = Key::parse(key)?;
        key.require_path()?;
        let path = self.user_path(key.domain);
        let Some(mut user) = load(&path)? else {
            return Ok(key.domain);
        };
        remove(user.as_table_mut(), &key.path);
        write_atomic(&path, &user.to_string()).map(|()| key.domain)
    }

    /// Replace a list of tables (`[[pads]]`) in the user's file, keeping everything else in it.
    /// A list cannot be merged item by item: once the user changes it, the whole list is theirs.
    pub fn set_tables<'k>(&self, key: &'k str, tables: &[Json]) -> Result<&'k str, Error> {
        let key = Key::parse(key)?;
        let [field] = key.path[..] else {
            return Err(Error::Unsupported(trf!(
                "'{key}' must be <domain>.<list>",
                key = key.text
            )));
        };
        let path = self.user_path(key.domain);
        let mut user = load(&path)?.unwrap_or_default();
        let array = table_values::tables(
            tables,
            user.get(field).and_then(Item::as_array_of_tables),
            key.text,
        )?;
        user.insert(field, Item::ArrayOfTables(array));
        write_atomic(&path, &user.to_string()).map(|()| key.domain)
    }

    /// Every domain, merged, keyed by domain name. Meant for consumers that must start no matter what
    /// (the compositor, the shell): a broken user file is skipped and reported, never fatal.
    pub fn export(&self) -> Result<(Json, Vec<Error>), Error> {
        let mut domains = Map::new();
        let mut warnings = Vec::new();
        let config_dir = self.root.join("config");
        let entries = fs::read_dir(&config_dir).map_err(|source| Error::Io {
            path: config_dir.clone(),
            source,
        })?;
        let mut names: Vec<String> = entries
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter_map(|name| name.strip_suffix(".toml").map(str::to_owned))
            .collect();
        names.push(THEME_DOMAIN.to_owned());
        names.sort();
        for name in names {
            let key = Key::parse(&name)?;
            let mut merged = table_to_json(self.defaults(&key)?.as_table());
            match load(&self.user_path(&name)) {
                Ok(Some(user)) => merge(&mut merged, table_to_json(user.as_table())),
                Ok(None) => {}
                Err(error) => warnings.push(error),
            }
            domains.insert(name, merged);
        }
        let appearance = domains["appearance"].clone();
        crate::theme::active(&mut domains[THEME_DOMAIN], &appearance);
        Ok((Json::Object(domains), warnings))
    }

    /// The contrast rules every theme must pass, from `themes/contrast.toml`.
    pub fn contrast_rules(&self) -> Result<Vec<Json>, Error> {
        let path = self.root.join("themes").join("contrast.toml");
        let rules = load(&path)?.ok_or(Error::Io {
            path: path.clone(),
            source: io::ErrorKind::NotFound.into(),
        })?;
        Ok(table_to_json(rules.as_table())
            .get("pair")
            .and_then(Json::as_array)
            .cloned()
            .unwrap_or_default())
    }

    fn defaults(&self, key: &Key) -> Result<DocumentMut, Error> {
        let path = if key.domain == THEME_DOMAIN {
            let theme = self.get(THEME_SETTING)?;
            let theme = theme.as_str().ok_or_else(|| Error::WrongType {
                key: THEME_SETTING.to_owned(),
                expected: tr("a theme name"),
                got: theme.to_string(),
            })?;
            self.root.join("themes").join(theme).join("theme.toml")
        } else {
            self.root
                .join("config")
                .join(format!("{}.toml", key.domain))
        };
        load(&path)?.ok_or_else(|| Error::UnknownKey(key.text.to_owned()))
    }

    pub fn user_path(&self, domain: &str) -> PathBuf {
        self.user_dir.join(format!("{domain}.toml"))
    }
}

fn load(path: &Path) -> Result<Option<DocumentMut>, Error> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(Error::Io {
                path: path.to_owned(),
                source,
            });
        }
    };
    text.parse::<DocumentMut>()
        .map(Some)
        .map_err(|error| Error::Parse {
            path: path.to_owned(),
            message: error.to_string(),
        })
}

fn write_atomic(path: &Path, text: &str) -> Result<(), Error> {
    crate::write_atomic(path, text.as_bytes(), false).map_err(|source| Error::Io {
        path: path.to_owned(),
        source,
    })
}

fn lookup<'a>(table: &'a Table, path: &[&str]) -> Option<&'a Item> {
    let (last, parents) = path.split_last()?;
    let mut current: &dyn TableLike = table;
    for part in parents {
        current = current.get(part)?.as_table_like()?;
    }
    current.get(last)
}

fn wrong_value(key: &str, expected: &str, got: &Json) -> Error {
    Error::WrongType {
        key: key.to_owned(),
        expected: expected.to_owned(),
        got: got.to_string(),
    }
}

fn coerce(key: &Key, default: &Item, raw: &str) -> Result<Value, Error> {
    let wrong_type = |expected: &str| Error::WrongType {
        key: key.text.to_owned(),
        expected: expected.to_owned(),
        got: raw.to_owned(),
    };
    match default.as_value() {
        Some(Value::Boolean(_)) => raw
            .parse::<bool>()
            .map(Value::from)
            .map_err(|_| wrong_type(&tr("true or false"))),
        Some(Value::Integer(_)) => raw
            .parse::<i64>()
            .map(Value::from)
            .map_err(|_| wrong_type(&tr("an integer"))),
        Some(Value::Float(_)) => raw
            .parse::<f64>()
            .map(Value::from)
            .map_err(|_| wrong_type(&tr("a number"))),
        Some(Value::String(_)) => Ok(Value::from(raw)),
        // A list of names (pinned apps, hidden apps), given as a JSON list of strings.
        Some(Value::Array(items)) if items.iter().all(|item| item.as_str().is_some()) => {
            serde_json::from_str::<Vec<String>>(raw)
                .map(|list| Value::Array(list.into_iter().collect()))
                .map_err(|_| wrong_type(&tr("a JSON list of strings, e.g. [\"a\", \"b\"]")))
        }
        _ => Err(Error::Unsupported(trf!(
            "'{key}' is not a single value and cannot be set from the command line",
            key = key.text
        ))),
    }
}

fn insert(table: &mut Table, key: &Key, mut value: Value) -> Result<(), Error> {
    let (last, parents) = key
        .path
        .split_last()
        .expect("require_path checked the path");
    let mut current: &mut dyn TableLike = table;
    for part in parents {
        if current.get(part).is_none() {
            let mut child = Table::new();
            child.set_implicit(true);
            current.insert(part, Item::Table(child));
        }
        current = current
            .get_mut(part)
            .and_then(Item::as_table_like_mut)
            .ok_or_else(|| {
                Error::Unsupported(trf!(
                    "'{key}' crosses a value that is not a table",
                    key = key.text
                ))
            })?;
    }
    // Replace in place: inserting would drop the comments the user wrote above and beside the line.
    if let Some(old) = current.get_mut(last).and_then(Item::as_value_mut) {
        *value.decor_mut() = old.decor().clone();
        *old = value;
    } else {
        current.insert(last, Item::Value(value));
    }
    Ok(())
}

// Returns whether the table is empty afterwards, so emptied parent tables are pruned too.
fn remove(table: &mut dyn TableLike, path: &[&str]) -> bool {
    let Some((first, rest)) = path.split_first() else {
        return false;
    };
    if rest.is_empty() {
        table.remove(first);
    } else if let Some(child) = table.get_mut(first).and_then(Item::as_table_like_mut)
        && remove(child, rest)
    {
        table.remove(first);
    }
    table.is_empty()
}

pub(crate) fn table_to_json(table: &dyn TableLike) -> Json {
    Json::Object(
        table
            .iter()
            .map(|(key, item)| (key.to_owned(), item_to_json(item)))
            .collect::<Map<_, _>>(),
    )
}

fn item_to_json(item: &Item) -> Json {
    match item {
        Item::None => Json::Null,
        Item::Value(value) => value_to_json(value),
        Item::Table(table) => table_to_json(table),
        Item::ArrayOfTables(tables) => {
            Json::Array(tables.iter().map(|table| table_to_json(table)).collect())
        }
    }
}

fn value_to_json(value: &Value) -> Json {
    match value {
        Value::String(text) => Json::String(text.value().clone()),
        Value::Integer(number) => Json::from(*number.value()),
        Value::Float(number) => Number::from_f64(*number.value()).map_or(Json::Null, Json::Number),
        Value::Boolean(flag) => Json::Bool(*flag.value()),
        Value::Datetime(datetime) => Json::String(datetime.value().to_string()),
        Value::Array(array) => Json::Array(array.iter().map(value_to_json).collect()),
        Value::InlineTable(table) => table_to_json(table),
    }
}

fn merge(base: &mut Json, over: Json) {
    match (base, over) {
        (Json::Object(base), Json::Object(over)) => {
            for (key, value) in over {
                match base.get_mut(&key) {
                    Some(existing) => merge(existing, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (base, over) => *base = over,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DEFAULTS: &str = r#"
gaps = 8
animations = true

[pad]
ratio = 0.82
key = "Tab"
"#;

    fn store(defaults: &str, user: Option<&str>) -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        let user_dir = dir.path().join("user");
        fs::create_dir_all(root.join("config")).unwrap();
        fs::create_dir_all(root.join("themes/plain")).unwrap();
        fs::write(root.join("config/windows.toml"), defaults).unwrap();
        fs::write(
            root.join("config/appearance.toml"),
            "theme = \"plain\"\nmode = \"dark\"\n",
        )
        .unwrap();
        fs::write(
            root.join("themes/plain/theme.toml"),
            "[radius]\nwindow = 12\n\n[color.dark]\ntext = \"#ffffff\"\n\n[color.light]\ntext = \"#000000\"\n",
        )
        .unwrap();
        if let Some(user) = user {
            fs::create_dir_all(&user_dir).unwrap();
            fs::write(user_dir.join("windows.toml"), user).unwrap();
        }
        (dir, Store::new(root, user_dir))
    }

    fn user_file(dir: &tempfile::TempDir) -> String {
        fs::read_to_string(dir.path().join("user/windows.toml")).unwrap()
    }

    #[test]
    fn default_applies_without_user_file() {
        let (_dir, store) = store(DEFAULTS, None);
        assert_eq!(store.get("windows.gaps").unwrap(), json!(8));
        assert_eq!(store.get("windows.pad.key").unwrap(), json!("Tab"));
    }

    #[test]
    fn list_and_number_refuse_another_type() {
        let (_dir, store) = store(DEFAULTS, Some("gaps = [4]\n[pad]\nratio = \"wide\"\n"));
        assert_eq!(store.list("windows.gaps").unwrap(), [json!(4)]);
        assert_eq!(
            store.number("windows.gaps").unwrap_err().to_string(),
            "'windows.gaps' expects a number, got '[4]'"
        );
        assert!(store.list("windows.animations").is_err());
        assert!(store.number("windows.pad.ratio").is_err());
    }

    #[test]
    fn user_override_wins_and_domain_is_deep_merged() {
        let (_dir, store) = store(DEFAULTS, Some("[pad]\nratio = 0.7\n"));
        assert_eq!(store.get("windows.pad.ratio").unwrap(), json!(0.7));
        assert_eq!(
            store.get("windows").unwrap(),
            json!({"gaps": 8, "animations": true, "pad": {"ratio": 0.7, "key": "Tab"}})
        );
    }

    #[test]
    fn set_keeps_hand_edits() {
        let hand_written = "# my layout\ngaps = 4 # tight\n\n[mine]\nnote = \"kept\"\n";
        let (dir, store) = store(DEFAULTS, Some(hand_written));
        store.set("windows.gaps", "12").unwrap();
        store.set("windows.pad.ratio", "0.9").unwrap();
        let written = user_file(&dir);
        assert!(
            written.starts_with("# my layout\ngaps = 12 # tight\n"),
            "{written}"
        );
        assert!(written.contains("[mine]\nnote = \"kept\""), "{written}");
        assert_eq!(store.get("windows.pad.ratio").unwrap(), json!(0.9));
    }

    #[test]
    fn set_refuses_a_value_its_rule_does_not_allow() {
        let (_dir, store) = store(DEFAULTS, None);
        let error = store.set("appearance.mode", "sepia").unwrap_err();
        assert_eq!(
            error.to_string(),
            "'appearance.mode' expects one of dark, light, got 'sepia'"
        );
        store.set("appearance.mode", "light").unwrap();
    }

    #[test]
    fn set_validates_key_and_type() {
        let (_dir, store) = store(DEFAULTS, None);
        assert!(matches!(
            store.set("windows.nope", "1"),
            Err(Error::UnknownKey(_))
        ));
        assert!(matches!(
            store.set("windows.gaps", "wide"),
            Err(Error::WrongType { .. })
        ));
        assert!(matches!(
            store.set("windows.animations", "yes"),
            Err(Error::WrongType { .. })
        ));
        assert!(matches!(
            store.set("windows.pad", "1"),
            Err(Error::Unsupported(_))
        ));
        assert!(matches!(
            store.set("windows", "1"),
            Err(Error::Unsupported(_))
        ));
        assert!(matches!(
            store.set("other.gaps", "1"),
            Err(Error::UnknownKey(_))
        ));
    }

    #[test]
    fn reset_restores_default_and_prunes_empty_tables() {
        let (dir, store) = store(DEFAULTS, Some("gaps = 2\n\n[pad]\nratio = 0.5\n"));
        store.reset("windows.pad.ratio").unwrap();
        assert_eq!(store.get("windows.pad.ratio").unwrap(), json!(0.82));
        assert_eq!(user_file(&dir).trim(), "gaps = 2");
    }

    #[test]
    fn rejects_malformed_keys() {
        let (_dir, store) = store(DEFAULTS, None);
        for key in [
            "",
            ".gaps",
            "windows..gaps",
            "Windows.gaps",
            "win dows.gaps",
        ] {
            assert!(matches!(store.get(key), Err(Error::InvalidKey(_))), "{key}");
        }
    }

    #[test]
    fn theme_comes_from_the_active_theme_and_can_be_overridden() {
        let (dir, store) = store(DEFAULTS, None);
        assert_eq!(store.get("theme.radius.window").unwrap(), json!(12));
        store.set("theme.radius.window", "20").unwrap();
        assert_eq!(store.get("theme.radius.window").unwrap(), json!(20));
        assert!(dir.path().join("user/theme.toml").exists());
    }

    #[test]
    fn export_merges_every_domain() {
        let (_dir, store) = store(DEFAULTS, Some("gaps = 3\n"));
        let (all, warnings) = store.export().unwrap();
        assert!(warnings.is_empty());
        assert_eq!(all["windows"]["gaps"], json!(3));
        assert_eq!(all["appearance"]["theme"], json!("plain"));
        assert_eq!(all["theme"]["radius"]["window"], json!(12));
    }

    #[test]
    fn export_works_out_every_text_size_from_the_one_size() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        fs::create_dir_all(root.join("config")).unwrap();
        fs::create_dir_all(root.join("themes/plain")).unwrap();
        fs::write(
            root.join("config/appearance.toml"),
            "theme = \"plain\"\nmode = \"dark\"\n",
        )
        .unwrap();
        fs::write(
            root.join("themes/plain/theme.toml"),
            "[font]\nsize = 13\nmono_scale = 1.077\n\n[font.scale]\nbody = 1.0\ncaption = 0.769\ntitle1 = 1.692\n",
        )
        .unwrap();
        let user = dir.path().join("user");
        let store = Store::new(root, user.clone());
        let (all, _) = store.export().unwrap();
        assert_eq!(
            all["theme"]["font"]["px"],
            json!({ "body": 13.0, "caption": 10.0, "title1": 22.0, "mono": 14.0 })
        );
        fs::create_dir_all(&user).unwrap();
        fs::write(user.join("theme.toml"), "[font]\nsize = 16\n").unwrap();
        let (all, _) = store.export().unwrap();
        assert_eq!(all["theme"]["font"]["px"]["caption"], json!(12.0));
        assert_eq!(all["theme"]["font"]["px"]["mono"], json!(17.0));
    }

    #[test]
    fn export_gives_consumers_the_palette_of_the_current_mode() {
        let (dir, store) = store(DEFAULTS, None);
        let (all, _) = store.export().unwrap();
        assert_eq!(all["theme"]["color"], json!({ "text": "#ffffff" }));
        fs::create_dir_all(dir.path().join("user")).unwrap();
        fs::write(
            dir.path().join("user/appearance.toml"),
            "mode = \"light\"\n",
        )
        .unwrap();
        let (all, _) = store.export().unwrap();
        assert_eq!(all["theme"]["color"], json!({ "text": "#000000" }));
    }

    #[test]
    fn set_takes_a_list_of_strings_as_json() {
        let (dir, store) = store("hidden = [\"a\"]\nsize = 1\n", None);
        store.set("windows.hidden", r#"["b", "c"]"#).unwrap();
        assert_eq!(store.get("windows.hidden").unwrap(), json!(["b", "c"]));
        assert!(user_file(&dir).contains(r#"hidden = ["b", "c"]"#));
        store.set("windows.hidden", "[]").unwrap();
        assert_eq!(store.get("windows.hidden").unwrap(), json!([]));
        assert!(store.set("windows.hidden", "b").is_err());
        assert!(store.set("windows.hidden", "[1]").is_err());
    }

    #[test]
    fn set_tables_writes_a_list_and_keeps_the_rest() {
        let (dir, store) = store(DEFAULTS, Some("# mine\ngaps = 2\n"));
        let pads = [
            json!({ "name": "music", "multi": false }),
            json!({ "name": "chat" }),
        ];
        store.set_tables("windows.pads", &pads).unwrap();
        let written = user_file(&dir);
        assert!(written.starts_with("# mine\ngaps = 2\n"), "{written}");
        assert_eq!(store.get("windows.pads").unwrap(), json!(pads));
        assert!(store.set_tables("windows", &pads).is_err());
        assert!(store.set_tables("windows.pads", &[json!(1)]).is_err());
    }

    #[test]
    fn export_survives_a_broken_user_file() {
        let (_dir, store) = store(DEFAULTS, Some("gaps = = broken"));
        let (all, warnings) = store.export().unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(all["windows"]["gaps"], json!(8));
    }
}
