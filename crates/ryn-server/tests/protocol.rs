//! The protocol port over real TCP on 127.0.0.1: the limits before the Hello, the
//! devices of a paired Mac, and the reading sessions of several Macs.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    ApiError, BookId, DeviceOptions, ErrorKind, Level, LibraryId, ListenAddress, ReaderBook,
    ReadingPosition, SyncChoices, SyncDirection,
};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Hello, PROTOCOL, Reply, read_frame, write_frame};
use ryn_server::{LibraryLock, Server, ServerConfig, client_side};

type Channel = ryn_protocol::tls::ClientChannel<TcpStream>;
use ryn_store::StepClock;
use serde::de::DeserializeOwned;

struct Env {
    dir: tempfile::TempDir,
    clock: Arc<StepClock>,
    server: Arc<Server>,
    library: LibraryId,
}

impl Env {
    fn address(&self) -> SocketAddr {
        self.server.tcp_address().expect("the server listens")
    }

    fn add(&self, title: &str) -> BookId {
        let path = self
            .dir
            .path()
            .join("incoming")
            .join(format!("{title}.epub"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, books::epub(&BookSpec::new(title, "Susanna Clarke"))).unwrap();
        let report = self
            .server
            .core()
            .add_books(&self.library, &[path])
            .unwrap();
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        report.added[0]
    }

    fn time_read(&self, book: BookId) -> u64 {
        self.server
            .core()
            .book(&self.library, book)
            .unwrap()
            .time_spent_seconds
            .unwrap_or(0)
    }
}

fn env() -> Env {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1);
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core, clock.clone(), lock, "Mac A".into()).unwrap();
    server.restart_tcp();
    let library = server.core().libraries().unwrap()[0].id.clone();
    Env {
        dir,
        clock,
        server,
        library,
    }
}

struct Mac {
    stream: Channel,
    id: String,
    key: HybridKey,
}

impl Mac {
    fn call(&mut self, call: &Call, body: &[u8]) -> (Reply, Vec<u8>) {
        write_frame(&mut self.stream, call, body).unwrap();
        read_frame(&mut self.stream).unwrap()
    }

    fn ok<T: DeserializeOwned>(&mut self, call: Call) -> T {
        match self.call(&call, &[]).0 {
            Reply::Ok(value) => serde_json::from_value(value).unwrap(),
            Reply::Err(error) => panic!("{call:?}: {error:?}"),
        }
    }

    fn err(&mut self, call: Call) -> ApiError {
        match self.call(&call, &[]).0 {
            Reply::Ok(value) => panic!("{call:?} answered {value}"),
            Reply::Err(error) => error,
        }
    }
}

fn pair(env: &Env, mac_id: &str, level: Level) -> Mac {
    let code = env.server.new_pairing_code(level).unwrap().code;
    let key = HybridKey::generate();
    let mut stream = client_side::open(TcpStream::connect(env.address()).unwrap()).unwrap();
    let name = format!("{mac_id} name");
    let (_, admission) =
        client_side::pair_with_code(&mut stream, mac_id, &name, &key, &code).unwrap();
    assert_eq!(admission, Admission::Welcome { level });
    Mac {
        stream,
        id: mac_id.into(),
        key,
    }
}

fn login(address: SocketAddr, mac: &Mac, pause: Duration) -> Result<Mac, String> {
    login_as(address, &mac.id, &mac.key, pause)
}

fn login_as(
    address: SocketAddr,
    id: &str,
    key: &HybridKey,
    pause: Duration,
) -> Result<Mac, String> {
    let stream = TcpStream::connect(address).map_err(|e| e.to_string())?;
    let mut stream = client_side::open(stream).map_err(|e| e.to_string())?;
    client_side::hello(&mut stream, id, &format!("{id} name")).map_err(|e| e.to_string())?;
    std::thread::sleep(pause);
    let opening = client_side::prove(&stream, id, key);
    let admission = client_side::step(&mut stream, &opening).map_err(|e| e.to_string())?;
    if !matches!(admission, Admission::Welcome { .. }) {
        return Err(format!("{admission:?}"));
    }
    Ok(Mac {
        stream,
        id: id.to_owned(),
        key: key.clone(),
    })
}

