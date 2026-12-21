use super::*;
use std::io::Read;

#[test]
fn form_round_trip_keeps_unicode() {
    let fields = vec![
        ("review[review]".to_owned(), "அறம் & more".to_owned()),
        ("a".to_owned(), "".to_owned()),
    ];
    let encoded = form_encode(&fields);
    assert_eq!(
        encoded
            .split('&')
            .next()
            .unwrap()
            .split('=')
            .next()
            .unwrap(),
        "review%5Breview%5D"
    );
    assert_eq!(parse_form(&encoded), fields);
}

#[test]
fn a_percent_sign_before_a_multibyte_character_stays() {
    assert_eq!(percent::decode_form("%xÄ"), "%xÄ");
    assert_eq!(percent::decode_form("%Ä1"), "%Ä1");
    assert_eq!(
        parse_form("a=%xÄ&b=1"),
        [("a".into(), "%xÄ".into()), ("b".into(), "1".into())]
    );
    // Only two hex digits are an escape: a sign is not a digit, and `+` stays a
    // space.
    assert_eq!(percent::decode_form("%+1"), "% 1");
}

#[test]
fn a_form_value_has_its_own_rule_for_each_odd_input() {
    let value = |text: &str| parse_form(&format!("a={text}")).remove(0).1;
    assert_eq!(value(""), "");
    assert_eq!(value("%"), "%");
    assert_eq!(value("%zz"), "%zz");
    assert_eq!(value("a+b%2Bc"), "a b+c");
    assert_eq!(value("%+41"), "% 41");
    assert_eq!(value("%ff"), "\u{fffd}");
    assert_eq!(value("%C3%84"), "Ä");
}

#[test]
fn an_escape_at_the_end_of_the_text_is_decoded() {
    assert_eq!(parse_form("a=%41"), [("a".to_owned(), "A".to_owned())]);
    assert_eq!(percent::decode_form("x%41"), "xA");
    assert_eq!(percent::decode_form("x%4"), "x%4");
    assert_eq!(percent::decode_form("x%"), "x%");
}

#[test]
fn fake_answers_from_routes_and_records_requests() {
    let fake = FakeHttp::new();
    fake.on(Method::Get, "https://example.test/a", Response::ok("first"));
    fake.on(
        Method::Get,
        "https://example.test/a",
        Response::ok("second"),
    );
    let response = fake
        .send(&Request::get("https://example.test/a?x=1"))
        .unwrap();
    assert_eq!(response.text(), "second");
    assert_eq!(
        fake.send(&Request::get("https://example.test/b"))
            .unwrap()
            .status,
        404
    );
    assert_eq!(fake.requests().len(), 2);
    assert_eq!(
        fake.requests()[0].query(),
        [("x".to_owned(), "1".to_owned())]
    );
}

fn read_all(mut download: Download) -> String {
    let mut text = String::new();
    download.body.read_to_string(&mut text).unwrap();
    text
}

#[test]
fn a_download_of_the_fake_gives_the_body_of_the_route() {
    let fake = FakeHttp::new();
    fake.on(
        Method::Get,
        "https://example.test/big",
        Response::ok("many bytes"),
    );
    let download = fake
        .download(&Request::get("https://example.test/big"))
        .unwrap();
    assert_eq!((download.status, download.length), (200, Some(10)));
    assert_eq!(read_all(download), "many bytes");
    let missing = fake
        .download(&Request::get("https://example.test/gone"))
        .unwrap();
    assert_eq!(missing.status, 404);
    assert_eq!(fake.requests_to(Method::Get, "example.test").len(), 2);
}

struct Stalls {
    pieces: Vec<Vec<u8>>,
}

impl Read for Stalls {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.pieces.is_empty() {
            std::thread::sleep(Duration::from_secs(3600));
            return Ok(0);
        }
        let piece = self.pieces.remove(0);
        buf[..piece.len()].copy_from_slice(&piece);
        Ok(piece.len())
    }
}

#[test]
fn a_watched_download_gives_the_body_and_its_end() {
    let body = Cursor::new(vec![7u8; DOWNLOAD_CHUNK * 3 + 5]);
    let mut watched = Watched::start(body, Duration::from_secs(10)).unwrap();
    let mut all = Vec::new();
    watched.read_to_end(&mut all).unwrap();
    assert_eq!(all, vec![7u8; DOWNLOAD_CHUNK * 3 + 5]);
    assert_eq!(watched.read(&mut [0u8; 8]).unwrap(), 0);
}

#[test]
fn a_download_that_stops_sending_fails_after_its_stall_time() {
    let body = Stalls {
        pieces: vec![b"abc".to_vec()],
    };
    let mut watched = Watched::start(body, Duration::from_millis(200)).unwrap();
    let mut buf = [0u8; 16];
    assert_eq!(watched.read(&mut buf).unwrap(), 3);
    let started = std::time::Instant::now();
    let error = watched.read(&mut buf).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn a_read_error_of_the_body_reaches_the_reader() {
    struct Fails;
    impl Read for Fails {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::ConnectionReset, "reset"))
        }
    }
    let mut watched = Watched::start(Fails, Duration::from_secs(10)).unwrap();
    let error = watched.read(&mut [0u8; 8]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::ConnectionReset);
}

