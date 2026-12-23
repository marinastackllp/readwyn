//! A proxy in front of the catalogue must read the same request, host, and user, so
//! [`read_request`] refuses each request that can be read in two ways.

use std::cell::Cell;
use std::fs::File;
use std::io::{self, BufRead, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use ryn_parse::percent;

/// The longest request line and header block.
const MAX_HEAD: usize = 16 * 1024;
/// The catalogue takes no body: a request with a larger one gets HTTP 400.
pub const MAX_BODY: u64 = 1024;

/// With a read timeout alone, a client that sends one byte at a time holds the connection.
pub struct Deadline {
    stream: TcpStream,
    at: Cell<Instant>,
}

impl Deadline {
    pub fn new(stream: TcpStream) -> Deadline {
        Deadline {
            stream,
            at: Cell::new(Instant::now()),
        }
    }

    pub fn set(&self, at: Instant) {
        self.at.set(at);
    }
}

impl Read for Deadline {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.at.get().saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                // Not UI text: an error of the connection, for developers.
                "the deadline passed",
            ));
        }
        self.stream
            .set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
        self.stream.read(buf)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub segments: Vec<String>,
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    pub close: bool,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn param(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn basic_auth(&self) -> Option<(String, String)> {
        use base64::Engine;
        // Not UI text: the name of a header of HTTP.
        let value = self.header("Authorization")?.trim();
        let (scheme, token) = value.split_once(' ')?;
        if !scheme.eq_ignore_ascii_case("basic") {
            return None;
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(token.trim())
            .ok()?;
        let text = String::from_utf8(bytes).ok()?;
        let (user, password) = text.split_once(':')?;
        Some((user.to_owned(), password.to_owned()))
    }
}

#[derive(Debug)]
pub enum ReadError {
    Closed,
    Bad,
    Io(io::Error),
}

/// A client can send a line break after a body (RFC 9112, 2.2), but a stream of them must not hold
/// the connection outside [`MAX_HEAD`].
pub const MAX_BLANK_LINES: usize = 8;

// Not UI text: the names of headers of HTTP.
const SINGLE_FIELDS: [&str; 2] = ["Host", "Authorization"];

fn is_token(name: &[u8]) -> bool {
    !name.is_empty()
        && name
            .iter()
            // Not UI text: the characters of a token of HTTP.
            .all(|&b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

pub fn read_request(read: &mut impl BufRead) -> Result<Request, ReadError> {
    let mut head = Vec::new();
    let mut blank_lines = 0;
    loop {
        let before = head.len();
        let n = read
            .take((MAX_HEAD - head.len()) as u64 + 1)
            .read_until(b'\n', &mut head)
            .map_err(|e| match e.kind() {
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut if before == 0 => {
                    ReadError::Closed
                }
                _ => ReadError::Io(e),
            })?;
        if n == 0 {
            return Err(if before == 0 {
                ReadError::Closed
            } else {
                ReadError::Bad
            });
        }
        if head.len() > MAX_HEAD {
            return Err(ReadError::Bad);
        }
        if head == b"\r\n" || head == b"\n" {
            blank_lines += 1;
            if blank_lines > MAX_BLANK_LINES {
                return Err(ReadError::Bad);
            }
            head.clear();
            continue;
        }
        if head.ends_with(b"\n\r\n") || head.ends_with(b"\n\n") {
            break;
        }
    }
    let mut lines = head
        .split(|&b| b == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line));
    let first = lines.next().ok_or(ReadError::Bad)?;
    let first = std::str::from_utf8(first).map_err(|_| ReadError::Bad)?;
    let mut parts = first.split(' ');
    let (Some(method), Some(target), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(ReadError::Bad);
    };
    if !version.starts_with("HTTP/1.") || !is_token(method.as_bytes()) {
        return Err(ReadError::Bad);
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        let mut halves = line.splitn(2, |&b| b == b':');
        let (Some(name), Some(value)) = (halves.next(), halves.next()) else {
            return Err(ReadError::Bad);
        };
        if !is_token(name) {
            return Err(ReadError::Bad);
        }
        let name = String::from_utf8_lossy(name).into_owned();
        let value = String::from_utf8_lossy(value).trim().to_owned();
        headers.push((name, value));
    }
    for single in SINGLE_FIELDS {
        let count = headers
            .iter()
            .filter(|(name, _)| name.eq_ignore_ascii_case(single))
            .count();
        if count > 1 {
            return Err(ReadError::Bad);
        }
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let segments = path
        .split('/')
        .filter(|p| !p.is_empty())
        .map(percent::decode_strict)
        .collect::<Option<Vec<_>>>()
        .ok_or(ReadError::Bad)?;
    let path = percent::decode_strict(path).ok_or(ReadError::Bad)?;
    let query = query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            Some((
                percent::decode_strict(&name.replace('+', " "))?,
                percent::decode_strict(&value.replace('+', " "))?,
            ))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(ReadError::Bad)?;
    let mut request = Request {
        method: method.to_owned(),
        path,
        segments,
        query,
        headers,
        close: false,
    };
    let connection = request
        // Not UI text: the name of a header of HTTP.
        .header("Connection")
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    request.close = if version == "HTTP/1.0" {
        !connection.contains("keep-alive")
    } else {
        connection.contains("close")
    };
    if request.header("Transfer-Encoding").is_some() {
        return Err(ReadError::Bad);
    }
    if let Some(length) = content_length(&request.headers)? {
        if length > MAX_BODY {
            return Err(ReadError::Bad);
        }
        let dropped = io::copy(&mut read.take(length), &mut io::sink()).map_err(ReadError::Io)?;
        if dropped != length {
            return Err(ReadError::Bad);
        }
    }
    // Not UI text: the name of a header of HTTP.
    if version != "HTTP/1.0" && request.header("Host").is_none() {
        return Err(ReadError::Bad);
    }
    Ok(request)
}

fn content_length(headers: &[(String, String)]) -> Result<Option<u64>, ReadError> {
    let mut length = None;
    for (_, value) in headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("Content-Length"))
    {
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ReadError::Bad);
        }
        let value: u64 = value.parse().map_err(|_| ReadError::Bad)?;
        if length.is_some_and(|known| known != value) {
            return Err(ReadError::Bad);
        }
        length = Some(value);
    }
    Ok(length)
}

