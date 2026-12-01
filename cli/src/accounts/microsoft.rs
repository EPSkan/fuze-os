//! Outlook and Microsoft 365 calendars, read through Microsoft Graph. The app is a public client:
//! no secret, PKCE protects the code exchange, through the same loopback receiver as Google. Graph
//! expands recurrences itself (calendarView), in UTC as asked.

use super::google::{callback, respond};
use super::{Result, browser, http, text};
use fuze::i18n::tr;
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, CsrfToken, PkceCodeChallenge, RedirectUrl, RefreshToken,
    Scope, TokenResponse, TokenUrl, basic::BasicClient,
};
use reqwest::blocking::Client;
use serde_json::{Value as Json, json};
use std::{net::TcpListener, time::Duration};

const AUTH_URL: &str = "https://login.microsoftonline.com/common/oauth2/v2.0/authorize";
const TOKEN_URL: &str = "https://login.microsoftonline.com/common/oauth2/v2.0/token";
const GRAPH: &str = "https://graph.microsoft.com/v1.0/";
const SCOPES: [&str; 3] = ["offline_access", "User.Read", "Calendars.Read"];
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(600);

fn client_id(id: &str) -> Result<ClientId> {
    if id.is_empty() {
        return Err(
            tr("Microsoft is not configured: accounts.microsoft_client_id is empty").into(),
        );
    }
    Ok(ClientId::new(id.to_owned()))
}

pub fn connect(http: &Client, id: &str) -> Result<(String, Json)> {
    let id = client_id(id)?;
    let (configuration, _) = crate::config::Store::from_env().export()?;
    let theme = &configuration["theme"];
    let success_page = browser::confirmation(theme, true)?;
    let failure_page = browser::confirmation(theme, false)?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let redirect = format!(
        "http://127.0.0.1:{}/oauth2/callback",
        listener.local_addr()?.port()
    );
    let client = BasicClient::new(id)
        .set_auth_uri(AuthUrl::new(AUTH_URL.into())?)
        .set_token_uri(TokenUrl::new(TOKEN_URL.into())?)
        .set_redirect_uri(RedirectUrl::new(redirect)?);
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (url, state) = client
        .authorize_url(CsrfToken::new_random)
        .set_pkce_challenge(challenge)
        .add_extra_param("prompt", "select_account")
        .add_scopes(SCOPES.map(|scope| Scope::new(scope.into())))
        .url();
    let mut browser = browser::open(url.as_str())?;
    let (code, mut stream) = callback(&listener, &state, CALLBACK_TIMEOUT, &failure_page, || {
        browser.closed()
    })?;
    drop(listener);
    let result = (|| -> Result<(String, Json)> {
        let token = client
            .exchange_code(AuthorizationCode::new(code))
            .set_pkce_verifier(verifier)
            .request(http)
            .map_err(|_| tr("Microsoft refused the authorization code"))?;
        let refresh = token
            .refresh_token()
            .ok_or_else(|| tr("Microsoft did not return offline access; reconnect the account"))?;
        let me = http::json(
            http.get(format!("{GRAPH}me"))
                .query(&[("$select", "mail,userPrincipalName")])
                .bearer_auth(token.access_token().secret())
                .send()?,
        )?;
        let email = me["mail"]
            .as_str()
            .or_else(|| me["userPrincipalName"].as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| tr("Microsoft did not identify the account"))?;
        Ok((email.to_owned(), json!({"refresh_token":refresh.secret()})))
    })();
    respond(
        &mut stream,
        result.is_ok(),
        if result.is_ok() {
            &success_page
        } else {
            &failure_page
        },
    )?;
    result
}

/// A fresh access token, and the secret to keep: Microsoft hands a new refresh token each time.
pub fn access(http: &Client, id: &str, secret: &Json) -> Result<(String, Json)> {
    let token = BasicClient::new(client_id(id)?)
        .set_token_uri(TokenUrl::new(TOKEN_URL.into())?)
        .exchange_refresh_token(&RefreshToken::new(
            text(secret, "refresh_token")?.to_owned(),
        ))
        .request(http)
        .map_err(|_| tr("Microsoft access expired; reconnect the account"))?;
    let refresh = token.refresh_token().map_or_else(
        || secret.clone(),
        |refresh| json!({"refresh_token":refresh.secret()}),
    );
    Ok((token.access_token().secret().to_owned(), refresh))
}

