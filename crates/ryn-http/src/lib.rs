//! A small HTTP interface. Metadata sources and sync services send requests through
//! [`HttpClient`]. A large file, for example a dictionary, comes through
//! [`HttpClient::download`] as a stream. Tests use [`FakeHttp`], so no test makes a live
//! network call.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::io::{self, Cursor, Read};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use parking_lot::Mutex;
use ryn_parse::percent;
use ureq::unversioned::resolver::DefaultResolver;
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, DefaultConnector, NextTimeout, Transport,
};

/// The most bytes of a response body that [`UreqClient::send`] keeps in memory, after
/// gzip decoding. The client decodes a gzip body whatever the request asked for, so the
/// limit counts the decoded bytes: a small compressed body can expand a thousand times
/// (`docs/security.md`). The answers of the metadata sources, the sync services, and the
/// update check are a few hundred KB.
pub const BODY_LIMIT: u64 = 64 * 1024 * 1024;

/// The longest time that the body of a download may send no byte. A download has no time
/// limit for the whole body (a dictionary of 500 MB on a slow line takes hours), but a
/// host that stops sending must not hold the download for ever (`docs/security.md`). The
/// limit holds for the reader of the body and for each wait of the socket, so the thread
/// that reads the socket ends and closes it too.
pub const DOWNLOAD_STALL: Duration = Duration::from_secs(60);

/// The most redirects that one request follows. A real answer of a metadata source, a
/// cover host, or downloads.readwyn.com redirects at most two or three times
/// (`docs/security.md`).
pub const MAX_REDIRECTS: u32 = 5;

const DOWNLOAD_CHUNK: usize = 1 << 16;
const DOWNLOAD_QUEUE: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
        }
    }
}

/// The hosts that a redirect of a request may go to ([`redirect_allowed`]). A redirect never
/// goes to plain http or into the local network.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Redirects {
    /// Any https host outside the local network.
    #[default]
    Public,
    /// The host of the request, and the hosts of the list. An entry that starts with `.` is
    /// each host under that name (`.hf.co` takes `cdn-lfs.hf.co`); another entry is one host.
    /// An empty list keeps each redirect on the host of the request.
    Within(Vec<String>),
    /// No redirect: a signed request of an API is valid only for its own address, so an
    /// answer that sends it elsewhere fails the request.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// Where a redirect of the request may go.
    pub redirects: Redirects,
    /// The most bytes of the body of the answer that [`HttpClient::send`] keeps, after gzip
    /// decoding: at most [`BODY_LIMIT`]. A larger body fails the request.
    pub limit: u64,
}

impl Request {
    pub fn new(method: Method, url: impl Into<String>) -> Request {
        Request {
            method,
            url: url.into(),
            headers: Vec::new(),
            body: Vec::new(),
            redirects: Redirects::Public,
            limit: BODY_LIMIT,
        }
    }

    /// Keeps each redirect of the request on its own host and the hosts of `hosts`
    /// ([`Redirects::Within`]): an answer of the API of a source, or a pinned download, comes
    /// only from the host that the app chose and its storage hosts.
    pub fn redirects_within(mut self, hosts: &[&str]) -> Request {
        self.redirects = Redirects::Within(hosts.iter().map(|h| h.to_ascii_lowercase()).collect());
        self
    }

    /// Follows no redirect ([`Redirects::None`]).
    pub fn no_redirects(mut self) -> Request {
        self.redirects = Redirects::None;
        self
    }

    /// Keeps at most `bytes` of the body of the answer, and never more than [`BODY_LIMIT`]: a
    /// small document (the update check) reads no more than it can be (`docs/security.md`).
    pub fn limit(mut self, bytes: u64) -> Request {
        self.limit = bytes.min(BODY_LIMIT);
        self
    }

    pub fn get(url: impl Into<String>) -> Request {
        Request::new(Method::Get, url)
    }

    pub fn form(method: Method, url: impl Into<String>, fields: &[(String, String)]) -> Request {
        Request::new(method, url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form_encode(fields).into_bytes())
    }

