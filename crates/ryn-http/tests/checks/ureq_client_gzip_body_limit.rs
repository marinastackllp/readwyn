use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use flate2::Compression;
use flate2::write::GzEncoder;
use ryn_http::{HttpClient, Request, UreqClient};

const LIMIT: usize = 64 * 1024 * 1024;

/// A gzip body of about 72 KB that expands to 72 MB: 72 gzip members, each one MB of
/// zeros. A gzip reader decodes concatenated members as one stream.
fn bomb() -> (Vec<u8>, usize) {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&vec![0u8; 1024 * 1024]).unwrap();
    let member = encoder.finish().unwrap();
    let members = 72;
    let mut body = Vec::with_capacity(member.len() * members);
    for _ in 0..members {
        body.extend_from_slice(&member);
    }
    (body, members * 1024 * 1024)
}

#[test]
fn sec_send_limits_decompressed_gzip_body() {
    let (body, expanded) = bomb();
    assert!(body.len() < LIMIT / 100, "the compressed body is small");
    assert!(expanded > LIMIT, "the expanded body is over the limit");

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            stream
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let mut request = Vec::new();
            let mut buf = [0u8; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => request.extend_from_slice(&buf[..n]),
                }
            }
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
    });

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let client = UreqClient::allowing_plain_http();
        let result = client.send(&Request::get(format!("http://127.0.0.1:{port}/volumes")));
        let _ = tx.send(result.map(|r| r.body.len()));
    });
    let result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("send answers within 10 s");
    match result {
        Err(_) => {}
        Ok(len) => assert!(
            len <= LIMIT,
            "send returned a body of {len} bytes from a gzip body of about 72 KB: the 64 MB limit counts only the compressed bytes"
        ),
    }
}
