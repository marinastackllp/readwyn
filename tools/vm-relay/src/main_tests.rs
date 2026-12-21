use super::*;

fn echo_through_relay(capture: Option<(PathBuf, usize)>) -> Vec<u8> {
    let service = TcpListener::bind("127.0.0.1:0").unwrap();
    let service_port = service.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut conn, _) = service.accept().unwrap();
        let mut buffer = [0u8; 5];
        conn.read_exact(&mut buffer).unwrap();
        conn.write_all(b"world").unwrap();
    });
    let front = TcpListener::bind("127.0.0.1:0").unwrap();
    let front_addr = front.local_addr().unwrap();
    let relay_thread = std::thread::spawn(move || {
        let (client, _) = front.accept().unwrap();
        relay(client, &("127.0.0.1".to_owned(), service_port), capture);
    });
    let mut client = TcpStream::connect(front_addr).unwrap();
    client.write_all(b"hello").unwrap();
    let mut answer = Vec::new();
    client.read_to_end(&mut answer).unwrap();
    relay_thread.join().unwrap();
    answer
}

#[test]
fn the_relay_copies_both_ways_and_ends_with_the_target() {
    assert_eq!(echo_through_relay(None), b"world");
}

#[test]
fn a_capture_holds_the_bytes_of_each_direction() {
    let dir = std::env::temp_dir().join(format!("ryn-relay-capture-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(echo_through_relay(Some((dir.clone(), 7))), b"world");
    // The up direction ends when its thread sees the shutdown; give it a moment.
    for _ in 0..50 {
        if std::fs::read(dir.join("7-up.bin")).unwrap_or_default() == b"hello" {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(std::fs::read(dir.join("7-up.bin")).unwrap(), b"hello");
    assert_eq!(std::fs::read(dir.join("7-down.bin")).unwrap(), b"world");
    // Plain bytes are no TLS: the check fails them.
    let found = tls_check::check_folder(&dir).unwrap();
    assert_eq!(found.len(), 1);
    assert!(!found[0].1.passes());
}