    pub fn header(mut self, name: &str, value: &str) -> Request {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    pub fn body(mut self, body: Vec<u8>) -> Request {
        self.body = body;
        self
    }

    pub fn header_value(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn form_fields(&self) -> Vec<(String, String)> {
        parse_form(&String::from_utf8_lossy(&self.body))
    }

    pub fn query(&self) -> Vec<(String, String)> {
        self.url
            .split_once('?')
            .map(|(_, q)| parse_form(q))
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Response {
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Response {
        Response {
            status,
            body: body.into(),
        }
    }

    pub fn ok(body: impl Into<Vec<u8>>) -> Response {
        Response::new(200, body)
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// True if the body is a web page ([`is_web_page`]): what the portal of a network
    /// sends instead of the JSON or the file that the app asked for.
    pub fn is_web_page(&self) -> bool {
        is_web_page(&self.body)
    }
}

/// True if `body` starts with `<!doctype html` or `<html`, after white space and a
/// UTF-8 byte order mark, without regard to case. The portal of a hotel network answers
/// each request with its web page. No answer that the app asks for (JSON, a gzip file,
/// JSONL, an image) starts so.
pub fn is_web_page(body: &[u8]) -> bool {
    let body = ryn_parse::bytes::without_utf8_bom(body);
    let start = body
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(body.len());
    let rest = &body[start..];
    [&b"<!doctype html"[..], &b"<html"[..]]
        .iter()
        .any(|tag| rest.len() >= tag.len() && rest[..tag.len()].eq_ignore_ascii_case(tag))
}

/// The kind of a fault of the network that stopped a request. The core gives the user
/// the message of the fault (`ryn_api::fault::Fault`), not the words of the HTTP client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NetFault {
    /// The connection dropped, was reset, refused, or closed, or ended before its end.
    Lost,
    /// The request reached a time limit, or the connection stalled.
    Slow,
    /// The computer finds no way to the host: the name of the host does not resolve, or
    /// the computer has no network.
    NoName,
    /// A portal of the network answered with a web page instead of the answer.
    Portal,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HttpError {
    /// A failure of the request itself, not a fault of the network: for example a bad
    /// address, a plain http address of the client of the app, too many redirects, or a body
    /// over its limit.
    #[error("network error: {0}")]
    Transport(String),
    /// A fault of the network ([`NetFault`]). `detail` gives the words of the HTTP client,
    /// for developers.
    #[error("network error: {detail}")]
    Net { fault: NetFault, detail: String },
}

impl HttpError {
    /// The error of a fault of the network.
    pub fn net(fault: NetFault, detail: impl Into<String>) -> HttpError {
        HttpError::Net {
            fault,
            detail: detail.into(),
        }
    }

    /// The fault of the network that stopped the request, if it was one.
    pub fn net_fault(&self) -> Option<NetFault> {
        match self {
            HttpError::Net { fault, .. } => Some(*fault),
            HttpError::Transport(_) => None,
        }
    }

    /// The error of a request of ureq that failed.
    fn of_ureq(error: &ureq::Error) -> HttpError {
        let detail = error.to_string();
        match ureq_fault(error) {
            Some(fault) => HttpError::Net { fault, detail },
            None => HttpError::Transport(detail),
        }
    }

    /// The error of a read of the body of an answer that failed.
    fn of_read(error: &io::Error) -> HttpError {
        let detail = error.to_string();
        match io_fault(error) {
            Some(fault) => HttpError::Net { fault, detail },
            None => HttpError::Transport(detail),
        }
    }
}

/// The fault of the network of an error of ureq, if it is one. A time limit or a stall is
/// [`NetFault::Slow`], a name that does not resolve is [`NetFault::NoName`], and each other
/// failure of the connection is [`NetFault::Lost`]. An error of the request itself (a bad
/// address, plain http, too many redirects, a body over its limit) is no fault.
fn ureq_fault(error: &ureq::Error) -> Option<NetFault> {
    match error {
        ureq::Error::Timeout(_) | ureq::Error::BodyStalled => Some(NetFault::Slow),
        ureq::Error::HostNotFound => Some(NetFault::NoName),
        ureq::Error::Io(error) => io_fault(error),
        ureq::Error::ConnectionFailed
        | ureq::Error::Protocol(_)
        | ureq::Error::Tls(_)
        | ureq::Error::Rustls(_)
        | ureq::Error::Decompress(..)
        | ureq::Error::ConnectProxyFailed(_) => Some(NetFault::Lost),
        _ => None,
    }
}

/// The fault of the network of an error of a socket or of the body of an answer. An error
/// of ureq inside the error decides as [`ureq_fault`] does.
fn io_fault(error: &io::Error) -> Option<NetFault> {
    if let Some(inner) = error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<ureq::Error>())
    {
        return ureq_fault(inner);
    }
    if is_name_lookup(error) {
        return Some(NetFault::NoName);
    }
    Some(match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => NetFault::Slow,
        io::ErrorKind::NetworkUnreachable
        | io::ErrorKind::NetworkDown
        | io::ErrorKind::HostUnreachable => NetFault::NoName,
        _ => NetFault::Lost,
    })
}

/// True if the error is a name that does not resolve. The resolver of the system gives
/// "failed to lookup address information" on Unix, and the codes WSAHOST_NOT_FOUND,
/// WSATRY_AGAIN, and WSANO_DATA on Windows.
fn is_name_lookup(error: &io::Error) -> bool {
    let windows = cfg!(windows) && matches!(error.raw_os_error(), Some(11001 | 11002 | 11004));
    windows
        || error
            .to_string()
            // Not UI text: the words of the resolver of the system, which the app compares.
            .contains("failed to lookup address information")
}

pub struct Download {
    pub status: u16,
    pub length: Option<u64>,
    /// The value of the header `Content-Range`, if the answer has one.
    pub content_range: Option<String>,
    pub body: Box<dyn Read + Send>,
}

impl Download {
    /// The first byte of the answer of a range request: the start of `Content-Range`
    /// (`bytes START-END/TOTAL`). None without the header, or with another form.
    pub fn range_start(&self) -> Option<u64> {
        let range = self.content_range.as_deref()?.trim();
        let (unit, rest) = range.split_once(' ')?;
        if !unit.eq_ignore_ascii_case("bytes") {
            return None;
        }
        let (start, _) = rest.trim_start().split_once('-')?;
        if start.is_empty() || !start.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        start.parse().ok()
    }

    /// The length of the whole file: the end of `Content-Range` (`bytes START-END/TOTAL`,
    /// or `bytes */TOTAL` in an answer 416). None without the header, for an unknown
    /// length (`*`), or with another form.
    pub fn complete_length(&self) -> Option<u64> {
        let range = self.content_range.as_deref()?.trim();
        let (unit, rest) = range.split_once(' ')?;
        if !unit.eq_ignore_ascii_case("bytes") {
            return None;
        }
        let (_, total) = rest.rsplit_once('/')?;
        let total = total.trim();
        if total.is_empty() || !total.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        total.parse().ok()
    }
}

pub trait HttpClient: Send + Sync {
    fn send(&self, request: &Request) -> Result<Response, HttpError>;

    /// Sends `request` and gives the body as a stream, for a file too large to hold in
    /// memory. The body has no size limit. The default reads the whole body with
    /// [`HttpClient::send`].
    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        let response = self.send(request)?;
        Ok(Download {
            status: response.status,
            length: Some(response.body.len() as u64),
            content_range: None,
            body: Box::new(Cursor::new(response.body)),
        })
    }
}

/// Whether a request of the client of the app goes to `url` at hop `hop` of `request` (0 is
/// the request itself, 1 its first redirect): the redirect policy of [`UreqClient`]
/// (`docs/security.md`, "Outbound connections").
///
/// - Each hop is https, and a request follows at most [`MAX_REDIRECTS`] redirects.
/// - A redirect never goes into the local network: a loopback, private, link-local, or
///   other non-public address, in each form that a URL parser accepts (`127.1`,
///   `2130706433`, `0x7f.0.0.1`, `[::ffff:127.0.0.1]`, `[fd00::1]`), and the names
///   `localhost`, `*.localhost`, `*.local`, `*.internal`, and `*.home.arpa`. The rule reads
///   the address as written: it makes no name lookup.
/// - A redirect of a request with [`Redirects::Within`] stays on its hosts, and a request with
///   [`Redirects::None`] follows none.
///
/// The request itself may go to the local network: the app chose its address.
pub fn redirect_allowed(request: &Request, hop: u32, url: &str) -> Result<(), HttpError> {
    // Not UI text: the errors of the client, for developers: the core shows its own message.
    let refuse = |why: &str| Err(HttpError::Transport(format!("{url}: {why}")));
    if hop > MAX_REDIRECTS {
        // Not UI text: an error of the client, for developers.
        return refuse("too many redirects");
    }
    if hop == 0 {
        if !url
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
        {
            // Not UI text: an error of the client, for developers.
            return refuse("https only");
        }
        return Ok(());
    }
    if request.redirects == Redirects::None {
        // Not UI text: an error of the client, for developers.
        return refuse("the request follows no redirect");
    }
    let Ok(parsed) = url::Url::parse(url) else {
        // Not UI text: an error of the client, for developers.
        return refuse("the address of the redirect does not read");
    };
    if parsed.scheme() != "https" {
        // Not UI text: an error of the client, for developers.
        return refuse("https only");
    }
    let Some(host) = parsed.host() else {
        // Not UI text: an error of the client, for developers.
        return refuse("the redirect names no host");
    };
    if is_local(&host) {
        // Not UI text: an error of the client, for developers.
        return refuse("a redirect into the local network");
    }
    if let Redirects::Within(hosts) = &request.redirects {
        let host = host.to_string();
        let own = url::Url::parse(&request.url)
            .ok()
            .and_then(|own| own.host().map(|h| h.to_string()));
        let listed = hosts.iter().any(|allowed| match allowed.strip_prefix('.') {
            Some(parent) => host
                .strip_suffix(parent)
                .is_some_and(|label| label.len() > 1 && label.ends_with('.')),
            None => *allowed == host,
        });
        if own.as_deref() != Some(host.as_str()) && !listed {
            // Not UI text: an error of the client, for developers.
            return refuse("a redirect to another host");
        }
    }
    Ok(())
}

/// Whether `host` is in the local network, or is no public address: the rule of
/// [`redirect_allowed`].
fn is_local(host: &url::Host<&str>) -> bool {
    match host {
        url::Host::Domain(name) => {
            let name = name.trim_end_matches('.').to_ascii_lowercase();
            name == "localhost"
                || [".localhost", ".local", ".internal", ".home.arpa"]
                    .iter()
                    .any(|suffix| name.ends_with(suffix))
        }
        url::Host::Ipv4(address) => !is_public_v4(*address),
        url::Host::Ipv6(address) => !is_public_v6(*address),
    }
}

fn is_public_v4(address: std::net::Ipv4Addr) -> bool {
    let [a, b, c, _] = address.octets();
    let not_public = address.is_unspecified()
        || address.is_loopback()
        || address.is_private()
        || address.is_link_local()
        || address.is_broadcast()
        || address.is_documentation()
        || address.is_multicast()
        // 0.0.0.0/8 (this network), 100.64.0.0/10 (shared address space), 192.0.0.0/24
        // (protocol assignments), 198.18.0.0/15 (benchmarks), 240.0.0.0/4 (reserved).
        || a == 0
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (b == 18 || b == 19))
        || a >= 240;
    !not_public
}

fn is_public_v6(address: std::net::Ipv6Addr) -> bool {
    let segments = address.segments();
    // An IPv4 address inside an IPv6 one: mapped (::ffff:0:0/96), compatible (::/96),
    // NAT64 (64:ff9b::/96), and 6to4 (2002::/16).
    let embedded = |high: u16, low: u16| {
        std::net::Ipv4Addr::new((high >> 8) as u8, high as u8, (low >> 8) as u8, low as u8)
    };
    if let Some(v4) = address.to_ipv4_mapped() {
        return is_public_v4(v4);
    }
    if segments[..6] == [0; 6] {
        return !address.is_unspecified()
            && !address.is_loopback()
            && is_public_v4(embedded(segments[6], segments[7]));
    }
    if segments[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        return is_public_v4(embedded(segments[6], segments[7]));
    }
    if segments[0] == 0x2002 {
        return is_public_v4(embedded(segments[1], segments[2]));
    }
    let not_public = address.is_multicast()
        // fc00::/7 (unique local), fe80::/10 (link-local), fec0::/10 (site-local),
        // 2001:db8::/32 (documentation).
        || (segments[0] & 0xfe00) == 0xfc00
        || (segments[0] & 0xffc0) == 0xfe80
        || (segments[0] & 0xffc0) == 0xfec0
        || (segments[0] == 0x2001 && segments[1] == 0x0db8);
    !not_public
}

/// The address that the `Location` of an answer to `url` names: an absolute address, or one
/// relative to `url` (RFC 3986).
fn redirect_target(url: &str, location: &str) -> Result<String, HttpError> {
    url::Url::parse(url)
        .and_then(|base| base.join(location.trim()))
        .map(String::from)
        // Not UI text: an error of the client, for developers: the core shows its own message.
        .map_err(|e| HttpError::Transport(format!("{url}: the redirect does not read: {e}")))
}

pub struct UreqClient {
    agent: ureq::Agent,
    /// The agent of a download: no time limit for the body.
    downloads: ureq::Agent,
    /// The longest time that the body of a download may send no byte.
    stall: Duration,
    /// Whether the client keeps the whole policy of [`redirect_allowed`]. The client that
    /// sends plain http keeps only the limit of [`MAX_REDIRECTS`].
    careful: bool,
}

/// The TLS of the client: the crypto of aws-lc-rs, which the protocol uses too
/// (`ryn_protocol::tls`), so the app carries no second crypto library. The roots are the
/// ones of `webpki-roots`, as with the default of ureq.
fn tls() -> ureq::tls::TlsConfig {
    ureq::tls::TlsConfig::builder()
        .unversioned_rustls_crypto_provider(std::sync::Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .build()
}

impl Default for UreqClient {
    /// The client of the app: https only, also after a redirect (`docs/security.md`).
    fn default() -> Self {
        UreqClient::build(true, DOWNLOAD_STALL)
    }
}

impl UreqClient {
    /// A client that also sends plain http. Only the tests with a server on this computer
    /// and the test copy of the update document (`READWYN_UPDATE_URL`) use it.
    pub fn allowing_plain_http() -> UreqClient {
        UreqClient::build(false, DOWNLOAD_STALL)
    }

    /// The agents follow no redirect: the client follows each one by its policy
    /// ([`UreqClient::follow`]).
    fn build(https_only: bool, stall: Duration) -> UreqClient {
        let config = ureq::Agent::config_builder()
            .https_only(https_only)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(30)))
            .user_agent("readwyn/0.1")
            .tls_config(tls())
            .build();
        let downloads = ureq::Agent::config_builder()
            .https_only(https_only)
            .max_redirects(0)
            .tls_config(tls())
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(30)))
            .timeout_recv_response(Some(Duration::from_secs(60)))
            .user_agent("readwyn/0.1")
            .build();
        let connector = StallLimit {
            inner: DefaultConnector::new(),
            stall,
        };
        UreqClient {
            agent: config.into(),
            downloads: ureq::Agent::with_parts(downloads, connector, DefaultResolver::default()),
            stall,
            careful: https_only,
        }
    }

    /// Sends `request` with `call` and follows the redirects of its answers, each one only
    /// if the policy of the client allows it ([`redirect_allowed`]). A 303, and a 301 or 302
    /// of a request with a body, becomes a GET without the body; a 307 and a 308 keep the
    /// method and the body. A redirect drops the `Authorization` header, as ureq does.
    fn follow(
        &self,
        request: &Request,
        call: impl Fn(&Request) -> Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<ureq::http::Response<ureq::Body>, HttpError> {
        let mut hop_request = request.clone();
        let mut hop = 0;
        loop {
            if self.careful {
                redirect_allowed(request, hop, &hop_request.url)?;
            } else if hop > MAX_REDIRECTS {
                return Err(HttpError::Transport(format!(
                    // Not UI text: an error of the client, for developers.
                    "{}: too many redirects",
                    hop_request.url
                )));
            }
            let response = call(&hop_request).map_err(|e| HttpError::of_ureq(&e))?;
            let status = response.status().as_u16();
            let location = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok());
            let location = match (status, location) {
                (301 | 302 | 303 | 307 | 308, Some(location)) => location.to_owned(),
                _ => return Ok(response),
            };
            drop(response);
            hop_request.url = redirect_target(&hop_request.url, &location)?;
            hop_request
                .headers
                .retain(|(name, _)| !name.eq_ignore_ascii_case("authorization"));
            let to_get = status == 303
                || (matches!(status, 301 | 302)
                    && matches!(hop_request.method, Method::Post | Method::Put));
            if to_get {
                hop_request.method = Method::Get;
                hop_request.body.clear();
                hop_request
                    .headers
                    .retain(|(name, _)| !name.eq_ignore_ascii_case("content-type"));
            }
            hop += 1;
        }
    }
}

