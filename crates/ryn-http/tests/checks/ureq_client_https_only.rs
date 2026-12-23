use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ryn_http::{HttpClient, MAX_REDIRECTS, Request, UreqClient};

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
    let (port, count) = redirect_loop();
    let client = UreqClient::default();
    let url = format!("http://127.0.0.1:{port}/");
    assert!(client.send(&Request::get(url.clone())).is_err());
    assert!(client.download(&Request::get(url)).is_err());
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(300) {
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(count.load(Ordering::SeqCst), 0);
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
