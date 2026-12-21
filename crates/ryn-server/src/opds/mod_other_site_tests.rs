//! A request that a browser makes for a page of another site gets no answer of the
//! catalogue (`docs/security.md`, "The Readwyn server").

use super::*;

fn request(fields: &str) -> http::Request {
    let head = format!(
        "GET /opds/l/books/1/epub3/a.epub HTTP/1.1\r\nHost: localhost:7314\r\n{fields}\r\n"
    );
    http::read_request(&mut std::io::BufReader::new(head.as_bytes()))
        .ok()
        .unwrap()
}

#[test]
fn sec_an_image_of_a_page_of_another_site_is_refused() {
    let image = request(
        "Authorization: Basic YTpi\r\nReferer: https://evil.example/\r\nSec-Fetch-Site: cross-site\r\nSec-Fetch-Mode: no-cors\r\nSec-Fetch-Dest: image\r\n",
    );
    assert!(is_from_another_site(&image));
    assert!(is_from_another_site(&request(
        "Sec-Fetch-Site: same-site\r\n"
    )));
}

#[test]
fn a_reader_app_and_a_typed_address_are_answered() {
    assert!(!is_from_another_site(&request(
        "Authorization: Basic YTpi\r\n"
    )));
    assert!(!is_from_another_site(&request("Sec-Fetch-Site: none\r\n")));
    assert!(!is_from_another_site(&request(
        "Sec-Fetch-Site: same-origin\r\n"
    )));
}
