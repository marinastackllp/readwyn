//! Forwards TCP from the host side of the tart network to a port of a VM.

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
        && let Err(error) = prepare_capture(dir)
    {
        eprintln!("relay: cannot capture to {}: {error}", dir.display());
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

fn prepare_capture(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    if !tls_check::captured_names(dir)?.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "the folder holds an earlier capture",
        ));
    }
    Ok(())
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

struct Copy {
    file: File,
    path: PathBuf,
}

fn capture_files(capture: Option<(PathBuf, usize)>) -> Result<[Option<Copy>; 2], String> {
    let Some((dir, n)) = capture else {
        return Ok([None, None]);
    };
    let open = |side: &str| {
        let path = dir.join(format!("{n}-{side}.bin"));
        match File::create(&path) {
            Ok(file) => Ok(Some(Copy { file, path })),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    };
    Ok([open("up")?, open("down")?])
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
    let [up, down] = match capture_files(capture) {
        Ok(copies) => copies,
        Err(error) => {
            let _ = client.shutdown(Shutdown::Both);
            let _ = upstream.shutdown(Shutdown::Both);
            println!("relay: capture {error}");
            return;
        }
    };
    std::thread::spawn(move || pipe(client_in, upstream_out, up));
    pipe(upstream, client, down);
}

fn pipe(mut source: TcpStream, mut target: TcpStream, mut copy: Option<Copy>) {
    let mut failed = None;
    let mut buffer = [0u8; 65536];
    loop {
        match source.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if let Some(Copy { file, path }) = &mut copy
                    && let Err(error) = file.write_all(&buffer[..n])
                {
                    let marked = std::fs::rename(&*path, path.with_extension("cut"));
                    failed = Some((path.clone(), error, marked));
                    break;
                }
                if target.write_all(&buffer[..n]).is_err() {
                    break;
                }
            }
        }
    }
    let _ = source.shutdown(Shutdown::Both);
    let _ = target.shutdown(Shutdown::Both);
    if let Some((path, error, marked)) = failed {
        println!("relay: capture {}: {error}", path.display());
        if let Err(error) = marked {
            println!("relay: cannot rename {}: {error}", path.display());
        }
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
