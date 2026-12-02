use super::*;
type CalendarResult = Result<(Vec<Json>, Vec<Json>)>;

pub(super) fn sync_one(
    store: &Store,
    dir: &std::path::Path,
    account: &Json,
    client: &reqwest::blocking::Client,
    keyring: &keyring::Keyring,
) -> Result<()> {
    let id = text(account, "id")?;
    let mut cached = cache::read(dir, id)?;
    let results = (|| -> Result<(CalendarResult, Result<Vec<Json>>)> {
        if !enabled(account, "calendars") && !enabled(account, "contacts") {
            return Ok((Ok((Vec::new(), Vec::new())), Ok(Vec::new())));
        }
        let secret = keyring.get(id)?;
        let start = chrono::Local::now()
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| tr("Invalid current date"))?
            .and_local_timezone(chrono::Local)
            .earliest()
            .ok_or_else(|| tr("Invalid current date"))?
            .with_timezone(&chrono::Utc);
        let end = (start + chrono::Duration::days(EVENT_HORIZON_DAYS)).to_rfc3339();
        let start = start.to_rfc3339();
        if account["provider"] == "google" {
            let token = google::access(
                client,
                text(&store.get("accounts")?, "google_client_id")?,
                &secret,
            )?;
            let calendars = gather(
                account,
                || google::calendars(client, &token),
                |calendar| google::events(client, &token, calendar, &start, &end),
            );
            let contacts = if enabled(account, "contacts") {
                google::contacts(client, &token)
            } else {
                Ok(Vec::new())
            };
            Ok((calendars, contacts))
        } else if account["provider"] == "microsoft" {
            let (token, renewed) = microsoft::access(
                client,
                text(&store.get("accounts")?, "microsoft_client_id")?,
                &secret,
            )?;
            if renewed != secret {
                keyring.put(id, &renewed)?;
            }
            let calendars = gather(
                account,
                || microsoft::calendars(client, &token),
                |calendar| microsoft::events(client, &token, calendar, &start, &end),
            );
            Ok((calendars, Ok(Vec::new())))
        } else if account["provider"] == "icloud" {
            let dav = icloud(client, account, &secret)?;
            let calendars = gather(
                account,
                || dav.discover(true),
                |calendar| dav.events(calendar, &start, &end),
            );
            let contacts = (|| {
                if enabled(account, "contacts") {
                    dav.contacts(&dav.discover(false)?)
                } else {
                    Ok(Vec::new())
                }
            })();
            Ok((calendars, contacts))
        } else {
            Err(tr("Unknown account provider").into())
        }
    })();
    let result = match results {
        Ok((calendars, contacts)) => apply(&mut cached, calendars, contacts),
        Err(error) => {
            cached["error"] = json!(error.to_string());
            cached["calendar_error"] = cached["error"].clone();
            cached["contacts_error"] = cached["error"].clone();
            Err(error)
        }
    };
    cache::write(dir, id, &cached)?;
    result
}
fn gather(
    account: &Json,
    calendars: impl FnOnce() -> Result<Vec<Json>>,
    events: impl Fn(&Json) -> Result<Vec<Json>>,
) -> CalendarResult {
    let calendars = if enabled(account, "calendars") {
        calendars()?
    } else {
        Vec::new()
    };
    let mut all = Vec::new();
    for calendar in &calendars {
        all.extend(events(calendar)?);
    }
    Ok((calendars, all))
}
fn apply(cache: &mut Json, calendars: CalendarResult, contacts: Result<Vec<Json>>) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    let mut errors = Vec::new();
    match calendars {
        Ok((calendars, events)) => {
            cache["calendars"] = json!(calendars);
            cache["events"] = json!(events);
            cache["calendar_synced_at"] = json!(now);
            cache["calendar_error"] = json!("");
        }
        Err(error) => {
            cache["calendar_error"] = json!(error.to_string());
            errors.push(trf!("Calendars: {error}", error));
        }
    }
    match contacts {
        Ok(contacts) => {
            cache["contacts"] = json!(contacts);
            cache["contacts_synced_at"] = json!(now);
            cache["contacts_error"] = json!("");
        }
        Err(error) => {
            cache["contacts_error"] = json!(error.to_string());
            errors.push(trf!("Contacts: {error}", error));
        }
    }
    cache["error"] = json!(errors.join(" · "));
    if errors.is_empty() {
        cache["synced_at"] = json!(now);
        Ok(())
    } else {
        Err(errors.join(" · ").into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_failed_calendar_keeps_events_and_does_not_block_contacts() {
        let mut cache = json!({"events":[{"id":"old"}],"contacts":[{"id":"old"}],"synced_at":1});
        assert!(
            apply(
                &mut cache,
                Err("calendar unavailable".into()),
                Ok(vec![json!({"id":"new"})])
            )
            .is_err()
        );
        assert_eq!(cache["events"][0]["id"], "old");
        assert_eq!(cache["contacts"][0]["id"], "new");
        assert_eq!(cache["synced_at"], 1);
        assert_eq!(cache["contacts_error"], "");
        assert_eq!(cache["calendar_error"], "calendar unavailable");
    }
}
