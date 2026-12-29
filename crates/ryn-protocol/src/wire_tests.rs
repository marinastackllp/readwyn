use super::*;

#[test]
fn a_frame_carries_a_header_and_a_body() {
    let mut bytes = Vec::new();
    write_frame(
        &mut bytes,
        &Call::PutFile {
            name: "a.epub".into(),
            dir: None,
            modified: None,
            folder: false,
        },
        b"PK\x03\x04",
    )
    .unwrap();
    write_frame(&mut bytes, &Call::Ping, &[]).unwrap();
    let mut reader = &bytes[..];
    let (call, body): (Call, Vec<u8>) = read_frame(&mut reader).unwrap();
    assert_eq!(
        call,
        Call::PutFile {
            name: "a.epub".into(),
            dir: None,
            modified: None,
            folder: false
        }
    );
    assert_eq!(body, b"PK\x03\x04");
    let (call, body): (Call, Vec<u8>) = read_frame(&mut reader).unwrap();
    assert_eq!(call, Call::Ping);
    assert!(body.is_empty());
    assert!(read_frame::<Call>(&mut reader).is_err());
}

fn ping_with_a_huge_body() -> Vec<u8> {
    let header = serde_json::to_vec(&Call::Ping).unwrap();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(header.len() as u32).to_be_bytes());
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(&0xFFFF_FFFFu64.to_be_bytes());
    bytes
}

#[test]
fn a_call_without_a_body_refuses_an_announced_body_before_it_comes() {
    let bytes = ping_with_a_huge_body();
    for level in [Level::Guest, Level::Reading, Level::Admin] {
        let error = read_call_head(&mut &bytes[..], || level).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{level:?}");
    }
}

#[test]
fn a_call_of_a_newer_version_is_unknown_and_leaves_its_body_in_the_stream() {
    for json in [
        &br#"{"call":"fly_to_the_moon"}"#[..],
        br#"{"call":"set_status","library":"l","book":1,"status":"on-the-moon"}"#,
    ] {
        let mut bytes = (json.len() as u32).to_be_bytes().to_vec();
        bytes.extend_from_slice(json);
        bytes.extend_from_slice(&3u64.to_be_bytes());
        bytes.extend_from_slice(b"abc");
        write_frame(&mut bytes, &Call::Ping, b"").unwrap();
        let mut stream = &bytes[..];
        let head = read_call_head(&mut stream, || Level::Guest).unwrap();
        assert_eq!(head, CallHead::Unknown { body: 3 });
        io::copy(&mut (&mut stream).take(3), &mut io::sink()).unwrap();
        let head = read_call_head(&mut stream, || Level::Guest).unwrap();
        assert_eq!(
            head,
            CallHead::Call {
                call: Box::new(Call::Ping),
                body: 0
            }
        );
    }
}

