use super::{Result, browser, http, text};
use fuze::i18n::tr;
use fuze::tr as trf;
use oauth2::{
    AuthType, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge,
    RedirectUrl, RefreshToken, Scope, TokenResponse, TokenUrl, basic::BasicClient,
};
use reqwest::blocking::Client;
use serde_json::{Value as Json, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    time::{Duration, Instant},
};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const CALENDAR_API: &str = "https://www.googleapis.com/calendar/v3/";
const PEOPLE_API: &str = "https://people.googleapis.com/v1/";
const CONTACT_FIELDS: &str = "names,emailAddresses,phoneNumbers,metadata";
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(600);
const CLIENT_SECRET: Option<&str> = option_env!("FUZE_GOOGLE_CLIENT_SECRET");

fn client_secret() -> Result<ClientSecret> {
    CLIENT_SECRET
        .filter(|value| !value.is_empty())
        .map(|value| ClientSecret::new(value.to_owned()))
        .ok_or_else(|| tr("Google is not configured in this build").into())
}

pub fn connect(
    http: &Client,
    client_id: &str,
    calendars: bool,
    contacts: bool,
) -> Result<(String, Json)> {
    let secret = client_secret()?;
    let client = BasicClient::new(ClientId::new(client_id.to_owned()))
        .set_client_secret(secret)
        .set_auth_type(AuthType::RequestBody)
        .set_auth_uri(AuthUrl::new(AUTH_URL.into())?)
        .set_token_uri(TokenUrl::new(TOKEN_URL.into())?);
    loopback(
        |redirect| {
            let client = client.set_redirect_uri(RedirectUrl::new(redirect)?);
            let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
            let (url, state) = client
                .authorize_url(CsrfToken::new_random)
                .set_pkce_challenge(challenge)
                .add_extra_param("access_type", "offline")
                .add_extra_param("prompt", "consent")
                .add_scopes(
                    requested_scopes(calendars, contacts)
                        .into_iter()
                        .map(|scope| Scope::new(scope.into())),
                )
                .url();
            Ok((url, state, (client, verifier)))
        },
        |(client, verifier), code| {
            let token = client
                .exchange_code(AuthorizationCode::new(code))
                .set_pkce_verifier(verifier)
                .request(http)
                .map_err(|_| tr("Google refused the authorization code"))?;
            let refresh = token
                .refresh_token()
                .ok_or_else(|| tr("Google did not return offline access; reconnect the account"))?;
            let granted = token
                .scopes()
                .map(|s| s.iter().map(|s| s.as_str()).collect::<Vec<_>>())
                .unwrap_or_default();
            for scope in requested_scopes(calendars, contacts) {
                if !granted.contains(&scope) {
                    return Err(tr("The requested Google permissions were not granted").into());
                }
            }
            let identity = http::json(
                http.get("https://www.googleapis.com/oauth2/v2/userinfo")
                    .bearer_auth(token.access_token().secret())
                    .send()?,
            )?;
            let email = identity["email"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| tr("Google did not identify the account"))?;
            Ok((email.to_owned(), json!({"refresh_token":refresh.secret()})))
        },
    )
}
fn requested_scopes(calendars: bool, contacts: bool) -> Vec<&'static str> {
    let mut scopes = vec!["https://www.googleapis.com/auth/userinfo.email"];
    if calendars {
        scopes.extend([
            "https://www.googleapis.com/auth/calendar.calendarlist.readonly",
            "https://www.googleapis.com/auth/calendar.events.readonly",
        ]);
    }
    if contacts {
        scopes.push("https://www.googleapis.com/auth/contacts");
    }
    scopes
}
/// Shared by Google and Microsoft: `authorize` builds the consent URL for the loopback redirect,
/// `exchange` turns the returned code into the account email and its secret.
pub(super) fn loopback<P>(
    authorize: impl FnOnce(String) -> Result<(reqwest::Url, CsrfToken, P)>,
    exchange: impl FnOnce(P, String) -> Result<(String, Json)>,
) -> Result<(String, Json)> {
    let (configuration, _) = crate::config::Store::from_env().export()?;
    let theme = &configuration["theme"];
    let success_page = browser::confirmation(theme, true)?;
    let failure_page = browser::confirmation(theme, false)?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let (url, state, pending) = authorize(format!(
        "http://127.0.0.1:{}/oauth2/callback",
        listener.local_addr()?.port()
    ))?;
    let mut browser = browser::open(url.as_str())?;
    let (code, mut stream) = callback(&listener, &state, CALLBACK_TIMEOUT, &failure_page, || {
        browser.closed()
    })?;
    drop(listener);
    let result = exchange(pending, code);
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
fn callback(
    listener: &TcpListener,
    state: &CsrfToken,
    timeout: Duration,
    failure_page: &str,
    mut abandoned: impl FnMut() -> Result<bool>,
) -> Result<(String, TcpStream)> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if abandoned()? {
            return Err(tr("Connection cancelled").into());
        }
        let (mut stream, _) = match listener.accept() {
            Ok(value) => value,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        let mut line = String::new();
        if !matches!(BufReader::new((&stream).take(8192)).read_line(&mut line), Ok(bytes) if bytes > 0)
        {
            continue;
        }
        let result = parse_callback(&line, state);
        match result {
            Ok(code) => return Ok((code, stream)),
            Err(error) => {
                let _ = respond(&mut stream, false, failure_page);
                if error.to_string() == tr("Authorization was refused") {
                    return Err(error);
                }
            }
        }
    }
    Err(tr("Authorization timed out; try connecting again").into())
}
fn respond(stream: &mut TcpStream, success: bool, body: &str) -> Result<()> {
    let status = if success { "200 OK" } else { "400 Bad Request" };
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    // Closing the tab early must not discard a completed grant.
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; frame-ancestors 'none'\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    Ok(())
}
fn parse_callback(line: &str, state: &CsrfToken) -> Result<String> {
    let mut parts = line.split_whitespace();
    if parts.next() != Some("GET") {
        return Err(tr("Unrelated OAuth callback").into());
    }
    let target = parts.next().ok_or_else(|| tr("Unrelated OAuth callback"))?;
    if !target.starts_with('/') || target.starts_with("//") {
        return Err(tr("Unrelated OAuth callback").into());
    }
    let url = reqwest::Url::parse(&format!("http://127.0.0.1{target}"))?;
    if url.path() != "/oauth2/callback" {
        return Err(tr("Unrelated OAuth callback").into());
    }
    let query: Vec<_> = url.query_pairs().collect();
    let unique = |key: &str| -> Result<String> {
        let values: Vec<_> = query.iter().filter(|(k, _)| k == key).collect();
        if values.len() != 1 {
            return Err(tr("Invalid OAuth callback").into());
        }
        Ok(values[0].1.to_string())
    };
    if CsrfToken::new(unique("state")?) != *state {
        return Err(tr("Invalid OAuth state").into());
    }
    if query.iter().any(|(k, _)| k == "error") {
        return Err(tr("Authorization was refused").into());
    }
    let code = unique("code")?;
    if code.is_empty() {
        return Err(tr("Invalid OAuth callback").into());
    }
    Ok(code)
}
pub fn access(http: &Client, client_id: &str, secret: &Json) -> Result<String> {
    let client = BasicClient::new(ClientId::new(client_id.to_owned()))
        .set_client_secret(client_secret()?)
        .set_auth_type(AuthType::RequestBody)
        .set_token_uri(TokenUrl::new(TOKEN_URL.into())?);
    let token = client
        .exchange_refresh_token(&RefreshToken::new(
            text(secret, "refresh_token")?.to_owned(),
        ))
        .request(http)
        .map_err(|_| tr("Google access expired; reconnect the account"))?;
    Ok(token.access_token().secret().to_owned())
}
pub fn revoke(http: &Client, secret: &Json) -> Result<()> {
    http::checked(
        http.post("https://oauth2.googleapis.com/revoke")
            .form(&[("token", text(secret, "refresh_token")?)])
            .send()?,
    )?;
    Ok(())
}
fn pages(
    http: &Client,
    token: &str,
    url: &str,
    params: &[(&str, String)],
    field: &str,
) -> Result<Vec<Json>> {
    let mut values = Vec::new();
    let mut page = String::new();
    let mut seen = std::collections::HashSet::new();
    loop {
        let mut request = http.get(url).bearer_auth(token).query(params);
        if !page.is_empty() {
            request = request.query(&[("pageToken", &page)]);
        }
        let data = http::json(request.send()?)?;
        if let Some(items) = data[field].as_array() {
            values.extend(items.iter().cloned());
        }
        let Some(next) = data["nextPageToken"].as_str().filter(|s| !s.is_empty()) else {
            break;
        };
        if !seen.insert(next.to_owned()) {
            return Err(tr("Provider pagination repeated a page").into());
        }
        page = next.to_owned();
    }
    Ok(values)
}
pub fn calendars(http: &Client, token: &str) -> Result<Vec<Json>> {
    Ok(pages(http, token, &format!("{CALENDAR_API}users/me/calendarList"), &[], "items")?.into_iter()
        .map(|c| json!({"id":c["id"],"name":c["summary"],"primary":c["primary"].as_bool().unwrap_or(false)})).collect())
}
pub fn events(
    http: &Client,
    token: &str,
    calendar: &Json,
    start: &str,
    end: &str,
) -> Result<Vec<Json>> {
    let url = events_url(CALENDAR_API, text(calendar, "id")?)?;
    let params = [
        ("singleEvents", "true".into()),
        ("orderBy", "startTime".into()),
        ("timeMin", start.into()),
        ("timeMax", end.into()),
        ("maxResults", "2500".into()),
    ];
    pages(http, token, url.as_str(), &params, "items")?
        .into_iter()
        .filter(|e| e["status"] != "cancelled")
        .map(|e| normalize_event(&e, calendar))
        .collect()
}
fn events_url(base: &str, calendar: &str) -> Result<reqwest::Url> {
    let mut url = reqwest::Url::parse(base)?;
    url.path_segments_mut()
        .map_err(|_| tr("Invalid Google API URL"))?
        .pop_if_empty()
        .extend(["calendars", calendar, "events"]);
    Ok(url)
}
fn normalize_event(event: &Json, calendar: &Json) -> Result<Json> {
    let start = event["start"]["dateTime"]
        .as_str()
        .or_else(|| event["start"]["date"].as_str())
        .ok_or_else(|| tr("An event has no start date"))?;
    let end = event["end"]["dateTime"]
        .as_str()
        .or_else(|| event["end"]["date"].as_str())
        .ok_or_else(|| tr("An event has no end date"))?;
    let all_day = event["start"]["date"].is_string();
    if all_day {
        chrono::NaiveDate::parse_from_str(start, "%Y-%m-%d")?;
        chrono::NaiveDate::parse_from_str(end, "%Y-%m-%d")?;
    } else {
        chrono::DateTime::parse_from_rfc3339(start)?;
        chrono::DateTime::parse_from_rfc3339(end)?;
    }
    Ok(
        json!({"id":event["id"],"title":event["summary"].as_str().unwrap_or(""),"start":start,"end":end,"all_day":all_day,"calendar":calendar["id"],"calendar_name":calendar["name"],"url":event["htmlLink"]}),
    )
}
pub fn contacts(http: &Client, token: &str) -> Result<Vec<Json>> {
    let fields = [
        ("personFields", CONTACT_FIELDS.to_owned()),
        ("pageSize", "1000".into()),
    ];
    pages(
        http,
        token,
        &format!("{PEOPLE_API}people/me/connections"),
        &fields,
        "connections",
    )?
    .into_iter()
    .map(contact)
    .collect()
}
fn contact(person: Json) -> Result<Json> {
    Ok(
        json!({"id":person["resourceName"],"etag":person["etag"],"name":person["names"][0]["displayName"].as_str().unwrap_or(""),"given_name":person["names"][0]["givenName"].as_str().unwrap_or(""),"family_name":person["names"][0]["familyName"].as_str().unwrap_or(""),"email":person["emailAddresses"][0]["value"].as_str().unwrap_or(""),"phone":person["phoneNumbers"][0]["value"].as_str().unwrap_or(""),"raw":person}),
    )
}
pub fn save_contact(
    http: &Client,
    token: &str,
    existing: Option<&Json>,
    fields: &Json,
) -> Result<Json> {
    let person = existing
        .map(|c| c["raw"].clone())
        .unwrap_or_else(|| json!({}));
    let person = edited_person(person, fields);
    let request = if let Some(existing) = existing {
        let id = text(existing, "id")?;
        if !id.starts_with("people/") || id[7..].contains('/') {
            return Err(tr("Invalid Google contact identifier").into());
        }
        http.patch(format!("{PEOPLE_API}{id}:updateContact"))
            .query(&[
                ("updatePersonFields", "names,emailAddresses,phoneNumbers"),
                ("personFields", CONTACT_FIELDS),
            ])
    } else {
        http.post(format!("{PEOPLE_API}people:createContact"))
            .query(&[("personFields", CONTACT_FIELDS)])
    };
    updated_contact(request.bearer_auth(token).json(&person).send()?)
}
fn updated_contact(response: reqwest::blocking::Response) -> Result<Json> {
    if response.status().as_u16() == 400 {
        let body: Json = response.json().unwrap_or(Json::Null);
        let conflict = body["error"]["status"] == "FAILED_PRECONDITION"
            || body["error"]["errors"].as_array().is_some_and(|errors| {
                errors
                    .iter()
                    .any(|error| error["reason"] == "failedPrecondition")
            });
        return Err(if conflict {
            tr("This contact changed; reload it before editing")
        } else {
            trf!("Provider request failed (HTTP {status})", status = 400)
        }
        .into());
    }
    contact(http::json(response)?)
}
fn edited_person(mut person: Json, fields: &Json) -> Json {
    // Only the displayed first value changes; additional addresses and numbers stay intact.
    for (field, value) in [
        (
            "names",
            json!({"givenName":fields["given_name"],"familyName":fields["family_name"]}),
        ),
        ("emailAddresses", json!({"value":fields["email"]})),
        ("phoneNumbers", json!({"value":fields["phone"]})),
    ] {
        let mut values = person[field].as_array().cloned().unwrap_or_default();
        if values.is_empty() {
            values.push(value);
        } else {
            for (key, value) in value.as_object().expect("contact fields").iter() {
                values[0][key] = value.clone();
            }
        }
        person[field] = json!(values);
    }
    person
}
pub fn delete_contact(http: &Client, token: &str, contact: &Json) -> Result<()> {
    let id = text(contact, "id")?;
    if !id.starts_with("people/") || id[7..].contains('/') {
        return Err(tr("Invalid Google contact identifier").into());
    }
    // People deleteContact has no version precondition, so compare the current source first.
    let current = http::json(
        http.get(format!("{PEOPLE_API}{id}"))
            .bearer_auth(token)
            .query(&[("personFields", CONTACT_FIELDS)])
            .send()?,
    )?;
    if current["etag"] != contact["etag"] {
        return Err(tr("This contact changed; reload it before editing").into());
    }
    http::checked(
        http.delete(format!("{PEOPLE_API}{id}:deleteContact"))
            .bearer_auth(token)
            .send()?,
    )?;
    Ok(())
}
#[cfg(test)]
#[path = "google_tests.rs"]
mod tests;