/// The connector of the download agent: the connector of ureq, with a time limit on each
/// wait for the socket. ureq has a time limit for the whole body only. Without this limit,
/// the thread that reads the body of a host that stops sending waits for ever, with its
/// socket open.
#[derive(Debug)]
struct StallLimit {
    inner: DefaultConnector,
    stall: Duration,
}

impl Connector for StallLimit {
    type Out = Stalls;

    fn connect(
        &self,
        details: &ConnectionDetails,
        chained: Option<()>,
    ) -> Result<Option<Stalls>, ureq::Error> {
        Ok(self.inner.connect(details, chained)?.map(|inner| Stalls {
            inner,
            stall: self.stall,
        }))
    }
}

/// A connection whose waits end after its stall time.
#[derive(Debug)]
struct Stalls {
    inner: Box<dyn Transport>,
    stall: Duration,
}

impl Stalls {
    fn limit(&self, timeout: NextTimeout) -> NextTimeout {
        if *timeout.after > self.stall {
            NextTimeout {
                after: self.stall.into(),
                reason: timeout.reason,
            }
        } else {
            timeout
        }
    }
}

impl Transport for Stalls {
    fn buffers(&mut self) -> &mut dyn Buffers {
        self.inner.buffers()
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), ureq::Error> {
        let timeout = self.limit(timeout);
        self.inner.transmit_output(amount, timeout)
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        let timeout = self.limit(timeout);
        self.inner.await_input(timeout)
    }