pub enum Body {
    Bytes(Vec<u8>),
    File(File, u64),
}

pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Body,
}

impl Response {
    pub fn new(status: u16, content_type: &str, body: Vec<u8>) -> Response {
        Response {
            status,
            headers: vec![("Content-Type".into(), content_type.into())],
            body: Body::Bytes(body),
        }
    }

    pub fn text(status: u16, text: &str) -> Response {
        Response::new(
            status,
            "text/plain; charset=utf-8",
            text.as_bytes().to_vec(),
        )
    }

    pub fn header(mut self, name: &str, value: &str) -> Response {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    fn reason(&self) -> &'static str {
        // Not UI text: the reason phrases of the status codes of HTTP.
        match self.status {
            200 => "OK",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            421 => "Misdirected Request",
            500 => "Internal Server Error",
            503 => "Service Unavailable",
            _ => "",
        }
    }

    pub fn write(self, write: &mut impl Write, head_only: bool, close: bool) -> io::Result<()> {
        let length = match &self.body {
            Body::Bytes(bytes) => bytes.len() as u64,
            Body::File(_, length) => *length,
        };
        let mut head = format!("HTTP/1.1 {} {}\r\n", self.status, self.reason());
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        // Not UI text: a header of HTTP.
        head.push_str(&format!("Content-Length: {length}\r\n"));
        // Not UI text: a header of HTTP.
        head.push_str("Cache-Control: no-cache\r\n");
        if close {
            // Not UI text: a header of HTTP.
            head.push_str("Connection: close\r\n");
        }
        head.push_str("\r\n");
        write.write_all(head.as_bytes())?;
        if !head_only {
            match self.body {
                Body::Bytes(bytes) => write.write_all(&bytes)?,
                Body::File(file, length) => {
                    io::copy(&mut file.take(length), write)?;
                }
            }
        }
        write.flush()
    }
}

#[cfg(test)]
#[path = "http_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "http_hostile_requests_tests.rs"]
mod hostile_requests_tests;
