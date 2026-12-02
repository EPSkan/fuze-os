use super::Result;
use super::vcard::{Property, components};
use fuze::i18n::tr;
use serde_json::{Value as Json, json};

pub fn events(data: &str, calendar: &Json) -> Result<Vec<Json>> {
    let mut events = Vec::new();
    for props in components(data, "VEVENT")? {
        if value(&props, "STATUS") == "CANCELLED" {
            continue;
        }
        if props
            .iter()
            .any(|p| matches!(p.0.as_str(), "RRULE" | "RDATE" | "EXDATE"))
        {
            return Err(tr("iCloud did not expand recurring events").into());
        }
        let start = props
            .iter()
            .find(|p| p.0 == "DTSTART")
            .ok_or_else(|| tr("An event has no start date"))?;
        let end = props
            .iter()
            .find(|p| p.0 == "DTEND")
            .ok_or_else(|| tr("An event has no end date"))?;
        let (start, all_day) = date(start)?;
        let (end, end_day) = date(end)?;
        if all_day != end_day {
            return Err(tr("An event mixes dates and times").into());
        }
        events.push(json!({"id":value(&props,"UID"),"title":unescape(value(&props,"SUMMARY")),"start":start,"end":end,"all_day":all_day,"calendar":calendar["id"],"calendar_name":calendar["name"],"url":"https://www.icloud.com/calendar/"}));
    }
    Ok(events)
}
fn value<'a>(properties: &'a [Property], name: &str) -> &'a str {
    properties
        .iter()
        .find(|p| p.0 == name)
        .map_or("", |p| p.2.as_str())
}
fn date(property: &Property) -> Result<(String, bool)> {
    let raw = Some(property.2.as_str())
        .filter(|raw| !raw.is_empty())
        .ok_or_else(|| tr("An event has an empty date"))?;
    if property
        .1
        .iter()
        .any(|param| param.to_uppercase().starts_with("TZID="))
    {
        return Err(tr("iCloud did not convert the expanded event timezone to UTC").into());
    }
    if raw.len() == 8 {
        return Ok((
            chrono::NaiveDate::parse_from_str(raw, "%Y%m%d")?
                .format("%Y-%m-%d")
                .to_string(),
            true,
        ));
    }
    if !raw.ends_with('Z') {
        return Err(tr("An event has an unsupported floating time").into());
    }
    let time = chrono::NaiveDateTime::parse_from_str(raw, "%Y%m%dT%H%M%SZ")?;
    Ok((time.and_utc().to_rfc3339(), false))
}
pub fn unescape(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(c) => out.push(c),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expanded_occurrences_dates_and_cancellations_are_preserved() {
        let raw = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:one\r\nDTSTART;VALUE=DATE:20261025\r\nDTEND;VALUE=DATE:20261026\r\nSUMMARY:Day\\, off\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:two\r\nSTATUS:CANCELLED\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let result = events(raw, &json!({"id":"a","name":"Work"})).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0]["title"], "Day, off");
        assert_eq!(result[0]["start"], "2026-10-25");
        assert!(
            events(
                &raw.replace("SUMMARY:", "RRULE:FREQ=DAILY\r\nSUMMARY:"),
                &json!({})
            )
            .is_err()
        );
        assert!(
            events(
                &raw.replace(
                    "DTSTART;VALUE=DATE:20261025",
                    "DTSTART;TZID=Europe/Brussels:20261025T023000"
                ),
                &json!({})
            )
            .is_err()
        );
    }
    #[test]
    fn folded_lines_quoted_parameters_and_nested_components_are_read_like_icloud_sends_them() {
        let raw = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Brussels\r\nBEGIN:STANDARD\r\nDTSTART:19701025T030000\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:three\r\nDTSTART;X-NOTE=\"a:b;TZID=c\":20261025T090000Z\r\nDTEND:20261025T100000Z\r\nATTENDEE;CN=\"Doe: J;r\";ROLE=REQ-PARTICIPANT:mailto:x@y\r\nSUMMARY:Weekly sync about the\r\n  roadmap\r\nBEGIN:VALARM\r\nUID:alarm\r\nSTATUS:CANCELLED\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let result = events(raw, &json!({"id":"a","name":"Work"})).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0]["id"], "three");
        assert_eq!(result[0]["title"], "Weekly sync about the roadmap");
        assert_eq!(result[0]["start"], "2026-10-25T09:00:00+00:00");
        assert_eq!(result[0]["end"], "2026-10-25T10:00:00+00:00");
        assert_eq!(result[0]["all_day"], false);
    }
}
