//! Catalog selection and rendering shared by every Fuze surface.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde_json::{Value as Json, json};

const PACKAGE_PATH: &str = "/usr/share/fuze";

// One catalog per language the process has spoken, kept for good: a few of them at most, and
// every `&'static str` handed out stays valid when the language changes (reload).
static CATALOG: RwLock<Option<&'static Catalog>> = RwLock::new(None);

#[macro_export]
macro_rules! tr {
    ($text:literal, $($name:ident),+ $(,)?) => {
        $crate::tr!($text, $($name = $name),+)
    };
    ($text:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::tr_args($text, &[$((stringify!($name), ($value).to_string())),+])
    };
}

#[derive(Default)]
pub struct Catalog {
    pub language: String,
    pub messages: HashMap<String, Json>,
    pub metadata: Json,
}

impl Catalog {
    pub fn read(path: &Path, language: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut messages: HashMap<String, Json> =
            serde_json::from_str(&std::fs::read_to_string(path)?)?;
        let metadata = messages.remove("$meta").ok_or("catalog metadata missing")?;
        if metadata["code"] != language
            || !metadata["name"]
                .as_str()
                .is_some_and(|name| !name.trim().is_empty())
            || !matches!(metadata["direction"].as_str(), Some("ltr" | "rtl"))
        {
            return Err("invalid catalog language metadata".into());
        }
        crate::plurals::validate(&metadata["plural"])?;
        let forms: Vec<&str> = metadata["plural"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .chain(std::iter::once("other"))
            .collect();
        for value in messages.values() {
            if let Some(text) = value.as_str() {
                if text.trim().is_empty() {
                    return Err("empty translation".into());
                }
            } else if let Some(translations) = value.as_object() {
                if translations.len() != forms.len()
                    || !forms.iter().all(|form| {
                        translations
                            .get(*form)
                            .and_then(Json::as_str)
                            .is_some_and(|text| !text.trim().is_empty())
                    })
                {
                    return Err("invalid plural translation".into());
                }
            } else {
                return Err("invalid translation value".into());
            }
        }
        Ok(Self {
            language: language.to_owned(),
            messages,
            metadata,
        })
    }

    pub fn tr(&self, text: &str) -> String {
        self.messages
            .get(text)
            .and_then(Json::as_str)
            .unwrap_or(text)
            .to_owned()
    }

    pub fn format(&self, text: &str, args: &[(&str, String)]) -> String {
        interpolate(&self.tr(text), args)
    }

    pub fn plural(&self, one: &str, other: &str, count: usize) -> String {
        let category = crate::plurals::category(&self.metadata["plural"], count)
            .expect("catalog plural rules are validated before rendering");
        let source = if count == 1 { one } else { other };
        let text = self
            .messages
            .get(one)
            .and_then(|value| value.get(&category))
            .and_then(Json::as_str)
            .unwrap_or(source);
        interpolate(text, &[("count", count.to_string())])
    }
}

pub fn tr(text: &str) -> String {
    catalog().tr(text)
}
pub fn tr_args(text: &str, args: &[(&str, String)]) -> String {
    catalog().format(text, args)
}
pub fn trn(one: &str, other: &str, count: usize) -> String {
    catalog().plural(one, other, count)
}

pub fn current_language() -> &'static str {
    &catalog().language
}

pub fn export() -> Json {
    json!({ "language": catalog().language, "messages": catalog().messages, "metadata": catalog().metadata })
}

pub fn share_path() -> PathBuf {
    std::env::var_os("FUZE_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PACKAGE_PATH.into())
}

pub fn languages() -> Result<Vec<Json>, Box<dyn std::error::Error>> {
    let mut available = vec![english().metadata];
    for entry in std::fs::read_dir(share_path().join("i18n"))? {
        let path = entry?.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        let code = path
            .file_stem()
            .and_then(|value| value.to_str())
            .ok_or("invalid catalog filename")?;
        if code.eq_ignore_ascii_case("en") || !valid_code(code) {
            return Err("invalid catalog language code".into());
        }
        available.push(Catalog::read(&path, code)?.metadata);
    }
    available.sort_by_key(|language| language["code"].as_str().unwrap().to_owned());
    Ok(available)
}

pub fn valid_code(code: &str) -> bool {
    code.split('-')
        .next()
        .is_some_and(|part| part.len() >= 2 && part.chars().all(|char| char.is_ascii_alphabetic()))
        && code.len() <= 32
        && code
            .split('-')
            .all(|part| !part.is_empty() && part.chars().all(|char| char.is_ascii_alphanumeric()))
}

/// Keep script and regional distinctions instead of collapsing every variant to its language.
pub fn language(lookup: impl Fn(&str) -> Option<String>) -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(lookup)
        .find(|value| !value.is_empty())
        .map(|value| {
            let (locale, modifier) = value.split_once('@').unwrap_or((&value, ""));
            let tag = locale.split('.').next().unwrap().replace('_', "-");
            let script = match modifier {
                "latin" => "Latn",
                "cyrillic" => "Cyrl",
                "devanagari" => "Deva",
                _ => return tag,
            };
            let (base, region) = tag.split_once('-').unwrap_or((&tag, ""));
            if region.is_empty() {
                format!("{base}-{script}")
            } else {
                format!("{base}-{script}-{region}")
            }
        })
        .filter(|value| value != "C" && value != "POSIX" && valid_code(value))
        .unwrap_or_else(|| "en".to_owned())
}

