use super::{Result, icalendar::unescape, text};
use fuze::i18n::tr;
use serde_json::{Value as Json, json};
use std::io::BufReader;

pub fn contact(id: &str, etag: &str, raw: &str, book: &str) -> Result<Json> {
    let card = ical::VcardParser::new(BufReader::new(raw.as_bytes()))
        .next()
        .ok_or_else(|| tr("iCloud omitted a contact"))??;
    let value = |name| {
        card.properties
            .iter()
            .find(|p| p.name == name)
            .and_then(|p| p.value.as_deref())
            .unwrap_or("")
    };
    let names = split(value("N"));
    Ok(
        json!({"id":id,"etag":etag,"book":book,"name":unescape(value("FN")),"given_name":names.get(1).cloned().unwrap_or_default(),"family_name":names.first().cloned().unwrap_or_default(),"email":unescape(value("EMAIL")),"phone":unescape(value("TEL")),"raw":raw}),
    )
}
fn split(value: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut escaped = false;
    for c in value.chars() {
        if !escaped && c == ';' {
            parts.push(String::new());
            continue;
        }
        escaped = c == '\\' && !escaped;
        parts.last_mut().expect("a first component").push(c);
    }
    parts.into_iter().map(|s| unescape(&s)).collect()
}
fn escape(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('\r', "")
        .replace('\n', "\\n")
        .replace(';', "\\;")
        .replace(',', "\\,")
}
fn lines(raw: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in raw.lines() {
        if (line.starts_with(' ') || line.starts_with('\t')) && !lines.is_empty() {
            lines
                .last_mut()
                .expect("a preceding line")
                .push_str(&line[1..]);
        } else {
            lines.push(line.to_owned());
        }
    }
    lines
}
fn property_name(line: &str) -> &str {
    line.split([';', ':'])
        .next()
        .unwrap_or("")
        .rsplit('.')
        .next()
        .unwrap_or("")
}
pub fn edit(existing: Option<&str>, fields: &Json, uid: &str) -> Result<String> {
    let given = text(fields, "given_name")?;
    let family = text(fields, "family_name")?;
    let mut card = lines(existing.unwrap_or("BEGIN:VCARD\r\nVERSION:3.0\r\nEND:VCARD\r\n"));
    let original_name = card.iter().find(|l| property_name(l) == "N");
    let mut escaped = false;
    let mut separators = 0;
    let suffix = original_name
        .and_then(|line| line.split_once(':'))
        .and_then(|(_, value)| {
            for (index, c) in value.char_indices() {
                if c == ';' && !escaped {
                    separators += 1;
                    if separators == 2 {
                        return Some(&value[index..]);
                    }
                }
                escaped = c == '\\' && !escaped;
            }
            None
        })
        .unwrap_or(";;;");
    let replacements = [
        ("FN", escape(format!("{given} {family}").trim())),
        ("N", format!("{};{}{suffix}", escape(family), escape(given))),
        ("EMAIL", escape(text(fields, "email")?)),
        ("TEL", escape(text(fields, "phone")?)),
    ];
    if !card.iter().any(|l| property_name(l) == "UID") {
        card.insert(2, format!("UID:{uid}"));
    }
    for (name, value) in replacements {
        if let Some(index) = card.iter().position(|l| property_name(l) == name) {
            let prefix = card[index]
                .split_once(':')
                .ok_or_else(|| tr("Invalid vCard property"))?
                .0;
            card[index] = format!("{prefix}:{value}");
        } else {
            let end = card
                .iter()
                .position(|l| l == "END:VCARD")
                .ok_or_else(|| tr("Invalid vCard end"))?;
            card.insert(end, format!("{name}:{value}"));
        }
    }
    let result = card.join("\r\n") + "\r\n";
    // Validate before sending an edited resource; unknown properties remain byte-for-byte values.
    contact("test", "test", &result, "test")?;
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editing_keeps_unknown_properties_and_other_addresses() {
        let raw = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:a\r\nN:Old;Tom;Middle,Other;Dr.;Jr.\r\nFN:Tom Old\r\nEMAIL;TYPE=HOME:old@test\r\nEMAIL;TYPE=WORK:work@test\r\nX-PRIVATE:value\r\n folded\r\nEND:VCARD\r\n";
        let fields =
            json!({"given_name":"Tom; Jr","family_name":"New","email":"new@test","phone":"+32"});
        let edited = edit(Some(raw), &fields, "unused").unwrap();
        assert!(edited.contains("EMAIL;TYPE=WORK:work@test"));
        assert!(edited.contains("X-PRIVATE:valuefolded"));
        assert!(edited.contains("UID:a"));
        assert!(edited.contains(";Middle,Other;Dr.;Jr."));
        let parsed = contact("a", "v1", &edited, "b").unwrap();
        assert_eq!(parsed["given_name"], "Tom; Jr");
    }
}
