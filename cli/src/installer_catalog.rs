use super::Result;
use fuze::i18n::tr;
use serde_json::{Value as Json, json};
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_int};
use std::fs;
use std::sync::RwLock;

const XKB_LIST: &str = "/usr/share/X11/xkb/rules/evdev.lst";
const CONSOLE_MAP: &str = "/usr/share/systemd/kbd-model-map";
const SUPPORTED_LOCALES: &str = "/usr/share/i18n/SUPPORTED";
const COUNTRIES: &str = "/usr/share/iso-codes/json/iso_3166-1.json";
const LANGUAGES: &str = "/usr/share/iso-codes/json/iso_639-3.json";
const LC_ALL: c_int = 6;
// One catalog per language the installer has spoken, as the interface's own (fuze::i18n).
static CATALOG: RwLock<Option<&'static Json>> = RwLock::new(None);

unsafe extern "C" {
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
    fn dgettext(domain: *const c_char, message: *const c_char) -> *mut c_char;
}

fn translated(domain: &str, message: &str) -> String {
    let domain = CString::new(domain).expect("fixed gettext domain");
    let message = CString::new(message).expect("system catalog contains no NUL");
    // gettext owns the returned string. Copy it before the next lookup.
    unsafe { CStr::from_ptr(dgettext(domain.as_ptr(), message.as_ptr())) }
        .to_string_lossy()
        .into_owned()
}

pub fn lines(program: &str, args: &[&str]) -> Result<Vec<String>> {
    Ok(crate::output(program, args)?
        .lines()
        .map(str::to_owned)
        .collect())
}

pub fn get() -> Result<&'static Json> {
    let loaded = *CATALOG.read().expect("catalog lock");
    loaded.map_or_else(reload, Ok)
}

/// Read the catalog again, its names in the language spoken now.
pub fn reload() -> Result<&'static Json> {
    let catalog: &'static Json = Box::leak(Box::new(load()?));
    *CATALOG.write().expect("catalog lock") = Some(catalog);
    Ok(catalog)
}