#[cfg(target_os = "macos")]
fn threads() -> usize {
    // SAFETY: proc_pidinfo writes at most the given size into a zeroed task info.
    unsafe {
        let mut info: libc::proc_taskinfo = std::mem::zeroed();
        let size = std::mem::size_of::<libc::proc_taskinfo>() as libc::c_int;
        let n = libc::proc_pidinfo(
            libc::getpid(),
            libc::PROC_PIDTASKINFO,
            0,
            (&mut info as *mut libc::proc_taskinfo).cast(),
            size,
        );
        assert_eq!(n, size);
        info.pti_threadnum as usize
    }
}

#[cfg(target_os = "linux")]
fn threads() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    status
        .lines()
        .find_map(|l| l.strip_prefix("Threads:"))
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

fn ends_within(stream: &mut TcpStream, limit: Duration) -> bool {
    let started = Instant::now();
    // On macOS, a socket that the peer reset refuses its options (EINVAL).
    if stream.set_read_timeout(Some(limit)).is_err() {
        return true;
    }
    let mut buf = [0u8; 4096];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => return true,
            Ok(_) => {}
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                return false;
            }
            Err(_) => return true,
        }
        if started.elapsed() > limit {
            return false;
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn connections_that_wait_for_the_hello_are_limited() {
    let env = env();
    let mut mac = pair(&env, "mac-b", Level::Reading);
    let before = threads();
    let idle: Vec<TcpStream> = (0..300)
        .map(|_| TcpStream::connect(env.address()).unwrap())
        .collect();
    std::thread::sleep(Duration::from_millis(500));
    let during = threads();
    assert!(
        during <= before + ryn_server::server::MAX_HANDSHAKES + 16,
        "{before} threads before, {during} with 300 idle connections"
    );
    let mut again = pair(&env, "mac-c", Level::Guest);
    let _: () = again.ok(Call::Ping);
    let _: () = mac.ok(Call::Ping);
    drop((idle, again));
    let started = Instant::now();
    while threads() > before + 4 {
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{} threads after the connections closed, {before} before",
            threads()
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn channel_ends_within(channel: &mut Channel, limit: Duration) -> bool {
    let started = Instant::now();
    if channel.stream.sock.set_read_timeout(Some(limit)).is_err() {
        return true;
    }
    let mut buf = [0u8; 4096];
    loop {
        match channel.read(&mut buf) {
            Ok(0) => return true,
            Ok(_) => {}
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                return false;
            }
            Err(_) => return true,
        }
        if started.elapsed() > limit {
            return false;
        }
    }
}

#[test]
fn a_hello_that_announces_a_huge_header_ends_the_connection() {
    let env = env();
    let mut channel = client_side::open(TcpStream::connect(env.address()).unwrap()).unwrap();
    channel.write_all(&(256u32 << 20).to_be_bytes()).unwrap();
    // The bytes may not all go out: the server may close first.
    let _ = channel
        .write_all(&vec![b' '; 1 << 20])
        .and_then(|()| channel.flush());
    assert!(channel_ends_within(&mut channel, Duration::from_secs(3)));
}

#[test]
fn a_connection_without_tls_ends_at_once() {
    let env = env();
    let mut stream = TcpStream::connect(env.address()).unwrap();
    let hello = serde_json::to_vec(&Hello {
        protocol: 2,
        mac_id: "mac-plain".into(),
        mac_name: "Mac".into(),
        ..Default::default()
    })
    .unwrap();
    let mut frame = (hello.len() as u32).to_be_bytes().to_vec();
    frame.extend_from_slice(&hello);
    frame.extend_from_slice(&0u64.to_be_bytes());
    let _ = stream.write_all(&frame);
    assert!(ends_within(&mut stream, Duration::from_secs(3)));
}

#[test]
fn a_slow_tls_hello_ends_at_the_deadline() {
    let env = env();
    // The server starts its deadline after it accepts the connection. The clock of the test
    // starts before the connection, so the setup below (the key share of the hello) does not
    // count against the deadline: it took more than 500 ms on a loaded host.
    let started = Instant::now();
    let mut stream = TcpStream::connect(env.address()).unwrap();
    // The ClientHello of the client, with its key share of X25519MLKEM768: about 1,300
    // bytes.
    let mut conn = rustls::ClientConnection::new(
        ryn_protocol::tls::client_config(),
        rustls::pki_types::ServerName::try_from("readwyn").unwrap(),
    )
    .unwrap();
    let mut hello = Vec::new();
    conn.write_tls(&mut hello).unwrap();
    assert!(hello.len() > 1000, "{} bytes", hello.len());
    let mut writer = stream.try_clone().unwrap();
    let trickle = std::thread::spawn(move || {
        // One byte every 200 ms: minutes for the whole hello.
        for byte in hello {
            if writer.write_all(&[byte]).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    });
    let deadline = ryn_server::server::HANDSHAKE_DEADLINE;
    assert!(ends_within(&mut stream, deadline + Duration::from_secs(3)));
    assert!(started.elapsed() >= deadline - Duration::from_millis(500));
    drop(stream);
    trickle.join().unwrap();
}

#[test]
fn a_slow_hello_after_tls_ends_at_the_deadline() {
    let env = env();
    let started = Instant::now();
    let mut channel = client_side::open(TcpStream::connect(env.address()).unwrap()).unwrap();
    let hello = serde_json::to_vec(&Hello {
        protocol: PROTOCOL,
        mac_id: "mac-slow".into(),
        mac_name: "x".repeat(200),
        ..Default::default()
    })
    .unwrap();
    let mut frame = (hello.len() as u32).to_be_bytes().to_vec();
    frame.extend_from_slice(&hello);
    frame.extend_from_slice(&0u64.to_be_bytes());
    let deadline = ryn_server::server::HANDSHAKE_DEADLINE;
    // About 50 s for the whole frame, one byte every 200 ms. The deadline counts from
    // the connect, with the TLS handshake.
    let mut ended = false;
    for byte in frame {
        if channel
            .write_all(&[byte])
            .and_then(|()| channel.flush())
            .is_err()
        {
            ended = true;
            break;
        }
        assert!(
            started.elapsed() < deadline + Duration::from_secs(3),
            "the slow hello was still read after the deadline"
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(ended || channel_ends_within(&mut channel, Duration::from_secs(3)));
    assert!(started.elapsed() >= deadline - Duration::from_millis(500));
}

#[test]
fn a_paired_mac_sends_large_frames_after_the_hello() {
    let env = env();
    let mut mac = pair(&env, "mac-b", Level::Reading);
    let book = vec![7u8; 40 << 20];
    let (reply, _) = mac.call(
        &Call::PutFile {
            name: "big.epub".into(),
            dir: None,
            modified: None,
            folder: false,
        },
        &book,
    );
    let Reply::Ok(path) = reply else {
        panic!("{reply:?}")
    };
    // The reply names the file by its wire name: the Mac gets it back by that name.
    let path: PathBuf = serde_json::from_value(path).unwrap();
    assert!(path.is_relative(), "{}", path.display());
    let (reply, stored) = mac.call(&Call::GetFile { path }, &[]);
    assert!(matches!(reply, Reply::Ok(_)), "{reply:?}");
    assert_eq!(stored.len(), book.len());
    let terms: Vec<String> = (0..200_000).map(|i| format!("word{i}")).collect();
    let saved: Vec<bool> = mac.ok(Call::WordsSaved { terms });
    assert_eq!(saved.len(), 200_000);
}

fn upload_device(mac: &mut Mac, mount: &Path, dir: &str) -> PathBuf {
    let mut first = None;
    for relative in [".kobo/version", ".kobo/KoboReader.sqlite"] {
        let bytes = std::fs::read(mount.join(relative)).unwrap();
        let (reply, _) = mac.call(
            &Call::PutFile {
                name: relative.into(),
                dir: Some(dir.into()),
                modified: None,
                folder: false,
            },
            &bytes,
        );
        let Reply::Ok(path) = reply else {
            panic!("{reply:?}")
        };
        let path: PathBuf = serde_json::from_value(path).unwrap();
        first.get_or_insert(path);
    }
    let mut folder = first.unwrap();
    while folder.file_name().is_some_and(|n| n != dir) {
        assert!(folder.pop());
    }
    folder
}

#[test]
fn a_paired_mac_uses_only_the_device_copies_that_it_uploaded() {
    let env = env();
    let library = env.library.clone();
    let mount = env.dir.path().join("Volumes").join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&mount, &[]);
    let mut b = pair(&env, "mac-b", Level::Reading);
    let mut c = pair(&env, "mac-c", Level::Reading);
    let refused = |error: ApiError| {
        assert_eq!(error.kind, ErrorKind::Forbidden, "{error:?}");
    };
    refused(b.err(Call::DeviceBooks {
        library: library.clone(),
        device: mount.clone(),
    }));
    refused(b.err(Call::SendToDevice {
        library: library.clone(),
        books: Vec::new(),
        device: mount.clone(),
        options: DeviceOptions::default(),
    }));
    refused(b.err(Call::PreviewDeviceSync {
        library: library.clone(),
        device: mount.clone(),
        direction: SyncDirection::FromDevice,
        options: DeviceOptions::default(),
    }));
    refused(b.err(Call::SyncCounts {
        library: library.clone(),
        device: mount.clone(),
        options: DeviceOptions::default(),
    }));
    refused(b.err(Call::RemoveFromDevice {
        library: library.clone(),
        book: BookId(1),
        device: mount.clone(),
    }));
    refused(b.err(Call::DeviceChanges {
        device: mount.clone(),
    }));
    // A sync that the app of the server's Mac previewed is not for another Mac.
    let local = env
        .server
        .core()
        .preview_sync_with(
            &library,
            &mount,
            SyncDirection::FromDevice,
            &DeviceOptions::default(),
        )
        .unwrap();
    refused(b.err(Call::ApplyDeviceSync {
        library: library.clone(),
        preview: local.id,
        choices: SyncChoices {
            merge: true,
            unchecked: Vec::new(),
        },
    }));

    // The copy that Mac B uploads works for Mac B, and only for Mac B. As the client
    // does, each device call uploads its own copy: a call that only reads removes its
    // copy when it ends.
    let list = upload_device(&mut b, &mount, "kobolist");
    let _: serde_json::Value = b.ok(Call::DeviceBooks {
        library: library.clone(),
        device: list,
    });
    let copy = upload_device(&mut b, &mount, "kobocopy");
    let preview: ryn_api::SyncPreview = b.ok(Call::PreviewDeviceSync {
        library: library.clone(),
        device: copy.clone(),
        direction: SyncDirection::FromDevice,
        options: DeviceOptions::default(),
    });
    // Mac C names its own upload folder by the same wire name: it holds no such copy, so
    // the server finds no e-reader there.
    let error = c.err(Call::DeviceBooks {
        library: library.clone(),
        device: copy.clone(),
    });
    assert_eq!(error.kind, ErrorKind::NotConnected, "{error:?}");
    assert_eq!(
        error.message,
        ryn_api::fault::Fault::DeviceGone.message(),
        "{error:?}"
    );
    refused(c.err(Call::ApplyDeviceSync {
        library: library.clone(),
        preview: preview.id,
        choices: SyncChoices {
            merge: true,
            unchecked: Vec::new(),
        },
    }));
    let mut out = copy.clone();
    out.push("..");
    out.push("..");
    refused(b.err(Call::DeviceBooks {
        library: library.clone(),
        device: out,
    }));
    let _: serde_json::Value = b.ok(Call::ApplyDeviceSync {
        library: library.clone(),
        preview: preview.id,
        choices: SyncChoices {
            merge: true,
            unchecked: Vec::new(),
        },
    });
}

#[test]
fn a_second_mac_that_opens_and_closes_a_book_does_not_end_the_reading_of_the_first() {
    let env = env();
    let library = env.library.clone();
    let book = env.add("Piranesi");
    let before = env.time_read(book);
    let mut a = pair(&env, "mac-a", Level::Reading);
    let mut guest = pair(&env, "mac-guest", Level::Guest);
    let reader: ReaderBook = a.ok(Call::OpenReader {
        library: library.clone(),
        book,
        private: false,
    });
    let at = |offset| ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset,
    };
    env.clock.advance(60);
    let _: () = a.ok(Call::SetReadingPosition {
        library: library.clone(),
        book,
        position: at(5),
    });
    let _: ReaderBook = guest.ok(Call::OpenReader {
        library: library.clone(),
        book,
        private: false,
    });
    let _: () = guest.ok(Call::CloseReader {
        library: library.clone(),
        book,
    });
    env.clock.advance(60);
    let _: () = a.ok(Call::SetReadingPosition {
        library: library.clone(),
        book,
        position: at(10),
    });
    env.clock.advance(30);
    let _: () = a.ok(Call::CloseReader {
        library: library.clone(),
        book,
    });
    assert_eq!(env.time_read(book), before + 150);
}

#[test]
fn the_reading_time_of_a_mac_is_written_when_its_last_connection_ends() {
    let env = env();
    let library = env.library.clone();
    let book = env.add("Piranesi");
    let before = env.time_read(book);
    let mut a = pair(&env, "mac-a", Level::Reading);
    let reader: ReaderBook = a.ok(Call::OpenReader {
        library: library.clone(),
        book,
        private: false,
    });
    env.clock.advance(60);
    let _: () = a.ok(Call::SetReadingPosition {
        library: library.clone(),
        book,
        position: ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset: 5,
        },
    });
    // The Mac goes away without closing the book (it quit, or the network ended).
    drop(a);
    let started = Instant::now();
    while env.time_read(book) != before + 60 {
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "the time read is {} s, {before} s before",
            env.time_read(book)
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_mac_applies_only_its_latest_preview() {
    let env = env();
    let library = env.library.clone();
    let mount = env.dir.path().join("Volumes").join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&mount, &[]);
    let mut b = pair(&env, "mac-b", Level::Reading);
    let copy = upload_device(&mut b, &mount, "kobocopy");
    let preview = |b: &mut Mac| -> ryn_api::SyncPreview {
        b.ok(Call::PreviewDeviceSync {
            library: library.clone(),
            device: copy.clone(),
            direction: SyncDirection::FromDevice,
            options: DeviceOptions::default(),
        })
    };
    let first = preview(&mut b);
    let latest = preview(&mut b);
    let apply = |id| Call::ApplyDeviceSync {
        library: library.clone(),
        preview: id,
        choices: SyncChoices {
            merge: true,
            unchecked: Vec::new(),
        },
    };
    assert_eq!(b.err(apply(first.id)).kind, ErrorKind::Forbidden);
    let _: serde_json::Value = b.ok(apply(latest.id));
}

#[test]
fn a_paired_mac_logs_in_on_many_connections_at_once() {
    let env = env();
    let address = env.address();
    let mac = Arc::new(pair(&env, "mac-b", Level::Reading));
    // More than the client opens at once (8 for the thumbnails, and the other calls and
    // the check of the connection), each with a round trip of 20 ms.
    let logins = 24;
    let start = Arc::new(std::sync::Barrier::new(logins));
    let threads: Vec<_> = (0..logins)
        .map(|_| {
            let (mac, start) = (mac.clone(), start.clone());
            std::thread::spawn(move || {
                start.wait();
                let mut link = login(address, &mac, Duration::from_millis(20))?;
                match link.call(&Call::Ping, &[]).0 {
                    Reply::Ok(_) => Ok(link),
                    Reply::Err(e) => Err(format!("{e:?}")),
                }
            })
        })
        .collect();
    let failed: Vec<String> = threads
        .into_iter()
        .filter_map(|t| t.join().unwrap().err())
        .collect();
    assert!(
        failed.is_empty(),
        "{} of {logins} failed: {failed:?}",
        failed.len()
    );
}

#[test]
fn a_mac_that_comes_back_keeps_counting_the_time_of_its_open_book() {
    let env = env();
    let library = env.library.clone();
    let book = env.add("Piranesi");
    let before = env.time_read(book);
    let mut a = pair(&env, "mac-a", Level::Reading);
    let reader: ReaderBook = a.ok(Call::OpenReader {
        library: library.clone(),
        book,
        private: false,
    });
    let at = |offset| ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset,
    };
    env.clock.advance(60);
    let _: () = a.ok(Call::SetReadingPosition {
        library: library.clone(),
        book,
        position: at(5),
    });
    // The network goes away for a moment: the server writes the time so far.
    let (id, key) = (a.id.clone(), a.key.clone());
    a.stream
        .stream
        .sock
        .shutdown(std::net::Shutdown::Both)
        .unwrap();
    drop(a);
    let started = Instant::now();
    while env.time_read(book) != before + 60 {
        assert!(started.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(50));
    }
    // The Mac connects again. Its reader is still open, and turns pages.
    let mut a = login_as(env.address(), &id, &key, Duration::ZERO).unwrap();
    env.clock.advance(30);
    let _: () = a.ok(Call::SetReadingPosition {
        library: library.clone(),
        book,
        position: at(10),
    });
    env.clock.advance(20);
    let _: () = a.ok(Call::CloseReader {
        library: library.clone(),
        book,
    });
    assert_eq!(env.time_read(book), before + 110);
}