    fn is_open(&mut self) -> bool {
        self.inner.is_open()
    }

    fn is_tls(&self) -> bool {
        self.inner.is_tls()
    }
}

impl HttpClient for UreqClient {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        let mut response = self.follow(request, |request| match request.method {
            Method::Get | Method::Delete => {
                let mut builder = if request.method == Method::Get {
                    self.agent.get(&request.url)
                } else {
                    self.agent.delete(&request.url)
                };
                for (name, value) in &request.headers {
                    builder = builder.header(name, value);
                }
                builder.call()
            }
            Method::Post | Method::Put => {
                let mut builder = if request.method == Method::Post {
                    self.agent.post(&request.url)
                } else {
                    self.agent.put(&request.url)
                };
                for (name, value) in &request.headers {
                    builder = builder.header(name, value);
                }
                builder.send(&request.body[..])
            }
        })?;
        let status = response.status().as_u16();
        // The limit of ureq counts the bytes before gzip decoding; `take` counts the bytes
        // after it, with the limit of the request.
        let limit = request.limit.min(BODY_LIMIT);
        let mut body = Vec::new();
        response
            .body_mut()
            .with_config()
            .limit(BODY_LIMIT)
            .reader()
            .take(limit + 1)
            .read_to_end(&mut body)
            .map_err(|e| HttpError::of_read(&e))?;
        if body.len() as u64 > limit {
            return Err(HttpError::Transport(format!(
                // Not UI text: an error of the download, for developers: the core shows its own message.
                "the response body is larger than {limit} bytes"
            )));
        }
        Ok(Response { status, body })
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        let response = self.follow(request, |request| {
            let mut builder = self.downloads.get(&request.url);
            for (name, value) in &request.headers {
                builder = builder.header(name, value);
            }
            builder.call()
        })?;
        let status = response.status().as_u16();
        let length = response.body().content_length();
        let content_range = response
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let body = response.into_body().into_reader();
        let body =
            Watched::start(body, self.stall).map_err(|e| HttpError::Transport(e.to_string()))?;
        Ok(Download {
            status,
            length,
            content_range,
            body: Box::new(body),
        })
    }
}