fn countries() -> Result<HashMap<String, String>> {
    let countries: Json = serde_json::from_str(&fs::read_to_string(COUNTRIES)?)?;
    Ok(countries["3166-1"]
        .as_array()
        .ok_or_else(|| tr("invalid country catalog"))?
        .iter()
        .map(|item| {
            (
                item["alpha_2"].as_str().unwrap_or_default().to_lowercase(),
                item["name"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect())
}

fn languages() -> Result<HashMap<String, String>> {
    let languages: Json = serde_json::from_str(&fs::read_to_string(LANGUAGES)?)?;
    Ok(languages["639-3"]
        .as_array()
        .ok_or_else(|| tr("invalid language catalog"))?
        .iter()
        .filter_map(|item| {
            Some((
                item["alpha_2"]
                    .as_str()
                    .or_else(|| item["alpha_3"].as_str())?
                    .to_owned(),
                item["name"].as_str()?.to_owned(),
            ))
        })
        .collect())
}

/// Each UTF-8 locale of `codes` as people read it, "French (Belgium)" for fr_BE.UTF-8, in the
/// session's language (iso-codes and its gettext catalogs). The installer lists them, Settings
/// offers them as regional formats.
pub fn locale_names(codes: &[String]) -> Result<Vec<Json>> {
    // Rust leaves the C locale untouched; the system's gettext catalogs follow the session locale.
    unsafe {
        setlocale(LC_ALL, c"".as_ptr());
    }
    let countries = countries()?;
    let languages = languages()?;
    Ok(codes
        .iter()
        .filter(|code| *code != "C.UTF-8")
        .map(|code| {
            let locale = code.split(['.', '@']).next().unwrap_or(code);
            let (language, country) = locale.split_once('_').unwrap_or((locale, ""));
            let name = languages
                .get(language)
                .map(|n| translated("iso_639-3", n))
                .unwrap_or_else(|| language.to_owned());
            let country = countries
                .get(&country.to_lowercase())
                .map(|n| translated("iso_3166-1", n))
                .unwrap_or_else(|| country.to_owned());
            json!({"code":code,"name":format!("{name} ({country})")})
        })
        .collect())
}

/// The UTF-8 locales glibc can build.
pub fn supported_locales() -> Result<Vec<String>> {
    Ok(fs::read_to_string(SUPPORTED_LOCALES)?
        .lines()
        .filter_map(|line| {
            let (locale, encoding) = line.split_once(' ')?;
            (encoding == "UTF-8").then(|| locale.to_owned())
        })
        .collect())
}

fn load() -> Result<Json> {
    let locales = locale_names(&supported_locales()?)?;
    let countries = countries()?;
    let console = lines("localectl", &["list-keymaps"])?;
    let mapping = fs::read_to_string(CONSOLE_MAP)?;
    let mut keyboards = crate::system::keyboard_layouts(&fs::read_to_string(XKB_LIST)?);
    for layout in keyboards
        .as_array_mut()
        .ok_or_else(|| tr("invalid keyboard catalog"))?
    {
        let code = layout["code"]
            .as_str()
            .ok_or_else(|| tr("missing keyboard code"))?
            .to_owned();
        let country = countries
            .get(&code)
            .map(|name| format!("{} {name}", translated("iso_3166-1", name)))
            .unwrap_or_default();
        let name = layout["name"].as_str().unwrap_or_default().to_owned();
        layout["name"] = json!(translated("xkeyboard-config", &name));
        layout["search"] = json!(format!("{country} {name}"));
        layout["console"] = json!(console_for(&mapping, &console, &code, ""));
        for variant in layout["variants"]
            .as_array_mut()
            .ok_or_else(|| tr("missing variants"))?
        {
            let name = variant["name"].as_str().unwrap_or_default().to_owned();
            variant["name"] = json!(translated("xkeyboard-config", &name));
            variant["search"] = json!(name);
            variant["console"] = json!(console_for(
                &mapping,
                &console,
                &code,
                variant["code"].as_str().unwrap_or_default()
            ));
        }
    }
    let mut timezones = lines("timedatectl", &["list-timezones"])?;
    if !timezones.iter().any(|zone| zone == "UTC") {
        timezones.push("UTC".into());
    }
    Ok(
        json!({"locales":locales,"keyboards":keyboards,"console_keymaps":console,"timezones":timezones}),
    )
}

pub fn keyboard_choices(data: &Json) -> Result<Vec<Json>> {
    let mut entries = Vec::new();
    for layout in data["keyboards"]
        .as_array()
        .ok_or_else(|| tr("missing keyboards"))?
    {
        let code = layout["code"]
            .as_str()
            .ok_or_else(|| tr("missing keyboard code"))?;
        entries.push(json!({"code":format!("{code}:"),"name":layout["name"],"search":layout["search"],"layout":code,"variant":"","console":layout["console"]}));
        for variant in layout["variants"]
            .as_array()
            .ok_or_else(|| tr("missing variants"))?
        {
            let variant_code = variant["code"]
                .as_str()
                .ok_or_else(|| tr("missing variant code"))?;
            entries.push(json!({"code":format!("{code}:{variant_code}"),"name":variant["name"],"search":format!("{} {}",layout["search"].as_str().unwrap_or_default(),variant["search"].as_str().unwrap_or_default()),"layout":code,"variant":variant_code,"console":variant["console"]}));
        }
    }
    Ok(entries)
}

pub fn keyboard_name<'a>(catalog: &'a Json, settings: &Json) -> &'a str {
    let Some(layout) = catalog["keyboards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["code"] == settings["keyboard"])
    else {
        return "";
    };
    if settings["variant"] == "" {
        return layout["name"].as_str().unwrap_or_default();
    }
    layout["variants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["code"] == settings["variant"])
        .map(|v| v["name"].as_str().unwrap_or_default())
        .unwrap_or_default()
}

pub fn vconsole(settings: &Json) -> String {
    let mut config = format!(
        "XKBLAYOUT={}\nXKBVARIANT={}\n",
        settings["keyboard"].as_str().expect("validated keyboard"),
        settings["variant"].as_str().expect("validated variant"),
    );
    if let Some(keymap) = settings["console_keymap"].as_str() {
        config.push_str(&format!("KEYMAP={keymap}\n"));
    }
    config
}

pub fn apply_keyboard(settings: &Json) -> Result {
    let layout = settings["keyboard"]
        .as_str()
        .ok_or_else(|| tr("missing keyboard"))?;
    let variant = settings["variant"]
        .as_str()
        .ok_or_else(|| tr("missing variant"))?;
    lines(
        "xkbcli",
        &["compile-keymap", "--layout", layout, "--variant", variant],
    )?;
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        let config = crate::lua::chunk(&json!({"input":{"kb_layout":layout,"kb_variant":variant}}));
        let expression = format!("hl.config({})", config.trim().trim_start_matches("return "));
        if lines("hyprctl", &["eval", &expression])?.join("\n") != "ok" {
            return Err(tr("The keyboard could not be applied.").into());
        }
    } else if let Some(keymap) = settings["console_keymap"].as_str() {
        lines("loadkeys", &["--unicode", keymap])?;
    } else {
        return Err(tr("this keyboard requires the installer's XKB terminal; a Linux console cannot apply this variant").into());
    }
    Ok(())
}

fn console_for(map: &str, available: &[String], layout: &str, variant: &str) -> Option<String> {
    map.lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| {
            let row: Vec<_> = line.split_whitespace().collect();
            if row.len() < 4
                || row[1].split(',').next() != Some(layout)
                || (if row[3] == "-" { "" } else { row[3] }) != variant
                || !available.iter().any(|name| name == row[0])
            {
                return None;
            }
            Some(row[0].to_owned())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_uses_the_exact_xkb_variant_without_a_console_substitute() {
        let settings = json!({"keyboard":"be", "variant":"oss", "console_keymap":null});
        assert_eq!(vconsole(&settings), "XKBLAYOUT=be\nXKBVARIANT=oss\n");
        let settings = json!({"keyboard":"be", "variant":"", "console_keymap":"be-latin1"});
        assert_eq!(
            vconsole(&settings),
            "XKBLAYOUT=be\nXKBVARIANT=\nKEYMAP=be-latin1\n"
        );
    }
    #[test]
    fn belgian_is_mapped_directly_and_unmapped_variants_are_explicit() {
        let available = vec!["be-latin1".into(), "de".into()];
        let map = "# data\nbe-latin1 be pc105 - - fr-BE,nl-BE\nde de pc105 - - de-DE\n";
        assert_eq!(
            console_for(map, &available, "be", ""),
            Some("be-latin1".into())
        );
        assert_eq!(console_for(map, &available, "be", "oss"), None);
    }
    #[test]
    fn catalogs_cover_system_locales_variants_and_iana_zones() {
        let data = get().unwrap();
        assert!(data["locales"].as_array().unwrap().len() > 100);
        let be = data["keyboards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|k| k["code"] == "be")
            .unwrap();
        assert_eq!(be["console"], "be-latin1");
        assert!(!be["variants"].as_array().unwrap().is_empty());
        assert!(
            data["timezones"]
                .as_array()
                .unwrap()
                .iter()
                .any(|z| z == "Europe/Brussels")
        );
    }
    #[test]
    fn one_keyboard_list_preserves_all_layouts_variants_and_startup_mappings() {
        let data = get().unwrap();
        let choices = keyboard_choices(data).unwrap();
        let count: usize = data["keyboards"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| 1 + k["variants"].as_array().unwrap().len())
            .sum();
        assert_eq!(choices.len(), count);
        let be = choices.iter().find(|c| c["code"] == "be:").unwrap();
        assert_eq!(be["layout"], "be");
        assert_eq!(be["variant"], "");
        assert_eq!(be["console"], "be-latin1");
        assert!(
            choices
                .iter()
                .any(|c| c["layout"] == "be" && c["variant"] != "")
        );
    }
}
