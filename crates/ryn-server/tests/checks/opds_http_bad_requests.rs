use ryn_server::opds::http::{ReadError, read_request};

fn read(text: &[u8]) -> Result<ryn_server::opds::http::Request, ReadError> {
    let mut input: &[u8] = text;
    read_request(&mut input)
}

#[test]
fn fuzz_a_request_target_with_a_broken_escape_or_bytes_that_are_not_utf_8_is_refused() {
    let get = |target: &str| read(format!("GET {target} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes());
    for target in [
        "/opds/%zz",
        "/opds/a%",
        "/opds/%ff",
        "/opds/%+A",
        "/opds?q=%4",
        "/opds?q=%ff",
        "/opds?q=%+4",
    ] {
        assert!(matches!(get(target), Err(ReadError::Bad)), "{target}");
    }
    let request = get("/opds/a+b?q=c+d%2Be").ok().unwrap();
    assert_eq!(request.path, "/opds/a+b");
    assert_eq!(request.query, [("q".to_owned(), "c d+e".to_owned())]);
}

#[test]
fn fuzz_repeated_equal_content_lengths_frame_the_body() {
    let mut input: &[u8] =
        b"POST /a HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\ncontent-length: 3\r\n\r\nabcGET /b HTTP/1.1\r\nHost: x\r\n\r\n";
    assert_eq!(read_request(&mut input).unwrap().path, "/a");
    assert_eq!(read_request(&mut input).unwrap().path, "/b");
}

#[test]
fn fuzz_a_request_without_one_certain_body_length_is_refused() {
    let post = |lines: &str| {
        read(format!("POST / HTTP/1.1\r\nHost: x\r\n{lines}\r\n\r\nabcde").as_bytes())
    };
    for lines in [
        "Content-Length: -0",
        "Content-Length: +3",
        "Content-Length: ",
        "Content-Length: 1 1",
        "Content-Length: 99999999999999999999999",
        "Content-Length: 0\r\nContent-Length: 5",
        "Content-Length: 0\r\nTransfer-Encoding: chunked",
        "Transfer-Encoding: chunked\r\nContent-Length: 0",
    ] {
        assert!(matches!(post(lines), Err(ReadError::Bad)), "{lines:?}");
    }
    assert!(post("Content-Length: 5").is_ok());
}