/// A download body that fails a read when no byte came for its stall time. A thread
/// reads the body and passes it on in pieces, so the reader can wait with a time limit.
/// If the reader stops (a stall, or the user stopped the download), the thread ends at
/// its next piece.
struct Watched {
    pieces: Receiver<io::Result<Vec<u8>>>,
    stall: Duration,
    piece: Vec<u8>,
    at: usize,
    ended: bool,
}

impl Watched {
    fn start(mut body: impl Read + Send + 'static, stall: Duration) -> io::Result<Watched> {
        let (send, pieces) = mpsc::sync_channel(DOWNLOAD_QUEUE);
        // The thread is not joined: it ends with the body, or at its next piece after the
        // reader is gone.
        let _reader = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("ryn-http download".to_owned())
            .spawn(move || {
                loop {
                    let mut piece = vec![0u8; DOWNLOAD_CHUNK];
                    let read = loop {
                        match body.read(&mut piece) {
                            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                            read => break read,
                        }
                    };
                    let last = !matches!(read, Ok(n) if n > 0);
                    let message = read.map_err(timeout_as_stall).map(|n| {
                        piece.truncate(n);
                        piece
                    });
                    if send.send(message).is_err() || last {
                        return;
                    }
                }
            })?;
        Ok(Watched {
            pieces,
            stall,
            piece: Vec::new(),
            at: 0,
            ended: false,
        })
    }
}

