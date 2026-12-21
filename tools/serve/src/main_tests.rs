use super::*;
use std::io::Write;

#[test]
fn a_request_gives_its_method_its_target_and_the_encodings_that_it_accepts() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    client
        .write_all(b"GET /blog/?x=1 HTTP/1.1\r\nHost: a\r\nACCEPT-ENCODING: gzip, br\r\n\r\n")
        .unwrap();
    let (server, _) = listener.accept().unwrap();
    let request = read_request(&server).unwrap();
    assert_eq!(request.method, "GET");
    assert_eq!(request.target, "/blog/?x=1");
    assert_eq!(request.accept_encoding, "gzip, br");
}

#[test]
fn a_response_is_never_cached_and_closes_the_connection() {
    assert_eq!(
        head("200 OK", "Content-Type: text/css\r\n", 12),
        "HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: 12\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
    );
}
