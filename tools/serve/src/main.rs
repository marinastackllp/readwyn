//! Serves files over HTTP on 127.0.0.1, without caching.
//!
//! - `ryn-serve DIR PORT [PATH] [--gzip]` serves a folder (`files.rs`): the built website
//!   for `tools/site check` and `tools/site vitals`, and the repository root for the web
//!   prototypes (`prototypes/library-3d/serve`).
//! - `ryn-serve --boards [PORT]` serves the boards of the design system Quire
//!   (`boards.rs`) and opens their canvas in the browser. `tools/view-boards` runs it.
//!
//! Every response has `Cache-Control: no-store`, so each check and each reload gets the
//! current files. Each connection has its own thread, and the listen queue is deep: a page
//! loads about 20 modules at once, and a queue of 5 resets some of them. The server logs
//! nothing and ignores the errors of a client that leaves (a browser drops the images of a
//! page that it leaves).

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

/// The first line and the headers of a request.
pub struct Request {
    pub method: String,
    /// The request target: the path with its query.
    pub target: String,
    /// The value of `Accept-Encoding`, or empty.
    pub accept_encoding: String,
}

/// Reads the request line and the headers of a request on `stream`.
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

/// The head of a response: the status line, the lines of `extra` (each with its `\r\n`),
/// the length, no caching, and no second request on the connection.
pub fn head(status: &str, extra: &str, length: u64) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{extra}Content-Length: {length}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
    )
}

/// Listens on `port` of 127.0.0.1, or ends the program.
pub fn listen(port: u16) -> TcpListener {
    match TcpListener::bind(("127.0.0.1", port)) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("cannot listen on port {port}: {error}");
            std::process::exit(1);
        }
    }
}

/// Answers each connection of `listener` with `answer`, each in its own thread.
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