/// The error of a read of the body: a time limit of the socket (the [`StallLimit`] of the
/// connection) is a stall, as the time limit of [`Watched`]. Both limits have the same
/// time, so either can end the read first.
fn timeout_as_stall(error: io::Error) -> io::Error {
    let timeout = error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<ureq::Error>())
        .is_some_and(|inner| matches!(inner, ureq::Error::Timeout(_)));
    if timeout {
        io::Error::new(io::ErrorKind::TimedOut, error.to_string())
    } else {
        error
    }
}

impl Read for Watched {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        while self.at == self.piece.len() {
            if self.ended {
                return Ok(0);
            }
            match self.pieces.recv_timeout(self.stall) {
                Ok(Ok(piece)) => {
                    self.ended = piece.is_empty();
                    self.piece = piece;
                    self.at = 0;
                }
                Ok(Err(error)) => return Err(error),
                Err(RecvTimeoutError::Timeout) => {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        // Not UI text: an error of the download, for developers: the core shows its own message.
                        format!("the server sent nothing for {} s", self.stall.as_secs()),
                    ));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        // Not UI text: an error of the download, for developers: the core shows its own message.
                        "the download ended without its end",
                    ));
                }
            }
        }
        let n = buf.len().min(self.piece.len() - self.at);
        buf[..n].copy_from_slice(&self.piece[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

/// A fake client for tests. It answers from canned routes and records every request.
/// A request without a route gets status 404.
#[derive(Default)]
pub struct FakeHttp {
    routes: Mutex<Vec<(Method, String, Answer)>>,
    requests: Mutex<Vec<Request>>,
}

/// The answer of a route of [`FakeHttp`]: a response, or the error of a failed request.
type Answer = Result<Response, HttpError>;

impl FakeHttp {
    pub fn new() -> FakeHttp {
        FakeHttp::default()
    }

    /// Answers requests whose URL starts with `url_prefix`. A later route wins over an
    /// earlier one.
    pub fn on(&self, method: Method, url_prefix: &str, response: Response) -> &FakeHttp {
        self.routes
            .lock()
            .push((method, url_prefix.to_owned(), Ok(response)));
        self
    }

    /// Fails requests whose URL starts with `url_prefix` with `error`, as a network that
    /// drops does. A later route wins over an earlier one.
    pub fn fail(&self, method: Method, url_prefix: &str, error: HttpError) -> &FakeHttp {
        self.routes
            .lock()
            .push((method, url_prefix.to_owned(), Err(error)));
        self
    }

    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().clone()
    }

    pub fn requests_to(&self, method: Method, fragment: &str) -> Vec<Request> {
        self.requests()
            .into_iter()
            .filter(|r| r.method == method && r.url.contains(fragment))
            .collect()
    }
}

impl HttpClient for FakeHttp {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        self.requests.lock().push(request.clone());
        let routes = self.routes.lock();
        routes
            .iter()
            .rev()
            .find(|(method, prefix, _)| {
                *method == request.method && request.url.starts_with(prefix)
            })
            .map(|(_, _, answer)| answer.clone())
            // Not UI text: an error of the download, for developers: the core shows its own message.
            .unwrap_or_else(|| Ok(Response::new(404, "no route")))
    }
}