pub fn matching_language(requested: &str, available: &[Json]) -> Option<String> {
    let mut candidate = requested;
    loop {
        if let Some(language) = available.iter().find(|language| {
            language["code"]
                .as_str()
                .is_some_and(|code| code.eq_ignore_ascii_case(candidate))
        }) {
            return Some(language["code"].as_str().unwrap().to_owned());
        }
        candidate = candidate.rsplit_once('-')?.0;
    }
}

fn english() -> Catalog {
    Catalog {
        language: "en".into(),
        messages: HashMap::new(),
        metadata: json!({"code":"en", "name":"English", "direction":"ltr", "plural":{"one":["eq","n",1]}}),
    }
}

fn catalog() -> &'static Catalog {
    if let Some(catalog) = *CATALOG.read().expect("catalog lock") {
        return catalog;
    }
    let loaded: &'static Catalog = Box::leak(Box::new(load(&requested())));
    let mut slot = CATALOG.write().expect("catalog lock");
    if slot.is_none() {
        *slot = Some(loaded);
    }
    slot.unwrap_or(loaded)
}

/// Read the interface language again (datetime.language): a long-running surface (Settings)
/// speaks the new one without being restarted.
pub fn reload() {
    let loaded: &'static Catalog = Box::leak(Box::new(load(&requested())));
    *CATALOG.write().expect("catalog lock") = Some(loaded);
}

/// Speak the language of `locale` (fr_FR.UTF-8) from now on: the installer follows the language
/// picked on its first page, before the system it installs has any setting.
pub fn speak(locale: &str) {
    // The system's gettext catalogs (language, country and keyboard names) follow LANGUAGE.
    // SAFETY: the installer speaks before it starts any thread.
    unsafe { std::env::set_var("LANGUAGE", locale) };
    let loaded: &'static Catalog = Box::leak(Box::new(load(&language(|name| {
        (name == "LANG").then(|| locale.to_owned())
    }))));
    *CATALOG.write().expect("catalog lock") = Some(loaded);
}

fn requested() -> String {
    match crate::config::Store::from_env().get("datetime.language") {
        Ok(value) if value.as_str().is_some_and(|value| value != "system") => {
            value.as_str().unwrap().to_owned()
        }
        Ok(value) if !value.is_string() => {
            eprintln!("fuze: interface language must be text; using session language");
            language(|name| std::env::var(name).ok())
        }
        Ok(_) => language(|name| std::env::var(name).ok()),
        Err(error) => {
            eprintln!("fuze: cannot read interface language: {error:?}; using session language");
            language(|name| std::env::var(name).ok())
        }
    }
}

fn load(requested: &str) -> Catalog {
    let read = || -> Result<Catalog, Box<dyn std::error::Error>> {
        if requested == "en" {
            return Ok(english());
        }
        let available = languages()?;
        let Some(selected) = matching_language(requested, &available) else {
            return Ok(english());
        };
        if selected == "en" {
            return Ok(english());
        }
        Catalog::read(
            &share_path().join("i18n").join(format!("{selected}.json")),
            &selected,
        )
    };
    match read() {
        Ok(catalog) => catalog,
        Err(error) => {
            eprintln!("fuze: translation unavailable ({requested}): {error}; using English");
            english()
        }
    }
}

// One pass: a parameter containing braces must never become another parameter.
pub fn interpolate(text: &str, args: &[(&str, String)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('}').map(|end| start + end) else {
            out.push_str(&rest[start..]);
            return out;
        };
        let name = &rest[start + 1..end];
        if let Some((_, value)) = args.iter().find(|(key, _)| *key == name) {
            out.push_str(value);
        } else {
            out.push_str(&rest[start..=end]);
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "i18n_tests.rs"]
mod tests;
