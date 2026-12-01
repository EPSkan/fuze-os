use super::Result;
use fuze::i18n::tr;
use fuze::tr as trf;
use reqwest::blocking::{Client, Response};
use serde_json::Value as Json;
use std::time::Duration;

pub fn client() -> Result<Client> {
    Ok(Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(45))
        .build()?)
}

pub fn checked(response: Response) -> Result<Response> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    // Provider bodies can contain personal data or credentials, so only expose the status.
    Err(match status.as_u16() {
        401 | 403 => tr("Authentication refused; reconnect the account"),
        412 => tr("This contact changed; reload it before editing"),
        429 => tr("The provider rate limit was reached; try again later"),
        _ => trf!(
            "Provider request failed (HTTP {status})",
            status = status.as_u16()
        ),
    }
    .into())
}

pub fn json(response: Response) -> Result<Json> {
    Ok(checked(response)?.json()?)
}

pub fn icloud_url(base: &str, href: &str) -> Result<reqwest::Url> {
    let url = reqwest::Url::parse(base)?.join(href)?;
    let host = url.host_str().ok_or_else(|| tr("Missing iCloud host"))?;
    if url.scheme() != "https"
        || !(host == "icloud.com" || host.ends_with(".icloud.com"))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some_and(|p| p != 443)
    {
        return Err(tr("The discovered address is outside iCloud").into());
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovered_addresses_cannot_export_credentials() {
        for href in [
            "https://icloud.com.attacker.test/",
            "http://caldav.icloud.com/",
            "https://user@caldav.icloud.com/",
            "//attacker.test/",
            "https://p01-caldav.icloud.com:1234/",
        ] {
            assert!(icloud_url("https://caldav.icloud.com/", href).is_err());
        }
        assert_eq!(
            icloud_url("https://caldav.icloud.com/", "/123/principal/")
                .unwrap()
                .host_str(),
            Some("caldav.icloud.com")
        );
    }
}
