use fuze::i18n::{Catalog, languages, share_path};
use std::path::Path;

const FILES: &[(&str, &str)] = &[
    (
        "usr/share/applications/be.fuze.Settings.desktop",
        include_str!("../../rootfs/usr/share/applications/be.fuze.Settings.desktop"),
    ),
    (
        "usr/share/applications/be.fuze.Contacts.desktop",
        include_str!("../../packaging/fuze-contacts/be.fuze.Contacts.desktop"),
    ),
    (
        "usr/share/wayland-sessions/fuze.desktop",
        include_str!("../../rootfs/usr/share/wayland-sessions/fuze.desktop"),
    ),
    (
        "usr/share/polkit-1/actions/be.fuze.root.policy",
        include_str!("../../rootfs/usr/share/polkit-1/actions/be.fuze.root.policy"),
    ),
];

fn message(line: &str) -> Option<(&str, &str)> {
    if let Some((key, text)) = line.split_once('=')
        && matches!(key, "Name" | "Comment" | "Keywords")
        && text != "Fuze OS"
    {
        return Some((key, text));
    }
    for key in ["description", "message"] {
        if let Some(text) = line
            .trim()
            .strip_prefix(&format!("<{key}>"))
            .and_then(|text| text.strip_suffix(&format!("</{key}>")))
        {
            return Some((key, text));
        }
    }
    None
}

pub fn strings() -> Vec<String> {
    FILES
        .iter()
        .flat_map(|(_, text)| {
            text.lines()
                .filter_map(message)
                .map(|(_, text)| text.to_owned())
        })
        .collect()
}

pub fn application_names() -> serde_json::Value {
    FILES
        .iter()
        .filter(|(path, _)| path.starts_with("usr/share/applications/"))
        .filter_map(|(path, source)| {
            let name = source.lines().find_map(|line| line.strip_prefix("Name="))?;
            let id = Path::new(path).file_stem()?.to_str()?;
            Some((
                id.to_owned(),
                serde_json::Value::String(fuze::i18n::tr(name)),
            ))
        })
        .collect::<serde_json::Map<_, _>>()
        .into()
}

fn render(source: &str, catalogs: &[Catalog]) -> String {
    let mut output = String::new();
    for line in source.lines() {
        output.push_str(line);
        output.push('\n');
        if let Some((key, text)) = message(line) {
            for catalog in catalogs {
                let translated = catalog.tr(text);
                if matches!(key, "description" | "message") {
                    let escaped = translated
                        .replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;");
                    output.push_str(&format!(
                        "    <{key} xml:lang=\"{}\">{escaped}</{key}>\n",
                        catalog.language
                    ));
                } else {
                    let escaped = translated
                        .replace('\\', "\\\\")
                        .replace('\n', "\\n")
                        .replace('\r', "\\r");
                    output.push_str(&format!(
                        "{key}[{}]={escaped}\n",
                        catalog.language.replace('-', "_")
                    ));
                }
            }
        }
    }
    output
}

pub fn write(destination: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let catalogs = languages()?
        .into_iter()
        .filter_map(|metadata| {
            let code = metadata["code"].as_str()?.to_owned();
            (code != "en").then(|| {
                Catalog::read(
                    &share_path().join("i18n").join(format!("{code}.json")),
                    &code,
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    for (path, source) in FILES {
        let path = destination.join(path);
        if path.is_file() {
            std::fs::write(path, render(source, &catalogs))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::HashMap;

    #[test]
    fn native_entries_follow_catalogs_and_escape_values() {
        let catalog = Catalog {
            language: "fr-BE".into(),
            metadata: json!({}),
            messages: HashMap::from([
                ("Settings".into(), json!("Réglages")),
                ("Password".into(), json!("Mot de passe & <clé>")),
            ]),
        };
        let output = render(
            "Name=Settings\n    <message>Password</message>\n",
            &[catalog],
        );
        assert!(output.contains("Name[fr_BE]=Réglages\n"));
        assert!(output.contains("xml:lang=\"fr-BE\">Mot de passe &amp; &lt;clé&gt;</message>"));
        assert_eq!(render("Name=Fuze OS\n", &[]), "Name=Fuze OS\n");
    }
}
