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
    assert!(matches!(read("GET /\r\n\r\n"), Err(ReadError::Bad)));
    assert!(matches!(
        read("GET /%zz HTTP/1.1\r\n\r\n"),
        Err(ReadError::Bad)
    ));
    assert!(matches!(
        read("GET / HTTP/1.1\r\nHost"),
        Err(ReadError::Bad)
    ));
    assert!(matches!(read(""), Err(ReadError::Closed)));
    let long = format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(MAX_HEAD));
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
        "POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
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
    use std::io::Write;
    use std::net::{TcpListener, TcpStream};
    use std::time::{Duration, Instant};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    // One byte every 100 ms: no single read waits long, but the head never ends.
    let sender = std::thread::spawn(move || {
        let mut client = TcpStream::connect(address).unwrap();
        for _ in 0..40 {
            if client.write_all(b"G").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    let (stream, _) = listener.accept().unwrap();
    let started = Instant::now();
    let reader = Deadline::new(stream);
    reader.set(started + Duration::from_millis(500));
    let mut buffered = io::BufReader::new(reader);
    assert!(matches!(
        read_request(&mut buffered),
        Err(ReadError::Closed | ReadError::Io(_))
    ));
    let took = started.elapsed();
    assert!(took < Duration::from_millis(900), "{took:?}");
    drop(buffered);
    sender.join().unwrap();
}

#[test]
fn percent_encoding_round_trips() {
    let text = "Sid’s library / 2";
    assert_eq!(
        percent::decode_strict(&percent::encode(text)).as_deref(),
        Some(text)
    );
    assert_eq!(percent::encode("a b"), "a%20b");
}
