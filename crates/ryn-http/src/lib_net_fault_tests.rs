//! The kinds of the faults of the network: a failed request names its fault, and a web
//! page of a portal shows as one (`docs/storage.md`, "Faults of the computer", promise 3).

use super::*;
use std::net::TcpListener;

/// The fault of an error of ureq.
fn of(error: ureq::Error) -> Option<NetFault> {
    ureq_fault(&error)
}

/// The fault of an error of a socket of the kind `kind`.
fn of_kind(kind: io::ErrorKind) -> Option<NetFault> {
    io_fault(&io::Error::from(kind))
}

#[test]
fn a_web_page_is_a_web_page_in_any_case_and_after_white_space() {
    assert!(is_web_page(b"<!DOCTYPE html><html><body></body></html>"));
    assert!(is_web_page(b"<!doctype HTML>"));
    assert!(is_web_page(b"\r\n  \t<HTML lang=\"en\">"));
    assert!(is_web_page(b"\xEF\xBB\xBF<html>"));
    assert!(is_web_page(b"<html>"));
}

#[test]
fn json_a_file_and_an_empty_body_are_not_web_pages() {
    assert!(!is_web_page(b""));
    assert!(!is_web_page(b"   "));
    assert!(!is_web_page(br#"{"title":"<html>"}"#));
    assert!(!is_web_page(b"[]"));
    assert!(!is_web_page(b"\x1f\x8b\x08\x00"));
    assert!(!is_web_page(b"<?xml version=\"1.0\"?><feed/>"));
    assert!(!is_web_page(b"<!doctype"));
    assert!(!is_web_page(b"<htm"));
}

#[test]
fn a_response_with_a_web_page_says_so() {
    let page = Response::ok("<!DOCTYPE html><title>Wi-Fi</title>");
    assert!(page.is_web_page());
    assert!(!Response::ok(r#"{"items":[]}"#).is_web_page());
}

#[test]
fn a_time_limit_or_a_stall_is_slow() {
    let slow = Some(NetFault::Slow);
    assert_eq!(of(ureq::Error::Timeout(ureq::Timeout::Global)), slow);
    assert_eq!(of(ureq::Error::Timeout(ureq::Timeout::RecvBody)), slow);
    assert_eq!(of_kind(io::ErrorKind::TimedOut), slow);
}

#[test]
fn a_name_that_does_not_resolve_is_no_name() {
    let no_name = Some(NetFault::NoName);
    assert_eq!(of(ureq::Error::HostNotFound), no_name);
    // Not UI text: the words of the resolver of Linux.
    let words = "failed to lookup address information: Name or service not known";
    assert_eq!(of(ureq::Error::Io(io::Error::other(words))), no_name);
    assert_eq!(of_kind(io::ErrorKind::NetworkUnreachable), no_name);
}

#[test]
fn a_reset_a_refusal_and_an_early_end_are_lost() {
    for kind in [
        io::ErrorKind::ConnectionReset,
        io::ErrorKind::ConnectionRefused,
        io::ErrorKind::ConnectionAborted,
        io::ErrorKind::BrokenPipe,
        io::ErrorKind::UnexpectedEof,
    ] {
        let error = ureq::Error::Io(io::Error::from(kind));
        assert_eq!(of(error), Some(NetFault::Lost), "{kind:?}");
    }
    assert_eq!(of(ureq::Error::ConnectionFailed), Some(NetFault::Lost));
}

#[test]
fn an_error_of_the_request_itself_is_no_fault_of_the_network() {
    assert_eq!(of(ureq::Error::BadUri("x".into())), None);
    assert_eq!(of(ureq::Error::RequireHttpsOnly("http://a".into())), None);
    assert_eq!(of(ureq::Error::TooManyRedirects), None);
    assert_eq!(of(ureq::Error::BodyExceedsLimit(5)), None);
}

#[test]
fn an_error_of_ureq_inside_a_read_error_decides() {
    let stalled = io::Error::other(ureq::Error::Timeout(ureq::Timeout::RecvBody));
    assert_eq!(io_fault(&stalled), Some(NetFault::Slow));
    let too_large = io::Error::other(ureq::Error::BodyExceedsLimit(5));
    assert_eq!(io_fault(&too_large), None);
    assert_eq!(HttpError::of_read(&too_large).net_fault(), None);
}

#[test]
fn the_error_keeps_its_fault_and_the_words_of_the_client_once() {
    let error = HttpError::of_ureq(&ureq::Error::Timeout(ureq::Timeout::Global));
    assert_eq!(error.net_fault(), Some(NetFault::Slow));
    assert_eq!(error.to_string(), "network error: timeout: global");
    assert_eq!(HttpError::Transport("x".into()).net_fault(), None);
    let portal = HttpError::net(NetFault::Portal, "a web page");
    assert_eq!(portal.net_fault(), Some(NetFault::Portal));
}

#[test]
fn a_refused_connection_of_the_real_client_is_lost() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        listener.local_addr().expect("the address").port()
    };
    let client = UreqClient::allowing_plain_http();
    let error = client
        .send(&Request::get(format!("http://127.0.0.1:{port}/")))
        .expect_err("nothing listens on the port");
    assert_eq!(error.net_fault(), Some(NetFault::Lost), "{error}");
}

#[test]
fn a_host_that_closes_the_connection_at_once_is_lost() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let port = listener.local_addr().expect("the address").port();
    let server = std::thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            drop(stream);
        }
    });
    let client = UreqClient::allowing_plain_http();
    let error = client
        .send(&Request::get(format!("http://127.0.0.1:{port}/")))
        .expect_err("the host closed the connection");
    assert_eq!(error.net_fault(), Some(NetFault::Lost), "{error}");
    server.join().expect("the server thread");
}

#[test]
fn the_fake_fails_a_route_with_its_error() {
    let http = FakeHttp::new();
    http.on(Method::Get, "https://a.example/", Response::ok("ok"));
    let reset = HttpError::net(NetFault::Lost, "reset");
    http.fail(Method::Get, "https://a.example/down", reset.clone());
    let down = http.send(&Request::get("https://a.example/down/1"));
    assert_eq!(down, Err(reset));
    let up = http.send(&Request::get("https://a.example/up"));
    assert_eq!(up, Ok(Response::ok("ok")));
    assert_eq!(http.requests().len(), 2);
}
