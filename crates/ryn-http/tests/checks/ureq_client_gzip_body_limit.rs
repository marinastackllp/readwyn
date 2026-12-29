use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use flate2::Compression;
use flate2::write::GzEncoder;
use ryn_http::{HttpClient, Request, UreqClient};

const EXPANDED: usize = 2 << 20;

#[test]
fn sec_send_limits_decompressed_gzip_body() {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&vec![0u8; EXPANDED]).unwrap();
    let body = encoder.finish().unwrap();
    let limit = EXPANDED as u64 / 2;
    assert!(
        body.len() as u64 * 100 < limit,
        "the compressed body is small"
    );

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let _ = stream.read(&mut [0u8; 4096]);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(&[head.as_bytes(), &body].concat());
        }
    });

    let client = UreqClient::allowing_plain_http();
    let request = Request::get(format!("http://127.0.0.1:{port}/volumes"));
    let whole = client
        .send(&request.clone().limit(EXPANDED as u64))
        .unwrap();
    assert_eq!(whole.body.len(), EXPANDED);
    let error = client.send(&request.limit(limit)).unwrap_err().to_string();
    assert!(error.contains("larger than 1048576 bytes"), "{error}");
}