#[test]
fn a_header_that_is_no_json_is_an_error() {
    let json = b"not json";
    let mut bytes = (json.len() as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(json);
    bytes.extend_from_slice(&0u64.to_be_bytes());
    let error = read_call_head(&mut &bytes[..], || Level::Guest).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn a_put_file_leaves_its_body_in_the_stream() {
    let put = Call::PutFile {
        name: "a.epub".into(),
        dir: None,
        modified: None,
        folder: false,
    };
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &put, b"PK").unwrap();
    for level in [Level::Guest, Level::Reading, Level::Admin] {
        let mut stream = &bytes[..];
        let head = read_call_head(&mut stream, || level).unwrap();
        assert_eq!(
            head,
            CallHead::Call {
                call: Box::new(put.clone()),
                body: 2
            }
        );
        assert_eq!(stream, b"PK", "{level:?}");
    }
}

#[test]
fn a_body_over_the_limit_is_refused() {
    let header = serde_json::to_vec(&Call::PutFile {
        name: "a.epub".into(),
        dir: None,
        modified: None,
        folder: false,
    })
    .unwrap();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(header.len() as u32).to_be_bytes());
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(&(MAX_BODY + 1).to_be_bytes());
    let error = read_call_head(&mut &bytes[..], || Level::Admin).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn the_level_is_asked_when_the_call_starts() {
    let mut asked = false;
    let error = read_call_head(&mut &b""[..], || {
        asked = true;
        Level::Guest
    })
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    assert!(!asked);
}

fn long_ping(len: u32) -> impl Read {
    let call = br#"{"call":"ping"}"#;
    let spaces = io::repeat(b' ').take(u64::from(len) - call.len() as u64);
    io::Cursor::new(len.to_be_bytes())
        .chain(&call[..])
        .chain(spaces)
}

#[test]
fn a_call_below_admin_has_a_smaller_header_limit() {
    let len = MAX_CALL_HEADER + 1;
    let too_large = |level| CallHead::TooLarge { level, len };
    let ping = CallHead::Call {
        call: Box::new(Call::Ping),
        body: 0,
    };
    for (len, level, expected) in [
        (len, Level::Guest, too_large(Level::Guest)),
        (len, Level::Reading, too_large(Level::Reading)),
        (len, Level::Admin, ping.clone()),
        (MAX_CALL_HEADER, Level::Guest, ping),
    ] {
        let mut stream = long_ping(len).chain(io::Cursor::new([0; 8]));
        let head = read_call_head(&mut stream, || level).unwrap();
        assert_eq!(head, expected, "{level:?} with {len} bytes");
        if head == too_large(level) {
            skip_call(&mut stream, len).unwrap();
        }
        assert_eq!(stream.read(&mut [0; 1]).unwrap(), 0, "{level:?}");
    }
}

#[test]
fn a_header_over_the_limit_with_a_body_is_refused() {
    let len = MAX_CALL_HEADER + 1;
    let skipped = |rest: &'static [u8]| {
        let mut stream = long_ping(len).chain(rest);
        let head = read_call_head(&mut stream, || Level::Guest).unwrap();
        assert!(matches!(head, CallHead::TooLarge { .. }), "{head:?}");
        skip_call(&mut stream, len).unwrap_err().kind()
    };
    assert_eq!(
        skipped(b"\0\0\0\0\0\0\0\x0512345"),
        io::ErrorKind::InvalidData
    );
    assert_eq!(skipped(b"\0\0"), io::ErrorKind::UnexpectedEof);
    let bytes = (MAX_HEADER + 1).to_be_bytes();
    let error = read_call_head(&mut &bytes[..], || Level::Admin).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn a_body_limit_refuses_a_longer_body_before_it_comes() {
    let bytes = ping_with_a_huge_body();
    let error = read_frame_with_body_limit::<Call>(&mut &bytes[..], 32 << 20).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &Call::Ping, b"12345").unwrap();
    let (call, body) = read_frame_with_body_limit::<Call>(&mut &bytes[..], 5).unwrap();
    assert_eq!((call, body), (Call::Ping, b"12345".to_vec()));
    let error = read_frame_with_body_limit::<Call>(&mut &bytes[..], 4).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    let (call, _) = read_frame_with_body_limit::<Call>(&mut &bytes[..], u64::MAX).unwrap();
    assert_eq!(call, Call::Ping);
}

#[test]
fn a_greeting_with_a_status_of_a_newer_version_reads() {
    let greeting: Greeting = serde_json::from_value(serde_json::json!({
        "protocol": PROTOCOL,
        "server_id": "s",
        "server_name": "Other Mac",
        "status": "on-hold",
        "local": false,
        "version": "9.0.0",
        "platform": "plan9",
        "headless": false,
    }))
    .unwrap();
    assert_eq!(greeting.status, MacStatus::Other);
    for status in [
        MacStatus::Paired,
        MacStatus::Unknown,
        MacStatus::Waiting,
        MacStatus::Denied,
        MacStatus::Removed,
    ] {
        let json = serde_json::to_value(status).unwrap();
        assert_eq!(serde_json::from_value::<MacStatus>(json).unwrap(), status);
    }
}
