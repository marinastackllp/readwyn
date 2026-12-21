//! The HTTP/1.1 of the catalogue: GET and HEAD requests, persistent connections, and
//! answers with a body in memory or a file. It is just what the catalogue needs; it is
//! not a general HTTP server.
//!
//! A proxy in front of the catalogue and the catalogue must read the same request, the
//! same host, and the same user. So [`read_request`] refuses with HTTP 400:
//!
//! - a request with `Transfer-Encoding`, a `Content-Length` that is not a run of digits,
//!   or `Content-Length` fields with different values;
//! - a method or a header name that is not a token (RFC 9110, 5.6.2), so a space before
//!   the colon, a folded line, or a byte order mark before the method;
//! - two `Host` or two `Authorization` fields, and a request of HTTP/1.1 without `Host`
//!   (RFC 9112, 3.2);
//! - more than [`MAX_BLANK_LINES`] blank lines before the request line;
//! - a body that ends before its `Content-Length`;
//! - a `%` escape that is not `%` and exactly two hexadecimal digits
//!   (`percent::decode_strict`).
//!
//! A header value that is not UTF-8 is read with U+FFFD for each bad byte.

use std::cell::Cell;
use std::fs::File;
use std::io::{self, BufRead, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use ryn_parse::percent;

/// The longest request line and header block that the server reads.
const MAX_HEAD: usize = 16 * 1024;
/// The largest request body that the server reads and drops. The catalogue takes no
/// body: a request with a larger one gets HTTP 400, before the authentication.
pub const MAX_BODY: u64 = 1024;

/// A TCP stream whose reads end at a deadline: each read waits only for the time that
/// is left. A client that sends one byte at a time cannot hold the connection past it.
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
    /// The path, percent-decoded, without the query.
    pub path: String,
    /// The parts of the path between its slashes, each percent-decoded: a `%2F` in a
    /// name stays in its part.
    pub segments: Vec<String>,
    /// The decoded query parameters.
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    /// HTTP/1.0 without keep-alive, or `Connection: close`: the connection ends after the
    /// answer.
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
    /// The other end closed the connection before a request started, or it timed out.
    Closed,
    /// The request is not HTTP that the server reads: it answers 400.
    Bad,
    Io(io::Error),
}

/// The blank lines that the server skips before a request line, at most. RFC 9112 (2.2)
/// asks a server to skip at least one: a client can send a line break after the body of
/// the request before. More are a bad request, so a stream of line breaks does not hold
/// the connection outside [`MAX_HEAD`].
pub const MAX_BLANK_LINES: usize = 8;

/// The fields that a request has at most once (RFC 9110, 5.3: their value is no list). A
/// request with two of one is a bad request: a proxy in front of the catalogue, or a log,
/// that reads the other field would see another host or another user.
// Not UI text: the names of headers of HTTP.
const SINGLE_FIELDS: [&str; 2] = ["Host", "Authorization"];

/// True if `name` is a token of RFC 9110 (5.6.2): the name of a method or of a field.
fn is_token(name: &[u8]) -> bool {
    !name.is_empty()
        && name
            .iter()
            // Not UI text: the characters of a token of HTTP.
            .all(|&b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

/// Reads one request head. The catalogue takes no request body: a body of at most
/// [`MAX_BODY`] bytes that a client sends anyway is read and dropped; a larger one is an
/// error.
///
/// The request line is UTF-8, and its method is a token. Each header line is a name that
/// is a token, a colon, and a value; a value that is not UTF-8 (`obs-text` of RFC 9110,
/// 5.5) is read with U+FFFD for each bad byte. A request of HTTP/1.1 without `Host`
/// (RFC 9112, 3.2), with two `Host` or `Authorization` fields, after more than
/// [`MAX_BLANK_LINES`] blank lines, or whose body ends before its `Content-Length` is a
/// bad request.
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
        // Blank lines before the request line are allowed (RFC 9112, 2.2).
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
    // The lines of the head, each without its line break: a line feed, or a carriage
    // return and a line feed.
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
        // No white space before the colon (RFC 9112, 5.1), and no folded line.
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
    // A body that a client sends anyway is read, so the next request starts in the right
    // place. The server reads no chunked body, so a request with Transfer-Encoding is
    // refused, also with a Content-Length (RFC 9112, 6.1 and 6.3).
    if request.header("Transfer-Encoding").is_some() {
        return Err(ReadError::Bad);
    }
    if let Some(length) = content_length(&request.headers)? {
        if length > MAX_BODY {
            return Err(ReadError::Bad);
        }
        let dropped = io::copy(&mut read.take(length), &mut io::sink()).map_err(ReadError::Io)?;
        // A body that ends before its length is a cut request: it gets no answer of the
        // catalogue.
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

/// The length of the body that the `Content-Length` fields give, `None` without one. A
/// value is one or more digits (RFC 9110, 8.6). Fields with different values make the
/// framing invalid (RFC 9112, 6.3): the request is refused, so that no part of its body
/// is read as the next request.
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

    /// Writes the answer. A HEAD request gets the head only.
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
