use super::{Result, http, text};
use fuze::i18n::tr;
use reqwest::{Method, blocking::Client};
use serde_json::{Value as Json, json};

const CALDAV: &str = "https://caldav.icloud.com/";
const CARDDAV: &str = "https://contacts.icloud.com/";

#[derive(Clone, Default, Debug)]
pub struct Node {
    pub name: String,
    pub text: String,
    pub children: Vec<Node>,
    pub attributes: std::collections::HashMap<String, String>,
}
impl Node {
    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|n| n.name == name)
    }
    pub fn descendants<'a>(&'a self, name: &str, out: &mut Vec<&'a Node>) {
        if self.name == name {
            out.push(self);
        }
        for node in &self.children {
            node.descendants(name, out);
        }
    }
    pub fn value(&self, name: &str) -> &str {
        self.child(name).map_or("", |n| n.text.as_str())
    }
}
fn xml(input: &str) -> Result<Node> {
    use quick_xml::{Reader, events::Event};
    let mut reader = Reader::from_str(input);
    reader.config_mut().expand_empty_elements = true;
    let mut stack = vec![Node::default()];
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let mut attributes = std::collections::HashMap::new();
                for attribute in e.attributes() {
                    let attribute = attribute?;
                    attributes.insert(
                        attribute.key.local_name().as_ref().to_owned(),
                        quick_xml::escape::unescape(attribute.value.as_ref())?.into_owned(),
                    );
                }
                stack.push(Node {
                    name: e.local_name().as_ref().to_owned(),
                    attributes,
                    ..Node::default()
                });
            }
            Event::End(_) => {
                if stack.len() < 2 {
                    return Err(tr("Invalid provider XML").into());
                }
                let node = stack.pop().expect("an open element");
                stack
                    .last_mut()
                    .expect("the document node")
                    .children
                    .push(node);
            }
            Event::Text(e) => {
                stack
                    .last_mut()
                    .expect("the document node")
                    .text
                    .push_str(e.as_ref());
            }
            Event::CData(e) => {
                stack
                    .last_mut()
                    .expect("the document node")
                    .text
                    .push_str(e.as_ref());
            }
            Event::GeneralRef(e) => {
                let name = e.as_ref();
                let escaped = format!("&{name};");
                stack
                    .last_mut()
                    .expect("the document node")
                    .text
                    .push_str(&quick_xml::escape::unescape(&escaped)?);
            }
            Event::DocType(_) => return Err(tr("Provider XML contains a document type").into()),
            Event::Eof => break,
            _ => {}
        }
    }
    if stack.len() != 1 {
        return Err(tr("Incomplete provider XML").into());
    }
    Ok(stack.pop().expect("the document node"))
}

