#![cfg(target_os = "linux")]

use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::Command;

use ryn_core::config::Paths;
use ryn_protocol::wire::{
    Admission, Greeting, Hello, MacStatus, PROTOCOL, read_handshake_frame, write_frame,
};

const REFUSAL: &str = "The server has another version.";

fn refuse(mut stream: UnixStream) -> std::io::Result<()> {
    read_handshake_frame::<Hello>(&mut stream)?;
    // The next write of the client fails, as after the close of the connection.
    stream.shutdown(Shutdown::Read)?;
    let greeting = Greeting {
        protocol: PROTOCOL + 1,
        server_id: "0123456789abcdef".into(),
        server_name: "home-nas".into(),
        status: MacStatus::Paired,
        local: true,
        version: "99.0.0".into(),
        platform: "linux".into(),
        headless: true,
        build: String::new(),
    };
    write_frame(&mut stream, &greeting, &[])?;
    let refused = Admission::Refused {
        status: MacStatus::Paired,
        message: REFUSAL.into(),
    };
    write_frame(&mut stream, &refused, &[])
}

#[test]
fn a_command_that_the_server_refuses_says_why() {
    let home = tempfile::tempdir().unwrap();
    let app_support = Paths::for_home(home.path()).app_support;
    std::fs::create_dir_all(&app_support).unwrap();
    let listener = UnixListener::bind(ryn_server::socket_path(&app_support)).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = refuse(stream);
        }
    });

    for command in ["status", "code", "devices"] {
        let output = Command::new(env!("CARGO_BIN_EXE_ryn-server"))
            .arg(command)
            .env("HOME", home.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_CACHE_HOME")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{command}: {output:?}");
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(message.contains(REFUSAL), "{command}: {message}");
    }
}
