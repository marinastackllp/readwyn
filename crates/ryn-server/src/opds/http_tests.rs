use super::*;

fn read(text: &str) -> Result<Request, ReadError> {
    read_request(&mut io::BufReader::new(text.as_bytes()))
}

#[test]
fn a_request_gives_its_path_query_and_credentials() {
    let request = read(
        "GET /opds/home%20library/search?q=jane+eyre&page=2 HTTP/1.1\r\nHost: x\r\nAuthorization: Basic Ym9veDprN21xLTJ4ZnA=\r\n\r\n",
    )
    .unwrap();
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, "/opds/home library/search");
    assert_eq!(request.segments, ["opds", "home library", "search"]);
    let slash = read("GET /opds/l/authors/AC%2FDC HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
    assert_eq!(slash.segments, ["opds", "l", "authors", "AC/DC"]);
    assert_eq!(request.param("q"), Some("jane eyre"));
    assert_eq!(request.param("page"), Some("2"));
    assert_eq!(
        request.basic_auth(),
        Some(("boox".to_owned(), "k7mq-2xfp".to_owned()))
    );
    assert!(!request.close);
}

#[test]
fn http_1_0_closes_unless_it_keeps_the_connection_alive() {
    assert!(read("GET / HTTP/1.0\r\n\r\n").unwrap().close);
    assert!(
        !read("GET / HTTP/1.0\r\nConnection: keep-alive\r\n\r\n")
            .unwrap()
            .close
    );
    assert!(
        read("GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .unwrap()
            .close
    );
}

#[test]
fn a_broken_request_is_refused() {
    assert!(matches!(
        read("GET /\r\nHost: x\r\n\r\n"),
        Err(ReadError::Bad)
    ));
    assert!(read("GET / HTTP/1.1\r\nHost: x\r\n\r\n").is_ok());
    assert!(matches!(
        read("GET /%zz HTTP/1.1\r\nHost: x\r\n\r\n"),
        Err(ReadError::Bad)
    ));
    assert!(matches!(
        read("GET / HTTP/1.1\r\nHost"),
        Err(ReadError::Bad)
    ));
    assert!(matches!(read(""), Err(ReadError::Closed)));
    let long = format!("GET /{} HTTP/1.1\r\nHost: x\r\n\r\n", "a".repeat(MAX_HEAD));
    assert!(matches!(read(&long), Err(ReadError::Bad)));
}

#[test]
fn two_requests_follow_each_other_on_one_connection() {
    let mut input = io::BufReader::new(
        "POST /a HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\n\r\nabcGET /b HTTP/1.1\r\nHost: x\r\n\r\n".as_bytes(),
    );
    assert_eq!(read_request(&mut input).unwrap().path, "/a");
    assert_eq!(read_request(&mut input).unwrap().path, "/b");
    assert!(matches!(read_request(&mut input), Err(ReadError::Closed)));
}

#[test]
fn a_large_body_is_refused_before_it_is_read() {
    let big = format!(
        "POST / HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n",
        MAX_BODY + 1
    );
    assert!(matches!(read(&big), Err(ReadError::Bad)));
    let small = format!(
        "POST / HTTP/1.1\r\nHost: x\r\nContent-Length: {MAX_BODY}\r\n\r\n{}",
        "x".repeat(MAX_BODY as usize)
    );
    assert!(read(&small).is_ok());
}

#[test]
fn a_request_head_that_comes_too_slowly_ends_at_its_deadline() {
    use std::net::{TcpListener, TcpStream};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (stream, _) = listener.accept().unwrap();
    client.write_all(b"GE").unwrap();
    let mut reader = Deadline::new(stream);
    let mut byte = [0u8];

    reader.set(Instant::now() + Duration::from_secs(60));
    assert_eq!(reader.read(&mut byte).unwrap(), 1);
    reader.set(Instant::now());
    let late = reader.read(&mut byte).unwrap_err();
    assert_eq!(late.kind(), io::ErrorKind::TimedOut);

    reader.set(Instant::now() + Duration::from_secs(60));
    assert_eq!(reader.read(&mut byte).unwrap(), 1);
    reader.set(Instant::now() + Duration::from_millis(1));
    assert!(reader.read(&mut byte).is_err(), "no byte came, and no end");
}
