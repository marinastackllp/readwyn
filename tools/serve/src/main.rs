//! Serves files over HTTP on 127.0.0.1, without caching.

mod boards;
mod files;

use std::io::{BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--boards") {
        boards::main(&args[1..]);
    } else {
        files::main(args);
    }
}

pub struct Request {
    pub method: String,
    pub target: String,
    pub accept_encoding: String,
}

pub fn read_request(stream: &TcpStream) -> std::io::Result<Request> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let mut accept_encoding = String::new();
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("accept-encoding")
        {
            accept_encoding = value.trim().to_owned();
        }
        line.clear();
    }
    let mut parts = request.split_whitespace();
    Ok(Request {
        method: parts.next().unwrap_or("").to_owned(),
        target: parts.next().unwrap_or("/").to_owned(),
        accept_encoding,
    })
}

pub fn head(status: &str, extra: &str, length: u64) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{extra}Content-Length: {length}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
    )
}

pub fn listen(port: u16) -> TcpListener {
    match TcpListener::bind(("127.0.0.1", port)) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("cannot listen on port {port}: {error}");
            std::process::exit(1);
        }
    }
}

pub fn serve<S: Send + Sync + 'static>(
    listener: TcpListener,
    site: S,
    answer: fn(&S, TcpStream) -> std::io::Result<()>,
) {
    let site = Arc::new(site);
    for stream in listener.incoming().flatten() {
        let site = site.clone();
        std::thread::spawn(move || {
            let _ = answer(&site, stream);
        });
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
