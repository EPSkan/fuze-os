use super::{Result, icalendar::unescape, text};
use fuze::i18n::tr;
use serde_json::{Value as Json, json};

pub type Property = (String, Vec<String>, String);

pub fn contact(id: &str, etag: &str, raw: &str, book: &str) -> Result<Json> {
    let card = components(raw, "VCARD")?
        .into_iter()
        .next()
        .ok_or_else(|| tr("iCloud omitted a contact"))?;
    let value = |name| {
        card.iter()
            .find(|p| p.0 == name)
            .map_or("", |p| p.2.as_str())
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
    for line in raw.lines().filter(|line| !line.is_empty()) {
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
/// Name, parameters and value of each property of each `kind` component, without those of the
/// components nested in it (alarms). A quoted parameter value may hold `:` and `;`.
pub fn components(raw: &str, kind: &str) -> Result<Vec<Vec<Property>>> {
    let (mut found, mut current, mut depth, mut open) = (Vec::new(), None::<Vec<Property>>, 0, 0);
    for line in lines(raw) {
        let (mut quoted, mut fields) = (false, vec![String::new()]);
        let value = line
            .char_indices()
            .find_map(|(index, c)| {
                match c {
                    '"' => quoted = !quoted,
                    ';' if !quoted => {
                        fields.push(String::new());
                        return None;
                    }
                    ':' if !quoted => return Some(line[index + 1..].trim_end().to_owned()),
                    _ => {}
                }
                fields.last_mut().expect("a name").push(c);
                None
            })
            .ok_or_else(|| tr("Invalid calendar or contact line"))?;
        let name = fields.remove(0);
        let (begin, end) = (
            name.eq_ignore_ascii_case("BEGIN"),
            name.eq_ignore_ascii_case("END"),
        );
        open += i32::from(begin) - i32::from(end);
        match &mut current {
            None if begin && value.eq_ignore_ascii_case(kind) => current = Some(Vec::new()),
            Some(_) if begin => depth += 1,
            Some(_) if end && depth > 0 => depth -= 1,
            Some(_) if end => found.extend(current.take()),
            Some(properties) if depth == 0 => properties.push((name, fields, value)),
            _ => {}
        }
    }
    // A response cut short must not read as an empty calendar or address book.
    if open != 0 || current.is_some() {
        return Err(tr("Invalid calendar or contact line").into());
    }
    Ok(found)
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
    #[test]
    fn folded_lines_and_quoted_parameters_are_read_like_icloud_sends_them() {
        let raw = "BEGIN:VCARD\r\nVERSION:3.0\r\nN:Doe;Jane;;;\r\nFN;X-NOTE=\"Doe: J;r\":Jane Doe\r\nEMAIL;type=INTERNET;type=pref:jane@\r\n example.test\r\nTEL;type=CELL:+32 470\r\nEND:VCARD\r\n";
        let parsed = contact("a", "v1", raw, "b").unwrap();
        assert_eq!(parsed["name"], "Jane Doe");
        assert_eq!(parsed["given_name"], "Jane");
        assert_eq!(parsed["family_name"], "Doe");
        assert_eq!(parsed["email"], "jane@example.test");
        assert_eq!(parsed["phone"], "+32 470");
        assert!(contact("a", "v1", "BEGIN:VCARD\r\nFN\r\nEND:VCARD\r\n", "b").is_err());
    }
    #[test]
    fn an_unended_component_is_an_error() {
        assert!(components("BEGIN:VCARD\r\nFN:Jane\r\n", "VCARD").is_err());
        for cut in ["BEGIN:VCALENDAR\r\n", "BEGIN:VCALENDAR\r\nBEGIN:VEVEN"] {
            assert!(components(cut, "VEVENT").is_err(), "{cut:?}");
        }
    }
    #[test]
    fn component_delimiters_ignore_case() {
        let found = components("begin:vcard\r\nFN:Jane\r\nEnd:VCard\r\n", "VCARD").unwrap();
        assert_eq!(found.len(), 1);
    }
    #[test]
    fn blank_lines_are_skipped_before_unfolding() {
        let raw = "BEGIN:VCARD\r\nFN:Jane\r\n\r\n Doe\r\nEND:VCARD\r\n";
        assert_eq!(contact("a", "v1", raw, "b").unwrap()["name"], "JaneDoe");
    }
}