fn pages(http: &Client, token: &str, url: &str, params: &[(&str, &str)]) -> Result<Vec<Json>> {
    let mut values = Vec::new();
    let mut next = Some(reqwest::Url::parse_with_params(url, params)?);
    let mut seen = std::collections::HashSet::new();
    while let Some(url) = next {
        let data = http::json(
            http.get(url)
                .bearer_auth(token)
                .header("Prefer", "outlook.timezone=\"UTC\"")
                .send()?,
        )?;
        if let Some(items) = data["value"].as_array() {
            values.extend(items.iter().cloned());
        }
        next = match data["@odata.nextLink"].as_str() {
            Some(link) if !seen.insert(link.to_owned()) => {
                return Err(tr("Provider pagination repeated a page").into());
            }
            Some(link) => Some(reqwest::Url::parse(link)?),
            None => None,
        };
    }
    Ok(values)
}

pub fn calendars(http: &Client, token: &str) -> Result<Vec<Json>> {
    Ok(pages(http, token, &format!("{GRAPH}me/calendars"), &[("$select", "id,name,isDefaultCalendar")])?
        .into_iter()
        .map(|c| json!({"id":c["id"],"name":c["name"],"primary":c["isDefaultCalendar"].as_bool().unwrap_or(false)}))
        .collect())
}

pub fn events(
    http: &Client,
    token: &str,
    calendar: &Json,
    start: &str,
    end: &str,
) -> Result<Vec<Json>> {
    let mut url = reqwest::Url::parse(GRAPH)?;
    url.path_segments_mut()
        .map_err(|_| tr("Invalid Microsoft API URL"))?
        .pop_if_empty()
        .extend(["me", "calendars", text(calendar, "id")?, "calendarView"]);
    let params = [
        ("startDateTime", start),
        ("endDateTime", end),
        (
            "$select",
            "id,subject,start,end,isAllDay,isCancelled,webLink",
        ),
        ("$top", "500"),
    ];
    pages(http, token, url.as_str(), &params)?
        .into_iter()
        .filter(|e| e["isCancelled"] != true)
        .map(|e| normalize_event(&e, calendar))
        .collect()
}

/// Graph gives "2026-10-10T08:00:00.0000000" in the time zone asked (UTC). An all-day event is a
/// civil date, its end the day after, as Google gives them.
fn normalize_event(event: &Json, calendar: &Json) -> Result<Json> {
    let all_day = event["isAllDay"].as_bool().unwrap_or(false);
    let time = |field: &str| -> Result<String> {
        let raw = event[field]["dateTime"]
            .as_str()
            .ok_or_else(|| tr("An event has no start date"))?;
        let parsed = chrono::NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S%.f")?;
        Ok(if all_day {
            parsed.date().format("%Y-%m-%d").to_string()
        } else {
            parsed
                .and_utc()
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
        })
    };
    Ok(
        json!({"id":event["id"],"title":event["subject"].as_str().unwrap_or(""),"start":time("start")?,"end":time("end")?,"all_day":all_day,"calendar":calendar["id"],"calendar_name":calendar["name"],"url":event["webLink"]}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_utc_times_or_civil_dates() {
        let calendar = json!({"id":"work","name":"Work"});
        let timed = json!({"id":"a","subject":"Stand-up","isAllDay":false,"start":{"dateTime":"2026-10-25T01:30:00.0000000","timeZone":"UTC"},"end":{"dateTime":"2026-10-25T02:00:00.0000000","timeZone":"UTC"},"webLink":"https://outlook.live.com/a"});
        let event = normalize_event(&timed, &calendar).unwrap();
        assert_eq!(event["start"], "2026-10-25T01:30:00Z");
        assert_eq!(event["end"], "2026-10-25T02:00:00Z");
        assert_eq!(event["calendar_name"], "Work");
        assert_eq!(event["url"], "https://outlook.live.com/a");
        let day = json!({"id":"b","subject":"Holiday","isAllDay":true,"start":{"dateTime":"2026-11-01T00:00:00.0000000"},"end":{"dateTime":"2026-11-02T00:00:00.0000000"}});
        let event = normalize_event(&day, &calendar).unwrap();
        assert_eq!(
            (
                event["start"].as_str(),
                event["end"].as_str(),
                event["all_day"].as_bool()
            ),
            (Some("2026-11-01"), Some("2026-11-02"), Some(true))
        );
        assert!(normalize_event(&json!({"start":{}}), &calendar).is_err());
    }

    #[test]
    fn no_client_id_is_a_clear_error() {
        assert!(client_id("").is_err());
    }
}
