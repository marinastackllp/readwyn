//! Forwards TCP from the host side of the tart network to a port of a VM.
//!
//! `ryn-vm-relay LISTEN_HOST LISTEN_PORT TARGET_HOST TARGET_PORT`
//!
//! The shared (NAT) network of tart isolates the VMs from each other: Mac B cannot open a
//! connection to Mac A. The relay listens on the host address of that network (for
//! example 192.168.64.1, which the home network cannot reach) and forwards each
//! connection to the VM. `tools/readwyn-vm relay PORT` starts it for the VM of
//! `READWYN_VM`.
//!
//! Each connection opens its own connection to the target (5 s to connect) and copies
//! the bytes both ways. When one side ends, the relay shuts down both connections. A
//! target that does not answer closes the client and prints the error.
//!
//! With `RYN_RELAY_CAPTURE=DIR`, the relay also writes the bytes of each connection to
//! `DIR/<n>-up.bin` (client to target) and `DIR/<n>-down.bin` (target to client): a
//! capture of the relay port without the root rights of a packet capture.
//! `ryn-vm-relay check-tls DIR` reads such a capture and prints, for each connection,
//! the TLS version, the key exchange group, and any readable frame of the protocol
//! (`tls_check`). It exits with status 1 if a connection fails the check.

mod tls_check;

use std::fs::File;
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [command, dir] = args.as_slice()
        && command == "check-tls"
    {
        std::process::exit(check_tls(Path::new(dir)));
    }
    let [listen_host, listen_port, target_host, target_port] = args.as_slice() else {
        eprintln!("usage: ryn-vm-relay LISTEN_HOST LISTEN_PORT TARGET_HOST TARGET_PORT");
        eprintln!("       ryn-vm-relay check-tls CAPTURE_DIR");
        std::process::exit(2);
    };
    let port = |text: &str| -> u16 {
        text.parse().unwrap_or_else(|_| {
            eprintln!("not a port: {text}");
            std::process::exit(2)
        })
    };
    let listener = match TcpListener::bind((listen_host.as_str(), port(listen_port))) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("relay: cannot listen on {listen_host}:{listen_port}: {error}");
            std::process::exit(1);
        }
    };
    let capture = std::env::var_os("RYN_RELAY_CAPTURE").map(PathBuf::from);
    if let Some(dir) = &capture
        && let Err(error) = std::fs::create_dir_all(dir)
    {
        eprintln!("relay: cannot make {}: {error}", dir.display());
        std::process::exit(1);
    }
    let target = (target_host.clone(), port(target_port));
    println!("relay {listen_host}:{listen_port} -> {target_host}:{target_port}");
    for (n, client) in listener.incoming().flatten().enumerate() {
        let target = target.clone();
        let capture = capture.clone().map(|dir| (dir, n));
        std::thread::spawn(move || relay(client, &target, capture));
    }
}

fn check_tls(dir: &Path) -> i32 {
    let connections = match tls_check::check_folder(dir) {
        Ok(connections) => connections,
        Err(error) => {
            eprintln!("check-tls: {}: {error}", dir.display());
            return 2;
        }
    };
    if connections.is_empty() {
        eprintln!("check-tls: no connection in {}", dir.display());
        return 1;
    }
    let mut status = 0;
    for (name, connection) in &connections {
        let verdict = if connection.passes() { "PASS" } else { "FAIL" };
        println!("{name}: {verdict} {connection}");
        if !connection.passes() {
            status = 1;
        }
    }
    status
}

fn capture_files(capture: Option<(PathBuf, usize)>) -> (Option<File>, Option<File>) {
    let Some((dir, n)) = capture else {
        return (None, None);
    };
    let open = |side: &str| File::create(dir.join(format!("{n}-{side}.bin"))).ok();
    (open("up"), open("down"))
}

fn relay(client: TcpStream, (host, port): &(String, u16), capture: Option<(PathBuf, usize)>) {
    let upstream = (host.as_str(), *port)
        .to_socket_addrs()
        .and_then(|mut addrs| {
            addrs
                .next()
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no address"))
        })
        .and_then(|addr: SocketAddr| TcpStream::connect_timeout(&addr, Duration::from_secs(5)));
    let upstream = match upstream {
        Ok(upstream) => upstream,
        Err(error) => {
            println!("relay: {host}:{port}: {error}");
            let _ = client.shutdown(Shutdown::Both);
            return;
        }
    };
    let (Ok(client_in), Ok(upstream_out)) = (client.try_clone(), upstream.try_clone()) else {
        return;
    };
    let (up, down) = capture_files(capture);
    std::thread::spawn(move || pipe(client_in, upstream_out, up));
    pipe(upstream, client, down);
}

/// Copies `source` to `target` until `source` ends, then shuts down both. Writes each
/// copied byte to `copy` too, if given.
fn pipe(mut source: TcpStream, mut target: TcpStream, mut copy: Option<File>) {
    let mut buffer = [0u8; 65536];
    loop {
        match source.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if let Some(file) = &mut copy
                    && file.write_all(&buffer[..n]).is_err()
                {
                    copy = None;
                }
                if target.write_all(&buffer[..n]).is_err() {
                    break;
                }
            }
        }
    }
    let _ = source.shutdown(Shutdown::Both);
    let _ = target.shutdown(Shutdown::Both);
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