/// The real client streams the body. The server is a socket on this computer, so the
/// test makes no call to the network.
#[test]
fn a_download_of_the_real_client_streams_the_body() {
    use std::io::Write;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let body = "x".repeat(100_000);
    let sent = body.clone();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = stream.read(&mut request).unwrap();
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            sent.len(),
            sent
        )
        .unwrap();
    });
    let url = format!("http://{address}/file");
    let download = UreqClient::allowing_plain_http()
        .download(&Request::get(url))
        .unwrap();
    assert_eq!((download.status, download.length), (200, Some(100_000)));
    assert_eq!(read_all(download), body);
    server.join().unwrap();
}

/// The client uses the crypto of aws-lc-rs, which the protocol uses too
/// (`ryn_protocol::tls`): the app links one crypto library, not also ring.
#[test]
fn the_client_uses_the_crypto_of_aws_lc_rs() {
    let client = UreqClient::default();
    let aws = format!("{:?}", rustls::crypto::aws_lc_rs::default_provider());
    for agent in [&client.agent, &client.downloads] {
        let provider = agent
            .config()
            .tls_config()
            .unversioned_rustls_crypto_provider()
            .clone()
            .expect("a crypto provider");
        assert_eq!(format!("{provider:?}"), aws);
    }
}

/// Both agents of the client of the app send https only and follow no redirect themselves:
/// the client follows each redirect by its policy (`redirect_allowed`), and ureq checks the
/// scheme of each call.
#[test]
fn sec_the_client_of_the_app_sends_https_only_and_follows_redirects_by_its_policy() {
    let client = UreqClient::default();
    assert!(client.careful);
    for agent in [&client.agent, &client.downloads] {
        let config = agent.config();
        assert!(config.https_only());
        assert_eq!(config.max_redirects(), 0);
    }
    let plain = UreqClient::allowing_plain_http();
    assert!(!plain.careful);
    for agent in [&plain.agent, &plain.downloads] {
        let config = agent.config();
        assert!(!config.https_only());
        assert_eq!(config.max_redirects(), 0);
    }
}

/// A host that sends the head of an answer and part of its body, then nothing, with the
/// connection open. After the stall time the download fails, and the client closes the
/// connection: no thread stays in a read of the socket.
#[test]
fn sec_a_stalled_download_closes_its_connection() {
    use std::io::Write;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (closed, is_closed) = mpsc::channel();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = stream.read(&mut request).unwrap();
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n0123456789")
            .unwrap();
        stream.flush().unwrap();
        // The client closes the connection: a read ends with 0 bytes or an error other
        // than the time limit of this read.
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let read = stream.read(&mut request);
        let open = matches!(&read, Err(e)
            if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut));
        let _ = closed.send(!open);
    });
    let client = UreqClient::build(false, Duration::from_millis(300));
    let mut download = client
        .download(&Request::get(format!("http://{address}/file")))
        .unwrap();
    let mut all = Vec::new();
    let error = download.body.read_to_end(&mut all).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    drop(download);
    assert!(
        is_closed.recv_timeout(Duration::from_secs(20)).unwrap(),
        "the connection of a stalled download stays open: its reader thread is still in a read"
    );
    server.join().unwrap();
}

/// A request with a small limit keeps no more of the body than its limit: a larger body
/// fails the request, and a body within the limit reads whole. The server is a socket on
/// this computer, so the test makes no call to the network.
#[test]
fn sec_a_request_with_a_limit_fails_on_a_larger_body() {
    use std::io::Write;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let body = "x".repeat(100_000);
    let sent = body.clone();
    let server = std::thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request).unwrap();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                sent.len(),
                sent
            );
        }
    });
    let url = format!("http://{address}/latest.json");
    let client = UreqClient::allowing_plain_http();
    assert!(client.send(&Request::get(&url).limit(1_000)).is_err());
    let whole = client.send(&Request::get(&url).limit(100_000)).unwrap();
    assert_eq!(whole.body, body.as_bytes());
    server.join().unwrap();
}

#[test]
fn the_limit_of_a_request_is_at_most_the_body_limit() {
    assert_eq!(Request::get("https://example.test/").limit, BODY_LIMIT);
    assert_eq!(
        Request::get("https://example.test/").limit(u64::MAX).limit,
        BODY_LIMIT
    );
    assert_eq!(Request::get("https://example.test/").limit(10).limit, 10);
}

/// An answer 416 with the header `Content-Range` `content_range`.
fn unsatisfiable(content_range: Option<&str>) -> Download {
    Download {
        status: 416,
        length: Some(0),
        content_range: content_range.map(str::to_owned),
        body: Box::new(std::io::Cursor::new(Vec::new())),
    }
}

#[test]
fn the_complete_length_is_the_number_after_the_slash_of_content_range() {
    assert_eq!(
        unsatisfiable(Some("bytes */32")).complete_length(),
        Some(32)
    );
    assert_eq!(
        unsatisfiable(Some("bytes 4-31/32")).complete_length(),
        Some(32)
    );
    assert_eq!(unsatisfiable(Some("Bytes */0")).complete_length(), Some(0));
    assert_eq!(
        unsatisfiable(Some(" bytes  */32 ")).complete_length(),
        Some(32)
    );
}

#[test]
fn a_content_range_without_a_complete_length_gives_none() {
    for range in [
        None,
        Some("bytes 4-31/*"),
        Some("bytes */"),
        Some("bytes */-1"),
        Some("bytes */3x"),
        Some("bytes */+3"),
        Some("items */32"),
        Some("nonsense"),
    ] {
        assert_eq!(unsatisfiable(range).complete_length(), None, "{range:?}");
    }
}
