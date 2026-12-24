use super::*;

fn echo_through_relay(capture: Option<(PathBuf, usize)>) -> Vec<u8> {
    let service = TcpListener::bind("127.0.0.1:0").unwrap();
    let service_port = service.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut conn, _) = service.accept().unwrap();
        let mut buffer = [0u8; 5];
        if conn.read_exact(&mut buffer).is_ok() {
            conn.write_all(b"world").unwrap();
        }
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
    if let Err(error) = client.read_to_end(&mut answer) {
        assert!(
            matches!(
                error.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
            ),
            "{error}"
        );
    }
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
    for _ in 0..50 {
        if std::fs::read(dir.join("7-up.bin")).unwrap_or_default() == b"hello" {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(std::fs::read(dir.join("7-up.bin")).unwrap(), b"hello");
    assert_eq!(std::fs::read(dir.join("7-down.bin")).unwrap(), b"world");
    let found = tls_check::check_folder(&dir).unwrap();
    assert_eq!(found.len(), 1);
    assert!(!found[0].1.passes());
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-relay-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(target_os = "linux")]
#[test]
fn a_connection_ends_at_a_failed_write_of_its_capture_and_does_not_pass() {
    let dir = temp_dir("full");
    std::os::unix::fs::symlink("/dev/full", dir.join("7-up.bin")).unwrap();
    assert_eq!(echo_through_relay(Some((dir.clone(), 7))), b"");
    let found = tls_check::check_folder(&dir).unwrap();
    assert_eq!(found.len(), 1);
    assert!(!found[0].1.passes());
    assert_eq!(check_tls(&dir), 1);
}

#[test]
fn the_relay_forwards_nothing_of_a_connection_that_it_cannot_capture() {
    let dir = temp_dir("missing").join("removed");
    assert_eq!(echo_through_relay(Some((dir, 7))), b"");
}

#[test]
fn the_relay_refuses_a_folder_that_holds_an_earlier_capture() {
    let dir = temp_dir("earlier");
    std::fs::write(dir.join("notes.txt"), "").unwrap();
    prepare_capture(&dir).unwrap();
    prepare_capture(&dir.join("new")).unwrap();
    for earlier in ["0-up.bin", "3-down.bin", "4-up.cut"] {
        let file = dir.join(earlier);
        std::fs::write(&file, "earlier").unwrap();
        assert!(prepare_capture(&dir).is_err(), "{earlier}");
        assert_eq!(std::fs::read(&file).unwrap(), b"earlier");
        std::fs::remove_file(&file).unwrap();
    }
}
