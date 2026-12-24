use super::*;

fn record(kind: u8, fragment: &[u8]) -> Vec<u8> {
    let mut out = vec![kind, 3, 3];
    out.extend((fragment.len() as u16).to_be_bytes());
    out.extend(fragment);
    out
}

fn ext(kind: u16, body: &[u8]) -> Vec<u8> {
    let mut out = kind.to_be_bytes().to_vec();
    out.extend((body.len() as u16).to_be_bytes());
    out.extend(body);
    out
}

fn vec16(body: &[u8]) -> Vec<u8> {
    let mut out = (body.len() as u16).to_be_bytes().to_vec();
    out.extend(body);
    out
}

fn handshake(kind: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![kind];
    out.extend(&(body.len() as u32).to_be_bytes()[1..]);
    out.extend(body);
    out
}

fn client_hello_bytes(groups: &[u16]) -> Vec<u8> {
    let group_bytes: Vec<u8> = groups.iter().flat_map(|g| g.to_be_bytes()).collect();
    let mut shares = Vec::new();
    for g in groups {
        shares.extend(g.to_be_bytes());
        shares.extend(vec16(&[7; 40]));
    }
    let mut exts = ext(0x000a, &vec16(&group_bytes));
    exts.extend(ext(0x0033, &vec16(&shares)));
    exts.extend(ext(0x002b, &[2, 3, 4]));
    let mut body = vec![3, 3];
    body.extend([1; 32]);
    body.push(0);
    body.extend(vec16(&[0x13, 0x01]));
    body.extend([1, 0]);
    body.extend(vec16(&exts));
    record(22, &handshake(1, &body))
}

fn server_hello_bytes(version: u16, group: u16) -> Vec<u8> {
    let mut share = group.to_be_bytes().to_vec();
    share.extend(vec16(&[9; 40]));
    let mut exts = ext(0x002b, &version.to_be_bytes());
    exts.extend(ext(0x0033, &share));
    let mut body = vec![3, 3];
    body.extend([2; 32]);
    body.push(0);
    body.extend([0x13, 0x01, 0]);
    body.extend(vec16(&exts));
    record(22, &handshake(2, &body))
}

#[test]
fn a_tls13_connection_with_the_hybrid_group_passes() {
    let mut up = client_hello_bytes(&[X25519MLKEM768]);
    up.extend(record(20, &[1]));
    up.extend(record(23, &[0xaa; 50]));
    let mut down = server_hello_bytes(TLS13, X25519MLKEM768);
    down.extend(record(20, &[1]));
    down.extend(record(23, &[0xbb; 80]));
    down.extend(record(23, &[0xcc; 20])[..10].to_vec());
    let found = check(&up, &down);
    assert!(found.passes(), "{found}");
    assert_eq!(found.sealed_records, 2);
}

#[test]
fn a_classic_group_or_an_extra_offer_fails() {
    let up = client_hello_bytes(&[0x001d]);
    let mut down = server_hello_bytes(TLS13, 0x001d);
    down.extend(record(23, &[0; 10]));
    let found = check(&up, &down);
    assert_eq!(found.group, Some(0x001d));
    assert!(!found.passes());

    let up = client_hello_bytes(&[X25519MLKEM768, 0x001d]);
    let mut down = server_hello_bytes(TLS13, X25519MLKEM768);
    down.extend(record(23, &[0; 10]));
    assert!(!check(&up, &down).passes());
}

#[test]
fn a_plain_frame_fails() {
    let header = br#"{"Hello":{"mac_id":"X","mac_name":"Mac"}}"#;
    let mut up = (header.len() as u32).to_be_bytes().to_vec();
    up.extend(header);
    up.extend(0u64.to_be_bytes());
    let found = check(&up, &[]);
    assert!(!found.passes());
    assert!(found.readable_frames.contains(&"mac_id".to_owned()));
    assert!(!found.problems.is_empty());
}

#[test]
fn a_clear_record_after_the_server_hello_fails() {
    let up = client_hello_bytes(&[X25519MLKEM768]);
    let mut down = server_hello_bytes(TLS13, X25519MLKEM768);
    down.extend(record(22, &[11, 0, 0, 0]));
    down.extend(record(23, &[0; 10]));
    let found = check(&up, &down);
    assert_eq!(found.clear_records, 1);
    assert!(!found.passes());
}

#[test]
fn tls12_fails() {
    let up = client_hello_bytes(&[X25519MLKEM768]);
    let mut down = server_hello_bytes(0x0303, X25519MLKEM768);
    down.extend(record(23, &[0; 10]));
    assert!(!check(&up, &down).passes());
}

#[test]
fn a_connection_without_the_capture_of_one_side_fails() {
    let mut up = client_hello_bytes(&[X25519MLKEM768]);
    up.extend(record(23, &[0xaa; 50]));
    let down = server_hello_bytes(TLS13, X25519MLKEM768);
    let dir = std::env::temp_dir().join(format!("ryn-relay-one-side-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("0-up.bin"), &up).unwrap();
    std::fs::write(dir.join("0-down.bin"), &down).unwrap();
    std::fs::write(dir.join("1-down.bin"), b"plain text").unwrap();
    std::fs::write(dir.join("2-up.bin"), &up).unwrap();
    let verdicts: Vec<(String, bool)> = check_folder(&dir)
        .unwrap()
        .into_iter()
        .map(|(name, connection)| (name, connection.passes()))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("0".to_owned(), true),
            ("1".to_owned(), false),
            ("2".to_owned(), false)
        ]
    );
}