/// The clock of a [`Pace`]: the time now, and a wait. The app uses [`SystemPaceClock`]. A
/// test gives a clock that it controls, so that the test does not measure the load of the
/// machine.
pub trait PaceClock: Send + Sync {
    fn now(&self) -> std::time::Instant;
    fn sleep(&self, duration: Duration);
}

/// The clock of the system and [`std::thread::sleep`].
pub struct SystemPaceClock;

impl PaceClock for SystemPaceClock {
    fn now(&self) -> std::time::Instant {
        std::time::Instant::now()
    }

    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

/// A clock for tests that a [`Pace`] reads: its time moves only when the pace waits. It
/// records each wait.
pub struct FakePaceClock {
    start: std::time::Instant,
    /// The time since `start`, and each wait.
    state: Mutex<(Duration, Vec<Duration>)>,
}

impl Default for FakePaceClock {
    fn default() -> Self {
        FakePaceClock {
            start: std::time::Instant::now(),
            state: Mutex::new((Duration::ZERO, Vec::new())),
        }
    }
}

impl FakePaceClock {
    /// Moves the time on without a wait of the pace.
    pub fn advance(&self, duration: Duration) {
        self.state.lock().0 += duration;
    }

    /// Each wait of the pace, in order.
    pub fn waits(&self) -> Vec<Duration> {
        self.state.lock().1.clone()
    }
}

impl PaceClock for FakePaceClock {
    fn now(&self) -> std::time::Instant {
        self.start + self.state.lock().0
    }