pub struct Dav<'a> {
    pub http: &'a Client,
    pub account: &'a str,
    pub password: &'a str,
}
impl<'a> Dav<'a> {
    fn request(&self, method: &str, url: &str, depth: &str, body: &str) -> Result<Node> {
        let mut url = http::icloud_url(url, "")?;
        for _ in 0..5 {
            let response = self
                .http
                .request(Method::from_bytes(method.as_bytes())?, url.clone())
                .basic_auth(self.account, Some(self.password))
                .header("Depth", depth)
                .header("Content-Type", "application/xml; charset=utf-8")
                .body(body.to_owned())
                .send()?;
            if response.status().is_redirection() {
                let location = response
                    .headers()
                    .get("Location")
                    .ok_or_else(|| tr("iCloud redirected without an address"))?
                    .to_str()?;
                url = http::icloud_url(url.as_str(), location)?;
                continue;
            }
            let data = http::checked(response)?.text()?;
            return xml(&data);
        }
        Err(tr("Too many iCloud redirects").into())
    }
    fn props(&self, url: &str, depth: &str, properties: &str) -> Result<Vec<(String, Node)>> {
        let body = format!(
            "<d:propfind xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:a=\"urn:ietf:params:xml:ns:carddav\"><d:prop>{properties}</d:prop></d:propfind>"
        );
        resources(&self.request("PROPFIND", url, depth, &body)?)
    }
    pub fn discover(&self, calendar: bool) -> Result<Vec<Json>> {
        let origin = if calendar { CALDAV } else { CARDDAV };
        let principal = self
            .props(origin, "0", "<d:current-user-principal/>")?
            .into_iter()
            .find_map(|(_, p)| {
                p.child("current-user-principal")
                    .map(|n| n.value("href").to_owned())
            })
            .filter(|s| !s.is_empty())
            .ok_or_else(|| tr("iCloud did not return an account principal"))?;
        let principal = http::icloud_url(origin, &principal)?;
        let (property, query, kind) = if calendar {
            ("calendar-home-set", "<c:calendar-home-set/>", "calendar")
        } else {
            (
                "addressbook-home-set",
                "<a:addressbook-home-set/>",
                "addressbook",
            )
        };
        let homes = self.props(principal.as_str(), "0", query)?;
        let home = homes
            .into_iter()
            .find_map(|(_, p)| p.child(property).map(|n| n.value("href").to_owned()))
            .filter(|s| !s.is_empty())
            .ok_or_else(|| tr("iCloud did not return a collection home"))?;
        let home = http::icloud_url(principal.as_str(), &home)?;
        let mut collections = Vec::new();
        for (href, p) in self.props(
            home.as_str(),
            "1",
            "<d:resourcetype/><d:displayname/><c:supported-calendar-component-set/>",
        )? {
            if calendar
                && p.child("supported-calendar-component-set")
                    .is_some_and(|set| {
                        !set.children.iter().any(|c| {
                            c.attributes
                                .get("name")
                                .is_some_and(|name| name == "VEVENT")
                        })
                    })
            {
                continue;
            }
            if p.child("resourcetype")
                .is_some_and(|r| r.child(kind).is_some())
            {
                let url = http::icloud_url(home.as_str(), &href)?;
                collections.push(json!({"id":url.as_str(),"name":p.value("displayname")}));
            }
        }
        Ok(collections)
    }
    pub fn events(&self, calendar: &Json, start: &str, end: &str) -> Result<Vec<Json>> {
        let url = text(calendar, "id")?;
        let start = chrono::DateTime::parse_from_rfc3339(start)?
            .format("%Y%m%dT%H%M%SZ")
            .to_string();
        let end = chrono::DateTime::parse_from_rfc3339(end)?
            .format("%Y%m%dT%H%M%SZ")
            .to_string();
        let body = format!(
            "<c:calendar-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/><c:calendar-data><c:expand start=\"{start}\" end=\"{end}\"/></c:calendar-data></d:prop><c:filter><c:comp-filter name=\"VCALENDAR\"><c:comp-filter name=\"VEVENT\"><c:time-range start=\"{start}\" end=\"{end}\"/></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>"
        );
        let mut events = Vec::new();
        for (_, p) in resources(&self.request("REPORT", url, "1", &body)?)? {
            let data = p.value("calendar-data");
            if data.is_empty() {
                return Err(tr("iCloud omitted a calendar resource").into());
            }
            events.extend(super::icalendar::events(data, calendar)?);
        }
        Ok(events)
    }
    pub fn contacts(&self, books: &[Json]) -> Result<Vec<Json>> {
        let mut contacts = Vec::new();
        let body = "<a:addressbook-query xmlns:d=\"DAV:\" xmlns:a=\"urn:ietf:params:xml:ns:carddav\"><d:prop><d:getetag/><a:address-data/></d:prop><a:filter/></a:addressbook-query>";
        for book in books {
            let url = text(book, "id")?;
            for (href, p) in resources(&self.request("REPORT", url, "1", body)?)? {
                let url = http::icloud_url(url, &href)?;
                contacts.push(super::vcard::contact(
                    url.as_str(),
                    p.value("getetag"),
                    p.value("address-data"),
                    text(book, "id")?,
                )?);
            }
        }
        Ok(contacts)
    }
    pub fn save_contact(&self, existing: Option<&Json>, fields: &Json, book: &str) -> Result<()> {
        let nonce = oauth2::CsrfToken::new_random().secret().to_owned();
        let id = existing
            .map(|c| text(c, "id"))
            .transpose()?
            .map(str::to_owned)
            .unwrap_or(format!(
                "{}{nonce}.vcf",
                if book.ends_with('/') {
                    book.to_owned()
                } else {
                    format!("{book}/")
                }
            ));
        let url = http::icloud_url(book, &id)?;
        let raw = super::vcard::edit(
            existing.map(|c| text(c, "raw")).transpose()?,
            fields,
            &nonce,
        )?;
        let mut request = self
            .http
            .put(url)
            .basic_auth(self.account, Some(self.password))
            .header("Content-Type", "text/vcard; charset=utf-8")
            .body(raw);
        request = if let Some(c) = existing {
            request.header("If-Match", text(c, "etag")?)
        } else {
            request.header("If-None-Match", "*")
        };
        http::checked(request.send()?)?;
        Ok(())
    }
    pub fn delete_contact(&self, contact: &Json) -> Result<()> {
        let url = http::icloud_url(text(contact, "book")?, text(contact, "id")?)?;
        http::checked(
            self.http
                .delete(url)
                .basic_auth(self.account, Some(self.password))
                .header("If-Match", text(contact, "etag")?)
                .send()?,
        )?;
        Ok(())
    }
}
fn resources(root: &Node) -> Result<Vec<(String, Node)>> {
    if root.child("multistatus").is_none() {
        return Err(tr("Invalid provider XML").into());
    }
    let mut responses = Vec::new();
    root.descendants("response", &mut responses);
    let mut result = Vec::new();
    for response in responses {
        let href = response.value("href").to_owned();
        if href.is_empty() {
            return Err(tr("A DAV response has no resource address").into());
        }
        let status = response.value("status");
        if !status.is_empty()
            && !status
                .split_whitespace()
                .nth(1)
                .is_some_and(|s| s.starts_with('2'))
        {
            return Err(tr("iCloud refused a resource").into());
        }
        let mut prop = Node::default();
        for part in response.children.iter().filter(|n| n.name == "propstat") {
            if part.value("status").split_whitespace().nth(1) != Some("200") {
                // Discovery routinely reports absent optional properties as 404.
                if part.value("status").split_whitespace().nth(1) == Some("404") {
                    continue;
                }
                return Err(tr("iCloud refused resource properties").into());
            }
            if let Some(properties) = part.child("prop") {
                for node in &properties.children {
                    prop.children.push(node.clone());
                }
            }
        }
        result.push((href, prop));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xml_decodes_vcards_and_refuses_entities_and_failed_resources() {
        let root = xml("<d:multistatus xmlns:d='DAV:'><d:response><d:href>/card</d:href><d:propstat><d:prop><d:displayname>Tom &amp; Co</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>").unwrap();
        assert_eq!(
            resources(&root).unwrap()[0].1.value("displayname"),
            "Tom & Co"
        );
        assert!(xml("<!DOCTYPE x SYSTEM 'file:///secret'><x/>").is_err());
        assert!(
            resources(
                &xml(
                    "<response><href>/card</href><status>HTTP/1.1 403 Forbidden</status></response>"
                )
                .unwrap()
            )
            .is_err()
        );
    }
}
