use std::net::TcpListener;

use super::*;

#[cfg(unix)]
fn option(stream: &TcpStream, level: libc::c_int, name: libc::c_int) -> libc::c_int {
    use std::os::fd::AsRawFd;
    let mut value: libc::c_int = 0;
    let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: getsockopt writes at most `len` bytes into the `c_int`.
    let done = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            level,
            name,
            (&mut value as *mut libc::c_int).cast(),
            &mut len,
        )
    };
    assert_eq!(done, 0, "{}", std::io::Error::last_os_error());
    value
}

#[cfg(unix)]
#[test]
fn a_connection_notices_a_silent_drop_of_the_other_side() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    keep_alive(&stream);
    // macOS gives the flag bit, not 1.
    assert_ne!(option(&stream, libc::SOL_SOCKET, libc::SO_KEEPALIVE), 0);
    #[cfg(target_os = "macos")]
    let idle = libc::TCP_KEEPALIVE;
    #[cfg(not(target_os = "macos"))]
    let idle = libc::TCP_KEEPIDLE;
    assert_eq!(
        option(&stream, libc::IPPROTO_TCP, idle),
        KEEPALIVE_IDLE.as_secs() as libc::c_int
    );
    assert_eq!(
        option(&stream, libc::IPPROTO_TCP, libc::TCP_KEEPINTVL),
        KEEPALIVE_INTERVAL.as_secs() as libc::c_int
    );
    assert_eq!(
        option(&stream, libc::IPPROTO_TCP, libc::TCP_KEEPCNT),
        KEEPALIVE_PROBES as libc::c_int
    );
    #[cfg(target_os = "macos")]
    assert_eq!(
        option(&stream, libc::IPPROTO_TCP, 0x80),
        UNACKED_DROP.as_secs() as libc::c_int
    );
    #[cfg(target_os = "linux")]
    assert_eq!(
        option(&stream, libc::IPPROTO_TCP, libc::TCP_USER_TIMEOUT),
        UNACKED_DROP.as_millis() as libc::c_int
    );
}

#[cfg(windows)]
#[test]
fn a_connection_notices_a_silent_drop_of_the_other_side() {
    use std::os::windows::io::AsRawSocket;
    use windows::Win32::Networking::WinSock::{SOCKET, getsockopt};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    keep_alive(&stream);
    // Windows does not read back the time and the interval of keepalive
    // (`SIO_KEEPALIVE_VALS` only sets them).
    assert!(socket2::SockRef::from(&stream).keepalive().unwrap());
    let mut value = [0u8; 4];
    let mut len = 4i32;
    // SAFETY: getsockopt writes at most 4 bytes; TCP_MAXRT (5) of IPPROTO_TCP (6) is a DWORD.
    let done = unsafe {
        getsockopt(
            SOCKET(stream.as_raw_socket() as usize),
            6,
            5,
            windows::core::PSTR(value.as_mut_ptr()),
            &mut len,
        )
    };
    assert_eq!(done, 0);
    assert_eq!(u64::from(u32::from_ne_bytes(value)), UNACKED_DROP.as_secs());
}

#[test]
fn the_peer_of_a_local_socket_of_this_process_is_this_user() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let client = UnixStream::connect(&path).unwrap();
    let (server, _) = listener.accept().unwrap();
    assert!(peer_is_this_user(&server));
    assert!(peer_is_this_user(&client));
    assert!(socket_of_this_user(&path));
    assert!(!socket_of_this_user(&dir.path().join("missing.sock")));
}

#[test]
fn a_peek_tells_an_open_connection_from_a_closed_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let client = UnixStream::connect(&path).unwrap();
    let (server, _) = listener.accept().unwrap();
    let handle = local_handle(client.try_clone().unwrap());
    assert!(!peek_closed(&handle));
    drop(server);
    // The close reaches the other end at once on a local socket; give it a moment.
    let start = std::time::Instant::now();
    while !peek_closed(&handle) {
        assert!(
            start.elapsed() < std::time::Duration::from_secs(5),
            "the close never showed"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[cfg(windows)]
#[test]
fn a_private_folder_has_an_acl_of_its_owner_only() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("private");
    prepare_private_folder(&folder).unwrap();
    assert!(folder.is_dir());
    assert!(win::owned_by_this_user(&folder));
    // Again: a folder that exists stays.
    prepare_private_folder(&folder).unwrap();
}

#[test]
fn a_plain_file_of_this_user_is_not_a_socket() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("server.sock");
    std::fs::write(&file, b"").unwrap();
    assert!(!socket_of_this_user(&file));
    assert!(!socket_of_this_user(dir.path()));
}

#[test]
fn the_timeout_of_a_read_is_would_block_on_unix_and_timed_out_on_windows() {
    use std::io::{Error, ErrorKind};
    assert!(is_read_timeout(&Error::from(ErrorKind::WouldBlock)));
    assert_eq!(
        is_read_timeout(&Error::from(ErrorKind::TimedOut)),
        cfg!(windows)
    );
    assert!(!is_read_timeout(&Error::from(ErrorKind::ConnectionReset)));
}