    fn sleep(&self, duration: Duration) {
        let mut state = self.state.lock();
        state.0 += duration;
        state.1.push(duration);
    }
}

/// The pace of a service that allows one request each interval: each [`Pace::wait`] returns
/// at least `interval` after the return of the one before. The lock also keeps two callers
/// from waiting at the same time.
pub struct Pace {
    interval: Duration,
    clock: std::sync::Arc<dyn PaceClock>,
    last: Mutex<Option<std::time::Instant>>,
}

impl Pace {
    pub fn new(interval: Duration) -> Pace {
        Pace::with_clock(interval, std::sync::Arc::new(SystemPaceClock))
    }

    /// A pace that reads and waits with `clock`.
    pub fn with_clock(interval: Duration, clock: std::sync::Arc<dyn PaceClock>) -> Pace {
        Pace {
            interval,
            clock,
            last: Mutex::new(None),
        }
    }

    /// Waits for the rest of the interval since the last wait. The first wait does not wait.
    pub fn wait(&self) {
        let mut last = self.last.lock();
        if let Some(at) = *last {
            let next = at + self.interval;
            let now = self.clock.now();
            if next > now {
                self.clock.sleep(next - now);
            }
        }
        *last = Some(self.clock.now());
    }
}

/// An HTTP client that sends at most one request each interval, for example to Goodreads,
/// whose terms allow one request a second (`ryn_sync::GOODREADS_PACE`).
pub struct Paced {
    inner: std::sync::Arc<dyn HttpClient>,
    pace: Pace,
}

impl Paced {
    pub fn new(inner: std::sync::Arc<dyn HttpClient>, interval: Duration) -> Paced {
        Paced {
            inner,
            pace: Pace::new(interval),
        }
    }
}

impl HttpClient for Paced {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        self.pace.wait();
        self.inner.send(request)
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        self.pace.wait();
        self.inner.download(request)
    }
}

pub fn form_encode(fields: &[(String, String)]) -> String {
    fields
        .iter()
        .map(|(k, v)| format!("{}={}", percent::encode(k), percent::encode(v)))
        .collect::<Vec<_>>()
        .join("&")
}

pub fn parse_form(text: &str) -> Vec<(String, String)> {
    text.split('&')
        .filter(|p| !p.is_empty())
        .map(|pair| {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            (percent::decode_form(k), percent::decode_form(v))
        })
        .collect()
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lib_net_fault_tests.rs"]
mod net_fault_tests;

#[cfg(test)]
#[path = "lib_redirect_policy_tests.rs"]
mod redirect_policy_tests;

#[cfg(test)]
#[path = "lib_paced_tests.rs"]
mod paced_tests;
