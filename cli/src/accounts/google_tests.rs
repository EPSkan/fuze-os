use super::*;
#[test]
fn stale_google_contacts_report_a_conflict_without_provider_details() {
    let (url, thread) = server(vec![(
        400,
        r#"{"error":{"errors":[{"reason":"failedPrecondition","message":"private contact details"}]}}"#,
    )]);
    let response = http::client().unwrap().get(url).send().unwrap();
    assert_eq!(
        updated_contact(response).unwrap_err().to_string(),
        tr("This contact changed; reload it before editing")
    );
    thread.join().unwrap();
}
#[test]
fn callback_requires_the_current_state_and_unique_parameters() {
    let state = CsrfToken::new("expected".into());
    assert_eq!(
        parse_callback(
            "GET /oauth2/callback?code=one&state=expected HTTP/1.1",
            &state
        )
        .unwrap(),
        "one"
    );
    for target in [
        "?code=x&state=wrong",
        "?code=x&state=expected&state=expected",
        "?state=expected&error=access_denied",
        "?code=&state=expected",
    ] {
        assert!(parse_callback(&format!("GET /oauth2/callback{target} HTTP/1.1"), &state).is_err());
    }
    assert!(parse_callback("GET /favicon.ico HTTP/1.1", &state).is_err());
}
#[test]
fn callback_expires_without_an_authorization() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    assert!(
        callback(
            &listener,
            &CsrfToken::new_random(),
            Duration::ZERO,
            "refused",
            || Ok(false)
        )
        .is_err()
    );
}
#[test]
fn abandoning_the_browser_stops_the_receiver_immediately() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let start = Instant::now();
    assert!(
        callback(
            &listener,
            &CsrfToken::new_random(),
            Duration::from_secs(600),
            "refused",
            || Ok(true)
        )
        .is_err()
    );
    assert!(start.elapsed() < Duration::from_secs(1));
}
#[test]
fn events_keep_civil_dates_and_timezone_offsets() {
    let cal = json!({"id":"a","name":"Work"});
    let e = json!({"start":{"date":"2026-10-25"},"end":{"date":"2026-10-26"}});
    assert_eq!(normalize_event(&e, &cal).unwrap()["all_day"], true);
    let e = json!({"start":{"dateTime":"2026-10-25T02:30:00+02:00"},"end":{"dateTime":"2026-10-25T02:30:00+01:00"}});
    assert_eq!(
        normalize_event(&e, &cal).unwrap()["end"],
        "2026-10-25T02:30:00+01:00"
    );
}

fn server(responses: Vec<(u16, &'static str)>) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let thread = std::thread::spawn(move || {
        let mut requests = Vec::new();
        for (status, body) in responses {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = String::new();
            let mut reader = BufReader::new(&stream);
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" || line.is_empty() {
                    break;
                }
                request.push_str(&line);
            }
            requests.push(request);
            write!(stream,"HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        requests
    });
    (url, thread)
}
#[test]
fn all_pages_are_read_and_provider_failures_never_return_partial_data() {
    let (url, thread) = server(vec![
        (
            200,
            r#"{"items":[{"id":"first"}],"nextPageToken":"second"}"#,
        ),
        (200, r#"{"items":[{"id":"second"}]}"#),
    ]);
    let result = pages(
        &http::client().unwrap(),
        "fixture-token",
        &url,
        &[],
        "items",
    )
    .unwrap();
    assert_eq!(result.len(), 2);
    let requests = thread.join().unwrap();
    assert!(requests[1].contains("pageToken=second"));
    let (url, thread) = server(vec![
        (
            200,
            r#"{"items":[{"id":"first"}],"nextPageToken":"second"}"#,
        ),
        (429, r#"{"secret":"must-not-be-displayed"}"#),
    ]);
    let error = pages(
        &http::client().unwrap(),
        "fixture-token",
        &url,
        &[],
        "items",
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("rate limit"));
    assert!(!error.contains("must-not-be-displayed"));
    thread.join().unwrap();
}
#[test]
fn provider_pagination_cannot_loop_forever() {
    let (url, thread) = server(vec![
        (200, r#"{"nextPageToken":"again"}"#),
        (200, r#"{"nextPageToken":"again"}"#),
    ]);
    assert!(pages(&http::client().unwrap(), "fixture", &url, &[], "items").is_err());
    thread.join().unwrap();
}

#[test]
fn calendar_paths_encode_one_resource_without_an_empty_segment() {
    let (url, thread) = server(vec![(200, r#"{"items":[]}"#)]);
    let path = events_url(&format!("{url}calendar/v3/"), "shared/name@example.invalid").unwrap();
    pages(
        &http::client().unwrap(),
        "fixture",
        path.as_str(),
        &[],
        "items",
    )
    .unwrap();
    let requests = thread.join().unwrap();
    assert!(
        requests[0].starts_with("GET /calendar/v3/calendars/shared%2Fname@example.invalid/events ")
    );
}

#[test]
fn editing_preserves_labels_additional_values_and_unedited_name_parts() {
    let original = json!({"etag":"version", "names":[{"givenName":"Old","middleName":"Middle","honorificPrefix":"Dr."}],"emailAddresses":[{"value":"old@example.invalid","type":"work"},{"value":"other@example.invalid"}],"metadata":{"sources":[{"etag":"source"}]}});
    let fields =
        json!({"given_name":"New","family_name":"Name","email":"new@example.invalid","phone":""});
    let edited = edited_person(original, &fields);
    assert_eq!(edited["names"][0]["middleName"], "Middle");
    assert_eq!(edited["names"][0]["honorificPrefix"], "Dr.");
    assert_eq!(edited["emailAddresses"][0]["type"], "work");
    assert_eq!(
        edited["emailAddresses"][1]["value"],
        "other@example.invalid"
    );
    assert_eq!(edited["metadata"]["sources"][0]["etag"], "source");
}

#[test]
fn an_unrelated_local_request_does_not_consume_the_oauth_session() {
    use std::net::TcpStream;
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let state = CsrfToken::new("expected".into());
    let thread = std::thread::spawn(move || {
        let (code, mut stream) =
            callback(&listener, &state, Duration::from_secs(3), "refused", || {
                Ok(false)
            })
            .unwrap();
        respond(&mut stream, true, "connected").unwrap();
        code
    });
    for target in [
        "/oauth2/callback?code=attacker&state=wrong",
        "/oauth2/callback?code=accepted&state=expected",
    ] {
        let mut stream = TcpStream::connect(address).unwrap();
        write!(stream, "GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        assert!(response.starts_with(if target.contains("wrong") {
            "HTTP/1.1 400"
        } else {
            "HTTP/1.1 200"
        }));
    }
    assert_eq!(thread.join().unwrap(), "accepted");
}
