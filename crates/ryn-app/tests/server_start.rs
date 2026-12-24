#![cfg(target_os = "linux")]

use std::ffi::OsStr;
use std::io::{Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use ryn_core::config::Paths;
use ryn_test_rules::dbus::Bus;

fn readwyn(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_readwyn"));
    command
        .env("HOME", home)
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_CACHE_HOME")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("READWYN_LIBRARY")
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/nonexistent/readwyn-test-bus",
        )
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn end_of(command: &mut Command) -> Output {
    let mut child = command.spawn().unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("{command:?} did not end");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    child.wait_with_output().unwrap()
}

#[test]
fn a_background_server_that_cannot_start_ends_with_status_0_and_logs_why() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(ryn_server::lock_path(&paths.app_support)).unwrap();
    let status = end_of(readwyn(home.path()).arg("--server")).status;
    assert_eq!(status.code(), Some(0), "{status:?}");
    let log = std::fs::read_to_string(paths.app_support.join("server.log")).unwrap();
    assert!(log.contains("readwyn --server: start at"), "{log}");
    assert!(log.contains("Readwyn server could not start"), "{log}");
}

fn the_start_fails_with_its_alert(home: &Path, display: &[(&str, &Path)], books: &[&OsStr]) {
    let mut command = readwyn(home);
    command
        .args(books)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DISPLAY")
        .env_remove("ZED_HEADLESS")
        .env("XDG_RUNTIME_DIR", home)
        .env("LANGUAGE", "en")
        .env("LC_ALL", "C.UTF-8")
        .envs(display.iter().copied())
        .stderr(Stdio::piped());
    let end = end_of(&mut command);
    let said = String::from_utf8_lossy(&end.stderr);
    assert_eq!(end.status.code(), Some(1), "{said}");
    assert!(said.contains("Readwyn could not start"), "{said}");
    let reports = Paths::for_home(home).crash_reports_folder();
    let reports = std::fs::read_dir(reports).map_or(0, |files| files.count());
    assert_eq!(reports, 0, "{said}");
}

fn empty_wayland_compositor(socket: &Path) {
    let listener = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        let (mut client, _) = listener.accept().unwrap();
        let mut header = [0u8; 8];
        while client.read_exact(&mut header).is_ok() {
            let word = |at: usize| u32::from_ne_bytes(header[at..at + 4].try_into().unwrap());
            let (object, size, opcode) = (word(0), word(4) >> 16, word(4) & 0xffff);
            let mut body = vec![0u8; size as usize - header.len()];
            client.read_exact(&mut body).unwrap();
            if (object, opcode) == (1, 0) {
                let mut done = body;
                done.extend((12u32 << 16).to_ne_bytes());
                done.extend(0u32.to_ne_bytes());
                client.write_all(&done).unwrap();
            }
        }
    });
}

#[test]
fn without_a_graphics_driver_the_start_gives_its_alert_and_no_crash_report() {
    let home = tempfile::tempdir().unwrap();
    let socket = home.path().join("wayland");
    empty_wayland_compositor(&socket);
    let no_driver = Path::new("/nonexistent/driver.json");
    the_start_fails_with_its_alert(
        home.path(),
        &[
            ("WAYLAND_DISPLAY", &socket),
            ("VK_DRIVER_FILES", no_driver),
            ("VK_ICD_FILENAMES", no_driver),
        ],
        &[],
    );
}

#[test]
fn a_display_that_does_not_answer_gives_the_alert_and_no_crash_report() {
    let home = tempfile::tempdir().unwrap();
    let nothing = home.path().join("nothing");
    for display in [
        ("WAYLAND_DISPLAY", nothing.as_path()),
        ("DISPLAY", Path::new(":59999")),
    ] {
        the_start_fails_with_its_alert(home.path(), &[display], &[]);
    }
}

#[test]
fn a_book_whose_file_name_is_not_unicode_goes_through_the_start_of_the_app() {
    let home = tempfile::tempdir().unwrap();
    let nothing = home.path().join("nothing");
    the_start_fails_with_its_alert(
        home.path(),
        &[("WAYLAND_DISPLAY", &nothing)],
        &[OsStr::from_bytes(b"caf\xe9.epub")],
    );
}

const NOTIFICATIONS: &str = "org.freedesktop.Notifications";

#[test]
fn the_alert_of_a_failed_start_stays_until_the_user_closes_it() {
    use futures_lite::StreamExt;

    const ID: u32 = 7;
    let home = tempfile::tempdir().unwrap();
    let Some(bus) = Bus::start(home.path()) else {
        ryn_test_rules::skip("dbus-daemon is missing: the test does not run");
        return;
    };
    let app_support = Paths::for_home(home.path()).app_support;
    zbus::block_on(async {
        let desktop = zbus::connection::Builder::address(bus.address.as_str())
            .unwrap()
            .build()
            .await
            .unwrap();
        let mut calls = zbus::MessageStream::from(&desktop);
        desktop.request_name(NOTIFICATIONS).await.unwrap();
        let mut app = readwyn(home.path())
            .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
            .env_remove("WAYLAND_SOCKET")
            .env_remove("ZED_HEADLESS")
            .env("WAYLAND_DISPLAY", home.path().join("nothing"))
            .env("XDG_RUNTIME_DIR", home.path())
            .spawn()
            .unwrap();
        let notify = loop {
            let call = calls.next().await.unwrap().unwrap();
            let header = call.header();
            if header.member().is_some_and(|member| member == "Notify") {
                break call;
            }
        };
        let sender = notify.header().sender().unwrap().to_owned();
        desktop.reply(&notify.header(), &ID).await.unwrap();

        std::thread::sleep(Duration::from_secs(1));
        let names = zbus::fdo::DBusProxy::new(&desktop).await.unwrap();
        let connected = names.name_has_owner(sender.into()).await.unwrap();
        assert!(connected, "GNOME removes the alert of an app that left");
        let lock = ryn_server::LibraryLock::try_take(&app_support).unwrap();
        assert!(lock.is_some(), "the alert holds the libraries");
        let socket = ryn_server::socket_path(&app_support);
        assert!(
            socket.exists(),
            "the start failed before it took the libraries"
        );
        assert!(
            UnixStream::connect(&socket).is_err(),
            "the alert holds the socket"
        );

        let closed = Instant::now();
        let status = loop {
            if let Some(status) = app.try_wait().unwrap() {
                break status;
            }
            if closed.elapsed() > Duration::from_secs(60) {
                let _ = app.kill();
                panic!("the app runs after the user closed its alert");
            }
            desktop
                .emit_signal(
                    None::<&str>,
                    "/org/freedesktop/Notifications",
                    NOTIFICATIONS,
                    "NotificationClosed",
                    &(ID, 2u32),
                )
                .await
                .unwrap();
            std::thread::sleep(Duration::from_millis(100));
        };
        assert_eq!(status.code(), Some(1), "{status:?}");
    });
}
