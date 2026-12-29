use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ryn_http::{HttpClient, MAX_REDIRECTS, Method, Request, UreqClient};

fn redirect_loop() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let count = Arc::new(AtomicUsize::new(0));
    let counted = count.clone();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut request = Vec::new();
            let mut buf = [0u8; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => request.extend_from_slice(&buf[..n]),
                }
            }
            let n = counted.fetch_add(1, Ordering::SeqCst);
            let head = format!(
                "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{port}/{n}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            let _ = stream.write_all(head.as_bytes());
        }
    });
    (port, count)
}

#[test]
fn sec_the_client_of_the_app_refuses_plain_http() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let client = UreqClient::default();
    assert!(client.send(&Request::get(url.clone())).is_err());
    assert!(client.download(&Request::get(url)).is_err());
    listener.set_nonblocking(true).unwrap();
    let connection = listener.accept().map(|(_, from)| from);
    let error = connection.expect_err("the client opened a connection");
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
}

#[test]
fn sec_a_chain_of_redirects_stops_after_the_limit() {
    let (port, count) = redirect_loop();
    let client = UreqClient::allowing_plain_http();
    let url = format!("http://127.0.0.1:{port}/");
    assert!(client.send(&Request::get(url)).is_err());
    assert_eq!(count.load(Ordering::SeqCst), MAX_REDIRECTS as usize + 1);
}

#[test]
fn a_client_tells_of_each_redirect_before_it_sends_the_request() {
    let (port, count) = redirect_loop();
    let hops = Mutex::new(Vec::new());
    let before_hop = |url: &str| {
        let sent = count.load(Ordering::SeqCst);
        hops.lock().unwrap().push((sent, url.to_owned()));
    };
    let first = format!("http://127.0.0.1:{port}/first");
    let client = UreqClient::allowing_plain_http();
    assert!(
        client
            .send_hops(&Request::get(&first), &before_hop)
            .is_err()
    );

    let mut expected = vec![(0, first)];
    for n in 0..MAX_REDIRECTS as usize {
        expected.push((n + 1, format!("http://127.0.0.1:{port}/{n}")));
    }
    assert_eq!(*hops.lock().unwrap(), expected);
}

fn requests_of_a_redirect(status: u16, method: Method) -> Vec<String> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        [
            format!("{status} Moved\r\nLocation: /next"),
            "200 OK".to_owned(),
        ]
        .map(|answer| {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = String::new();
            let mut buf = [0u8; 1024];
            let whole = |text: &str| {
                let (head, body) = text.split_once("\r\n\r\n")?;
                let sends = head.to_ascii_lowercase().contains("content-length: 6");
                (!sends || body.len() == 6).then_some(())
            };
            while whole(&request).is_none() {
                let n = stream.read(&mut buf).unwrap();
                assert!(n > 0, "a cut request: {request}");
                request.push_str(std::str::from_utf8(&buf[..n]).unwrap());
            }
            let answer =
                format!("HTTP/1.1 {answer}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            stream.write_all(answer.as_bytes()).unwrap();
            request
        })
        .to_vec()
    });
    let mut request = Request::get(format!("{url}/first"));
    request.method = method;
    request.headers = vec![
        ("Authorization".to_owned(), "Bearer s3cret".to_owned()),
        ("Content-Type".to_owned(), "text/plain".to_owned()),
        ("X-Other".to_owned(), "stays".to_owned()),
    ];
    if method != Method::Get {
        request.body = b"review".to_vec();
    }
    let response = UreqClient::allowing_plain_http().send(&request).unwrap();
    assert_eq!(response.status, 200);
    server.join().unwrap()
}

#[test]
fn sec_a_redirect_takes_no_sign_in_and_only_a_307_or_308_sends_the_body_again() {
    for (status, method, second, body) in [
        (302, Method::Get, "GET /next ", false),
        (301, Method::Post, "GET /next ", false),
        (302, Method::Put, "GET /next ", false),
        (303, Method::Post, "GET /next ", false),
        (307, Method::Post, "POST /next ", true),
        (308, Method::Put, "PUT /next ", true),
    ] {
        let requests = requests_of_a_redirect(status, method);
        let what = format!("{status} after {method:?}: {requests:?}");
        assert!(requests[0].contains("s3cret"), "{what}");
        assert!(!requests[1].contains("s3cret"), "{what}");
        assert!(requests[1].starts_with(second), "{what}");
        assert!(
            requests[1].to_ascii_lowercase().contains("x-other: stays"),
            "{what}"
        );
        assert_eq!(requests[1].ends_with("review"), body, "{what}");
        if method != Method::Get {
            let typed = requests[1].contains("text/plain");
            assert_eq!(typed, body, "{what}");
        }
    }
}
