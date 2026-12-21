//! Connections to a server: the handshake, pairing, and a pool of open connections.

use ryn_protocol::local::{
    SocketHandle, UnixStream, keep_alive, local_handle, peek_closed, tcp_handle,
};
use ryn_text::text;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use parking_lot::{Condvar, Mutex};
use ryn_api::fault::Fault;
use ryn_api::server::DEFAULT_PORT;
use ryn_api::{ApiError, ApiResult, ErrorKind, Level};
use ryn_protocol::cpace::Role;
use ryn_protocol::keys::{self, HybridKey, PublicKey};
use ryn_protocol::tls;
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, MacStatus, Opening, PROTOCOL, PairStep, RawReply,
    ServerProof, read_frame, read_frame_with_body_limit, read_handshake_frame, write_frame,
};
use ryn_server::pairing;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);

/// How long a connection to another Mac may go without progress (no byte read or
/// written) before this Mac checks that the other Mac still answers. A call that is
/// slow on the other Mac (a chapter render, an import) waits as long as the check
/// passes; each read or write of a large file makes progress all the time.
#[cfg(not(test))]
const STALL: Duration = Duration::from_secs(4);
#[cfg(test)]
const STALL: Duration = Duration::from_millis(300);

/// How long the check may take: to connect, and to get the greeting.
#[cfg(not(test))]
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
#[cfg(test)]
const PROBE_TIMEOUT: Duration = Duration::from_millis(300);

// The TCP keepalive of a connection to another Mac is `ryn_protocol::local::keep_alive`: the
// check of a stalled connection ([`Watched`]) cannot tell that an open connection died
// while the other Mac still takes new ones; the system notices it with these options.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Endpoint {
    /// The Unix socket of the server of this Mac.
    Socket(PathBuf),
    /// The TCP address of the server of another Mac, `host:port`.
    Tcp(String),
}

impl Endpoint {
    /// The endpoint for an address that the user typed: `host`, or `host:port`.
    pub fn tcp(address: &str) -> ApiResult<Endpoint> {
        let address = address.trim();
        if address.is_empty() {
            return Err(ApiError::invalid(text!("client-enter-address")));
        }
        let with_port = if address
            .rsplit_once(':')
            .is_some_and(|(_, p)| p.parse::<u16>().is_ok())
        {
            address.to_owned()
        } else {
            format!("{address}:{DEFAULT_PORT}")
        };
        Ok(Endpoint::Tcp(with_port))
    }

    /// The address as the user sees it.
    pub fn address(&self) -> String {
        match self {
            Endpoint::Socket(path) => path.display().to_string(),
            Endpoint::Tcp(address) => address.clone(),
        }
    }
}

/// This Mac, as a server sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub mac_id: String,
    pub mac_name: String,
}

/// What the server said at the end of a handshake that let this Mac in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Welcome {
    pub server_id: String,
    pub server_name: String,
    pub level: Level,
    pub server_version: String,
    pub server_platform: String,
    /// The build of the server (`Greeting::build`). Empty for a server before the field.
    pub server_build: String,
    /// The server runs without the app (`Greeting::headless`).
    pub headless: bool,
}

/// Why a connection did not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Unreachable(String),
    Refused {
        status: MacStatus,
        message: String,
        server_id: String,
        server_name: String,
        /// Set if this Mac closed the connection before it sent anything: the server
        /// showed another key than the pinned key (`ryn_api::Connection::sent_nothing`).
        sent_nothing: bool,
        /// The server ID of the pinned key that refused the server: Forget deletes that
        /// pin (`ryn_api::Connection::refused_pin`). `None` for every other refusal.
        refused_pin: Option<String>,
    },
    /// The request to pair waits for the owner of the server.
    Waiting {
        server_id: String,
        server_name: String,
    },
    /// The server answered, and it does not know this Mac (or this Mac has no key for
    /// it): this Mac pairs first, with a code or with a request.
    NeedsPairing {
        server_id: String,
        server_name: String,
        /// The server runs without the app (`ryn-server`).
        headless: bool,
    },
}

impl Failure {
    pub fn into_error(self) -> ApiError {
        match self {
            Failure::Unreachable(message) => ApiError::new(ErrorKind::Network, message),
            Failure::Refused { message, .. } => ApiError::new(ErrorKind::NotConnected, message),
            Failure::Waiting { server_name, .. } => ApiError::new(
                ErrorKind::NotConnected,
                text!("client-waiting-to-allow", name = server_name.as_str()),
            ),
            Failure::NeedsPairing { server_name, .. } => ApiError::new(
                ErrorKind::NotConnected,
                text!("client-needs-to-know", name = server_name.as_str()),
            ),
        }
    }
}

type Reader = BufReader<Source>;

/// The read side of a connection, with a handle of its socket: [`Link::closed`] looks
/// at the socket without reading from it.
struct Source {
    read: Box<dyn Read + Send>,
    socket: SocketHandle,
}

impl Source {
    fn new(read: impl Read + Send + 'static, socket: SocketHandle) -> Reader {
        BufReader::new(Source {
            read: Box::new(read),
            socket,
        })
    }
}

impl Read for Source {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read.read(buf)
    }
}

#[derive(Debug)]
pub enum CallError {
    /// The call did not go out whole: the server cannot have done it.
    NotSent(io::Error),
    /// The call went out, and no answer came: the server may have done it.
    NoAnswer(io::Error),
}

impl CallError {
    fn io(&self) -> &io::Error {
        match self {
            CallError::NotSent(error) | CallError::NoAnswer(error) => error,
        }
    }
}
type Writer = BufWriter<Box<dyn Write + Send>>;

/// One open connection after the handshake.
pub struct Link {
    read: Reader,
    write: Writer,
    pub welcome: Welcome,
}

/// A TCP stream to another Mac that waits while the other Mac answers. If the stream
/// makes no progress for [`STALL`], this Mac checks with a new connection that the other
/// Mac still answers ([`answers`]): it opens TLS and proves its key (`ServerProof`) within
/// [`PROBE_TIMEOUT`]. If it does not, the read or the write fails with `TimedOut`, about
/// 7 s after the last byte, the call fails with a network error, and the client closes its
/// other idle connections to that Mac. A Mac that sleeps or leaves the network sends no
/// reset, and without the check a read waits until the system drops the connection, which
/// can take minutes.
struct Watched {
    stream: TcpStream,
    address: String,
    /// The server ID and the key that the server proved at the start of this connection.
    /// Once they are set, a check passes only if the server proves them again, so another
    /// device at the address cannot hold the call open (`docs/security.md`).
    proven: Arc<OnceLock<(String, PublicKey)>>,
}

impl Watched {
    /// After an error of the stream: `Ok` to try again, or the error. The end of the timeout
    /// of a read or a write ([`ryn_protocol::local::is_read_timeout`]) tries again; another
    /// error, for example a connection that the system dropped ([`keep_alive`]), ends the
    /// call.
    fn stalled(&self, error: io::Error) -> io::Result<()> {
        if !ryn_protocol::local::is_read_timeout(&error) {
            return Err(error);
        }
        if answers(&self.address, self.proven.get()) {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                text!("client-stopped-answering"),
            ))
        }
    }
}

impl Read for Watched {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            match (&self.stream).read(buf) {
                Err(error) => self.stalled(error)?,
                done => return done,
            }
        }
    }
}

impl Write for Watched {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        loop {
            match (&self.stream).write(buf) {
                Err(error) => self.stalled(error)?,
                done => return done,
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        (&self.stream).flush()
    }
}

/// A byte stream that reads and writes: the TCP stream under TLS.
trait Duplex: Read + Write + Send {}

impl<T: Read + Write + Send> Duplex for T {}

type Tls = tls::Half<rustls::ClientConnection, Box<dyn Duplex>>;

/// True if the server at `address` opens TLS and proves its key within
/// [`PROBE_TIMEOUT`]. With `proven`, the proof must give that server ID and that key: the
/// server that the connection proved, which is the pinned server of a paired Mac. The
/// check sends no frame: it needs no [`Hello`].
fn answers(address: &str, proven: Option<&(String, PublicKey)>) -> bool {
    match tcp(address, false) {
        Ok((stream, _)) => {
            tls::open_client(Box::new(stream) as Box<dyn Duplex>).is_ok_and(|channel| {
                proven.is_none_or(|(server_id, key)| {
                    channel.proof.server_id == *server_id && channel.proof.public_key == *key
                })
            })
        }
        Err(_) => false,
    }
}

/// What a check of the server's key before [`Hello`] says: go on, or the failure. It gets
/// the [`ServerProof`] and whether its signatures are correct for the key of the TLS
/// handshake. A check of a pinned server refuses a wrong signature as it refuses a wrong
/// key; else a wrong signature fails as a device that is not Readwyn server.
pub type KeyCheck<'a> = &'a dyn Fn(&ServerProof, bool) -> Result<(), Failure>;

/// The key of the server of a new TCP connection, from its [`ServerProof`].
#[derive(Debug, Clone)]
pub struct ServerKey {
    pub exporter: tls::Exporter,
    /// The proof, whose key is the key of the TLS handshake.
    pub proof: ServerProof,
}

fn not_the_paired_server(name: &str) -> String {
    text!("client-not-the-paired", name = name)
}

/// The failure of a connection to a server that is not the pinned server: the state of a
/// refused connection (`docs/engine/server.md`, "The pinned server key").
fn wrong_server(proof: &ServerProof, pinned_id: &str, name: &str) -> Failure {
    Failure::Refused {
        status: MacStatus::Denied,
        message: not_the_paired_server(name),
        server_id: proof.server_id.clone(),
        server_name: name.to_owned(),
        sent_nothing: true,
        refused_pin: Some(pinned_id.to_owned()),
    }
}

/// The reason of the system (refused, timed out, no route) does not tell the user more
/// than what to check.
fn unreachable(address: &str) -> Failure {
    Failure::Unreachable(text!("client-cant-reach-address", address = address))
}

/// A name of an address that does not resolve: the network has no name service, which
/// is the fault of a computer without its network (`docs/storage.md`, "Faults of the
/// computer").
fn no_name() -> Failure {
    Failure::Unreachable(Fault::NetworkOffline.message())
}

/// A device that answered the TLS handshake with something that is not TLS, for example
/// the web page of the portal of a hotel network.
fn portal() -> Failure {
    Failure::Unreachable(Fault::NetworkPortal.message())
}

/// A device that answered, but not as Readwyn server of this version does (no TLS 1.3
/// with `X25519MLKEM768`, no correct `ServerProof`, or a server ID that is not plain).
fn not_readwyn(address: &str) -> Failure {
    Failure::Unreachable(text!("client-not-readwyn", address = address))
}

/// A TCP connection to `address`, with the timeouts of a watched connection or of a
/// check, and the handle of its socket.
fn tcp(address: &str, watch: bool) -> Result<(TcpStream, SocketHandle), Failure> {
    let addrs: Vec<_> = address.to_socket_addrs().map_err(|_| no_name())?.collect();
    let (connect, stall) = if watch {
        (CONNECT_TIMEOUT, STALL)
    } else {
        (PROBE_TIMEOUT, PROBE_TIMEOUT)
    };
    for addr in addrs {
        if let Ok(stream) = TcpStream::connect_timeout(&addr, connect) {
            let _ = stream.set_nodelay(true);
            // The timeouts belong to the socket: they apply to both clones.
            stream
                .set_read_timeout(Some(stall))
                .and_then(|()| stream.set_write_timeout(Some(stall)))
                .map_err(|_| unreachable(address))?;
            let socket = tcp_handle(stream.try_clone().map_err(|_| unreachable(address))?);
            if watch {
                keep_alive(&stream);
            }
            return Ok((stream, socket));
        }
    }
    Err(unreachable(address))
}

/// The streams of a new connection. A TCP connection runs inside TLS 1.3: the client
/// reads the [`ServerProof`] and runs `check` on it before it gives the streams, so this
/// Mac sends no frame to a server whose key `check` refuses. A TCP connection is
/// [`Watched`] if `watch` is set; else it fails after [`PROBE_TIMEOUT`] without progress.
fn streams(
    endpoint: &Endpoint,
    watch: bool,
    check: KeyCheck,
) -> Result<(Reader, Writer, Option<ServerKey>), Failure> {
    match endpoint {
        Endpoint::Socket(path) => {
            let stream = UnixStream::connect(path)
                .map_err(|e| Failure::Unreachable(format!("{}: {e}", path.display())))?;
            // The server of this Mac runs as this user. A process of another user that
            // listens at the path of the socket first is not the server: this Mac sends
            // it nothing (`docs/security.md`).
            if !ryn_protocol::local::peer_is_this_user(&stream) {
                return Err(Failure::Unreachable(text!(
                    "client-socket-of-another-user",
                    path = path.display().to_string()
                )));
            }
            let clone = || {
                stream
                    .try_clone()
                    .map_err(|e| Failure::Unreachable(e.to_string()))
            };
            let (read, socket) = (clone()?, clone()?);
            Ok((
                Source::new(read, local_handle(socket)),
                BufWriter::new(Box::new(stream)),
                None,
            ))
        }
        Endpoint::Tcp(address) => {
            let (stream, socket) = tcp(address, watch)?;
            let proven_server = Arc::new(OnceLock::new());
            let io: Box<dyn Duplex> = if watch {
                Box::new(Watched {
                    stream,
                    address: address.clone(),
                    proven: proven_server.clone(),
                })
            } else {
                Box::new(stream)
            };
            let failed = |error: io::Error| match error.kind() {
                io::ErrorKind::InvalidData if not_tls(&error) => portal(),
                io::ErrorKind::InvalidData => not_readwyn(address),
                _ => io_failure(error),
            };
            let mut stream = tls::connect(io).map_err(failed)?;
            let exporter = tls::client_exporter(&stream.conn).map_err(failed)?;
            let tls_key = tls::server_tls_key(&stream.conn).ok_or_else(|| not_readwyn(address))?;
            let (proof, _) = read_handshake_frame::<ServerProof>(&mut stream).map_err(failed)?;
            if !plain_server_id(&proof.server_id) {
                return Err(not_readwyn(address));
            }
            let proven = proof.proves(&exporter, &tls_key);
            check(&proof, proven)?;
            if !proven {
                return Err(not_readwyn(address));
            }
            let _ = proven_server.set((proof.server_id.clone(), proof.public_key.clone()));
            let key = ServerKey { exporter, proof };
            let (read, write): (Tls, Tls) = tls::Half::pair(stream);
            Ok((
                Source::new(read, socket),
                BufWriter::new(Box::new(write)),
                Some(key),
            ))
        }
    }
}

/// True if an error of the TLS handshake says that the other device answered with bytes
/// that are not TLS, for example the web page of the portal of a hotel network.
fn not_tls(error: &io::Error) -> bool {
    error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<rustls::Error>())
        .is_some_and(|inner| matches!(inner, rustls::Error::InvalidMessage(_)))
}

/// A connection that ended in the handshake: the network lost it. The words of the system
/// ("Connection reset by peer") do not tell the user more (`docs/storage.md`, "Faults of the
/// computer").
fn io_failure(_: io::Error) -> Failure {
    Failure::Unreachable(Fault::NetworkLost.message())
}

/// The pinned key of a server: the public key that this Mac checks at each connection
/// to it, and the name of the server for the message of a refused key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pinned {
    pub key: PublicKey,
    pub name: String,
}

/// The key of this Mac for one server, with the pinned key of that server.
#[derive(Debug, Clone)]
pub struct PairedKey {
    pub server_id: String,
    pub mac: HybridKey,
    pub pinned: Pinned,
}

/// A request to pair that waits: its pairing number, and the key of the server that
/// took it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub number: String,
    pub server_id: String,
    pub pinned: Pinned,
}

/// A check before [`Hello`] that refuses a server whose ID has a pinned key, if the
/// server shows another key. `pins` gives the pinned key of a server ID.
pub fn pin_check(
    pins: &dyn Fn(&str) -> Option<Pinned>,
) -> impl Fn(&ServerProof, bool) -> Result<(), Failure> + '_ {
    move |proof: &ServerProof, proven: bool| match pins(&proof.server_id) {
        Some(pinned) if !proven || pinned.key != proof.public_key => {
            Err(wrong_server(proof, &proof.server_id, &pinned.name))
        }
        _ => Ok(()),
    }
}

/// A check before [`Hello`] that lets only the server `server_id` with the key `pinned`
/// in, with the message `message` for any other server.
pub fn only(
    server_id: &str,
    pinned: &Pinned,
    message: String,
) -> impl Fn(&ServerProof, bool) -> Result<(), Failure> {
    let server_id = server_id.to_owned();
    let pinned = pinned.clone();
    move |proof: &ServerProof, proven: bool| {
        if proven && proof.server_id == server_id && proof.public_key == pinned.key {
            Ok(())
        } else {
            Err(Failure::Refused {
                status: MacStatus::Denied,
                message: message.clone(),
                server_id: proof.server_id.clone(),
                server_name: pinned.name.clone(),
                sent_nothing: true,
                refused_pin: None,
            })
        }
    }
}

fn greet(
    endpoint: &Endpoint,
    identity: &Identity,
    watch: bool,
    check: KeyCheck,
) -> Result<(Reader, Writer, Greeting, Option<ServerKey>), Failure> {
    let (mut read, mut write, key) = streams(endpoint, watch, check)?;
    let hello = Hello {
        protocol: PROTOCOL,
        mac_id: identity.mac_id.clone(),
        mac_name: identity.mac_name.clone(),
        version: ryn_core::updates::VERSION.to_owned(),
        build: ryn_core::updates::build().to_owned(),
    };
    write_frame(&mut write, &hello, &[]).map_err(io_failure)?;
    // The greeting comes before any pairing: a frame of the handshake, with no body.
    let (mut greeting, _) = read_handshake_frame::<Greeting>(&mut read).map_err(io_failure)?;
    // The name of the server is a text that the user sees: the clean text rule
    // (`docs/security.md`, "Clean text"). A name of only such characters gives the ID.
    greeting.server_name = ryn_parse::clean::clean_value(&greeting.server_name)
        .unwrap_or_else(|| greeting.server_id.clone());
    let same_id = key
        .as_ref()
        .is_none_or(|key| key.proof.server_id == greeting.server_id);
    // `local` lets a Mac in without a key: the server of this Mac sends it only on its
    // Unix socket, to the same user. A device that sends it over TCP is not Readwyn
    // server, and gets no opening (`docs/engine/server.md`).
    let local_over_tcp = greeting.local && matches!(endpoint, Endpoint::Tcp(_));
    if !plain_server_id(&greeting.server_id) || !same_id || local_over_tcp {
        return Err(not_readwyn(&endpoint.address()));
    }
    Ok((read, write, greeting, key))
}

/// The longest server ID that this Mac accepts in a greeting. A server ID is the device
/// ID of the server's Mac: 32 hex digits (`ryn_core::config::device_id`). The limit
/// leaves room for an ID of another form, and keeps the ID short in the Keychain names,
/// `connection.json`, and the folders of `Offline/` and `Remote/` (`docs/security.md`).
/// The rule has one home, `ryn_protocol::wire::plain_id`, which the server also applies
/// to the ID of a Mac that pairs.
#[cfg(test)]
const MAX_SERVER_ID: usize = ryn_protocol::wire::MAX_ID;

/// True if `id` can be the server ID of a greeting: 1 to `wire::MAX_ID` lower-case
/// ASCII letters, digits, '-', or '_'. The ID goes into the Keychain name of the key and
/// into paths of this Mac, so an ID with '/', '.', or another character is refused before
/// this Mac uses it. An upper-case letter is refused too: on a volume that ignores letter
/// case, the ID of a paired server in upper case would name the folders of that server in
/// `Offline/` and `Remote/`, without its pin (`docs/security.md`).
fn plain_server_id(id: &str) -> bool {
    ryn_protocol::wire::plain_id(id)
}

fn admission_failure(admission: Admission, greeting: &Greeting, address: &str) -> Failure {
    match admission {
        Admission::Waiting => Failure::Waiting {
            server_id: greeting.server_id.clone(),
            server_name: greeting.server_name.clone(),
        },
        Admission::Refused { status, message } => Failure::Refused {
            status,
            // The message of the other server is a text that the user sees, on one line:
            // the clean text rule (`docs/security.md`, "Clean text").
            message: ryn_api::system::of_this_device(ryn_parse::clean::clean_text(&message)),
            server_id: greeting.server_id.clone(),
            server_name: greeting.server_name.clone(),
            sent_nothing: false,
            refused_pin: None,
        },
        _ => not_readwyn(address),
    }
}

fn admit(
    mut read: Reader,
    mut write: Writer,
    greeting: Greeting,
    opening: &impl serde::Serialize,
    address: &str,
) -> Result<Link, Failure> {
    write_frame(&mut write, opening, &[]).map_err(io_failure)?;
    let (admission, _) = read_handshake_frame::<Admission>(&mut read).map_err(io_failure)?;
    match admission {
        Admission::Welcome { level } => Ok(Link {
            read,
            write,
            welcome: Welcome {
                server_id: greeting.server_id,
                server_name: greeting.server_name,
                level,
                server_version: greeting.version,
                server_platform: greeting.platform,
                server_build: greeting.build,
                headless: greeting.headless,
            },
        }),
        other => Err(admission_failure(other, &greeting, address)),
    }
}

fn step(
    read: &mut Reader,
    write: &mut Writer,
    frame: &impl serde::Serialize,
) -> Result<Admission, Failure> {
    write_frame(write, frame, &[]).map_err(io_failure)?;
    read_handshake_frame::<Admission>(read)
        .map(|(admission, _)| admission)
        .map_err(io_failure)
}

impl Link {
    /// Opens a connection: through the Unix socket without a key, or through TCP with the
    /// key that this Mac made when it paired. Over TCP with `key`, the server must show
    /// the server ID and the pinned key of `key`; else the connection fails before this
    /// Mac sends [`Hello`] ("This is not the … that this Mac paired with.").
    pub fn open(
        endpoint: &Endpoint,
        identity: &Identity,
        key: Option<&PairedKey>,
    ) -> Result<Link, Failure> {
        let check = |proof: &ServerProof, proven: bool| match key {
            Some(paired)
                if !proven
                    || proof.server_id != paired.server_id
                    || proof.public_key != paired.pinned.key =>
            {
                Err(wrong_server(proof, &paired.server_id, &paired.pinned.name))
            }
            _ => Ok(()),
        };
        let (read, write, greeting, server) = greet(endpoint, identity, true, &check)?;
        let address = endpoint.address();
        let opening = if greeting.local {
            Opening::Local
        } else if let (Some(paired), Some(server), MacStatus::Paired) =
            (key, &server, greeting.status)
        {
            Opening::Prove {
                signature: paired.mac.sign(&keys::login_message(
                    &server.exporter,
                    &greeting.server_id,
                    &identity.mac_id,
                )),
            }
        } else {
            let message = match greeting.status {
                MacStatus::Waiting => {
                    text!(
                        "client-waiting-to-allow",
                        name = greeting.server_name.as_str()
                    )
                }
                MacStatus::Denied => text!(
                    "client-did-not-allow-this-mac",
                    name = greeting.server_name.as_str()
                ),
                MacStatus::Removed => {
                    text!(
                        "client-removed-this-mac",
                        name = greeting.server_name.as_str()
                    )
                }
                MacStatus::Other => {
                    text!("client-bad-answer", name = greeting.server_name.as_str())
                }
                // Unknown, or paired while this Mac has no key for the server.
                MacStatus::Unknown | MacStatus::Paired => {
                    return Err(Failure::NeedsPairing {
                        server_id: greeting.server_id,
                        server_name: greeting.server_name,
                        headless: greeting.headless,
                    });
                }
            };
            return Err(Failure::Refused {
                status: greeting.status,
                message,
                server_id: greeting.server_id,
                server_name: greeting.server_name,
                sent_nothing: false,
                refused_pin: None,
            });
        };
        admit(read, write, greeting, &opening, &address)
    }

    /// Pairs with the code that the server shows, with the new key `key`: CPace keyed by
    /// the code, with the TLS exporter as its session identifier (`docs/engine/server.md`,
    /// "Pairing"). `pins` gives the pinned key of a server ID: a server whose ID has a
    /// pinned key must show that key. Gives the link and the key of the server to pin.
    pub fn pair_with_code(
        endpoint: &Endpoint,
        identity: &Identity,
        key: &HybridKey,
        code: &str,
        pins: &dyn Fn(&str) -> Option<Pinned>,
    ) -> Result<(Link, Pinned), Failure> {
        let code: String = code.chars().filter(char::is_ascii_digit).collect();
        let address = endpoint.address();
        let check = pin_check(pins);
        let (mut read, mut write, greeting, server) = greet(endpoint, identity, true, &check)?;
        let Some(server) = server else {
            return Err(not_readwyn(&address));
        };
        let (state, ya) = pairing::start(
            &code,
            &greeting.server_id,
            &identity.mac_id,
            &server.exporter,
            Role::Initiator,
        );
        let opening = Opening::PairWithCode {
            message: hex::encode(ya),
        };
        let yb = match step(&mut read, &mut write, &opening)? {
            Admission::Cpace { message } => hex::decode(message).ok(),
            other => return Err(admission_failure(other, &greeting, &address)),
        };
        let shared = yb
            .and_then(|yb| pairing::finish(state, Role::Initiator, &yb).ok())
            .ok_or_else(|| not_readwyn(&address))?;
        let confirm = PairStep::Confirm {
            confirmation: hex::encode(shared.confirmation(Role::Initiator)),
        };
        let proven = match step(&mut read, &mut write, &confirm)? {
            Admission::Confirmed {
                confirmation,
                proof,
            } => {
                hex::decode(confirmation)
                    .is_ok_and(|tag| shared.verify_confirmation(Role::Responder, &tag))
                    && hex::decode(proof).is_ok_and(|proof| {
                        pairing::verify_server_key_proof(
                            &shared,
                            &server.exporter,
                            &greeting.server_id,
                            &server.proof.public_key,
                            &proof,
                        )
                    })
            }
            other => return Err(admission_failure(other, &greeting, &address)),
        };
        if !proven {
            // The other end knows no code of this pairing, or is not the server that
            // signed the TLS channel: this Mac sends it no key.
            return Err(Failure::Refused {
                status: MacStatus::Unknown,
                message: text!(
                    "client-code-not-right",
                    name = greeting.server_name.as_str()
                ),
                server_id: greeting.server_id,
                server_name: greeting.server_name,
                sent_nothing: false,
                refused_pin: None,
            });
        }
        let public_key = key.public();
        let keys = PairStep::Keys {
            proof: hex::encode(pairing::mac_key_proof(
                &shared,
                &server.exporter,
                &identity.mac_id,
                &public_key,
            )),
            signature: key.sign(&keys::login_message(
                &server.exporter,
                &greeting.server_id,
                &identity.mac_id,
            )),
            public_key,
        };
        let pinned = Pinned {
            key: server.proof.public_key.clone(),
            name: greeting.server_name.clone(),
        };
        let link = admit(read, write, greeting, &keys, &address)?;
        Ok((link, pinned))
    }

    /// Asks the owner of the server to allow this Mac with the new key `key`. The answer
    /// is [`Failure::Waiting`] with the pairing number if the request was made: the commit
    /// and reveal of `docs/engine/server.md` ("Pairing") gives the number. `pins` gives the
    /// pinned key of a server ID, as for [`Link::pair_with_code`].
    pub fn ask_to_pair(
        endpoint: &Endpoint,
        identity: &Identity,
        key: &HybridKey,
        pins: &dyn Fn(&str) -> Option<Pinned>,
    ) -> (Failure, Option<Asked>) {
        match Link::ask(endpoint, identity, key, pins) {
            Ok(asked) => asked,
            Err(failure) => (failure, None),
        }
    }

    fn ask(
        endpoint: &Endpoint,
        identity: &Identity,
        key: &HybridKey,
        pins: &dyn Fn(&str) -> Option<Pinned>,
    ) -> Result<(Failure, Option<Asked>), Failure> {
        let address = endpoint.address();
        let check = pin_check(pins);
        let (mut read, mut write, greeting, server) = greet(endpoint, identity, true, &check)?;
        let Some(server) = server else {
            return Err(not_readwyn(&address));
        };
        let opening = Opening::AskToPair {
            public_key: key.public(),
        };
        let commitment = match step(&mut read, &mut write, &opening)? {
            Admission::Commitment { commitment } => hex::decode(commitment).unwrap_or_default(),
            Admission::Welcome { .. } => {
                return Ok((
                    Failure::Refused {
                        status: MacStatus::Paired,
                        message: text!("client-mac-paired").into(),
                        server_id: greeting.server_id,
                        server_name: greeting.server_name,
                        sent_nothing: false,
                        refused_pin: None,
                    },
                    None,
                ));
            }
            other => return Err(admission_failure(other, &greeting, &address)),
        };
        let value = keys::random_bytes::<{ pairing::VALUE_LEN }>();
        let mine = PairStep::Value {
            value: hex::encode(value),
        };
        let theirs = match step(&mut read, &mut write, &mine)? {
            Admission::Reveal { value } => hex::decode(value).unwrap_or_default(),
            other => return Err(admission_failure(other, &greeting, &address)),
        };
        if !pairing::opens(&commitment, &server.exporter, &theirs) {
            return Err(not_readwyn(&address));
        }
        let number = pairing::pairing_number(&server.exporter, &theirs, &value);
        let (admission, _) = read_handshake_frame::<Admission>(&mut read).map_err(io_failure)?;
        let failure = admission_failure(admission, &greeting, &address);
        let asked = matches!(failure, Failure::Waiting { .. }).then(|| Asked {
            number,
            server_id: greeting.server_id.clone(),
            pinned: Pinned {
                key: server.proof.public_key.clone(),
                name: greeting.server_name.clone(),
            },
        });
        Ok((failure, asked))
    }

    /// What the server knows about this Mac, without logging in. `check` runs on the key
    /// of the server before this Mac sends [`Hello`] ([`pin_check`], [`only`]).
    pub fn status(
        endpoint: &Endpoint,
        identity: &Identity,
        check: KeyCheck,
    ) -> Result<Greeting, Failure> {
        greet(endpoint, identity, true, check).map(|(_, _, greeting, _)| greeting)
    }

    /// Sends one call and reads its answer, whose value stays JSON text ([`RawReply`]).
    pub fn call(&mut self, call: &Call, body: &[u8]) -> Result<(RawReply, Vec<u8>), CallError> {
        // A write that fails leaves the frame incomplete: the server reads whole frames
        // only.
        write_frame(&mut self.write, call, body).map_err(CallError::NotSent)?;
        read_frame(&mut self.read).map_err(CallError::NoAnswer)
    }

    /// Sends one call and reads its answer, as [`Link::call`], but an answer whose body
    /// is announced longer than `max_body` bytes fails with `InvalidData` before this Mac
    /// reads a byte of the body. The rest of that answer stays on the stream, so the
    /// connection must not be used again.
    pub fn call_within(
        &mut self,
        call: &Call,
        body: &[u8],
        max_body: u64,
    ) -> Result<(RawReply, Vec<u8>), CallError> {
        write_frame(&mut self.write, call, body).map_err(CallError::NotSent)?;
        read_frame_with_body_limit(&mut self.read, max_body).map_err(CallError::NoAnswer)
    }

    /// True if the server closed this idle connection (or sent something that no call
    /// asked for): a call on it would fail after it went out. The check reads nothing.
    pub fn closed(&self) -> bool {
        if !self.read.buffer().is_empty() {
            return true;
        }
        peek_closed(&self.read.get_ref().socket)
    }
}

/// How many connections a pool keeps open to one server at most: well under the
/// handshakes that a server lets one address have waiting (32,
/// `MAX_HANDSHAKES_PER_ADDRESS` of `ryn-server`). A call over the limit waits for a free
/// connection. A check of a stalled call and the check of the connection open one short
/// connection each outside that count (`docs/security.md`).
const MAX_CONNECTIONS: usize = 16;

/// Open connections to one server, for calls from several threads at once.
pub struct Pool {
    endpoint: Endpoint,
    identity: Identity,
    key: Option<PairedKey>,
    idle: Mutex<Vec<Link>>,
    welcome: Mutex<Option<Welcome>>,
    /// The calls that run now, each on its own connection: at most
    /// [`MAX_CONNECTIONS`].
    busy: Mutex<usize>,
    free: Condvar,
}

/// A call's right to a connection of a [`Pool`]; it frees it when dropped.
struct Slot<'a>(&'a Pool);

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        *self.0.busy.lock() -= 1;
        self.0.free.notify_one();
    }
}

impl Pool {
    pub fn new(endpoint: Endpoint, identity: Identity, key: Option<PairedKey>) -> Pool {
        Pool {
            endpoint,
            identity,
            key,
            idle: Mutex::new(Vec::new()),
            welcome: Mutex::new(None),
            busy: Mutex::new(0),
            free: Condvar::new(),
        }
    }

    /// Waits for a free connection.
    fn slot(&self) -> Slot<'_> {
        let mut busy = self.busy.lock();
        while *busy >= MAX_CONNECTIONS {
            self.free.wait(&mut busy);
        }
        *busy += 1;
        Slot(self)
    }

    pub fn with_link(
        endpoint: Endpoint,
        identity: Identity,
        key: Option<PairedKey>,
        link: Link,
    ) -> Pool {
        let pool = Pool::new(endpoint, identity, key);
        *pool.welcome.lock() = Some(link.welcome.clone());
        pool.idle.lock().push(link);
        pool
    }

    pub fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    /// The welcome of the last connection that opened.
    pub fn welcome(&self) -> Option<Welcome> {
        self.welcome.lock().clone()
    }

    /// Opens a new connection now.
    pub fn open(&self) -> Result<Link, Failure> {
        let link = Link::open(&self.endpoint, &self.identity, self.key.as_ref())?;
        *self.welcome.lock() = Some(link.welcome.clone());
        Ok(link)
    }

    /// Closes the idle connections.
    pub fn close(&self) {
        self.idle.lock().clear();
    }

    /// Sends a call on an idle connection, or a new one. Before a call, the pool drops an
    /// idle connection that the server closed. A call whose write failed goes again on a new
    /// connection. A call that went out on a connection is not sent again when no answer
    /// comes: it fails with a network error (`fault-network-lost`), because the server may
    /// have done it. After a network error of the server on a
    /// connection that the pool kept, the call goes again on a new connection, except a call
    /// with the mark [`ryn_api::ErrorMark::LibrariesClosed`]: it may have done a part of its
    /// work.
    pub fn call_raw(&self, call: &Call, body: &[u8]) -> ApiResult<(Box<RawValue>, Vec<u8>)> {
        self.call_raw_limited(call, body, None)
    }

    /// Sends a call as [`Pool::call_raw`], but an answer whose body is announced longer
    /// than `max_body` bytes fails before this Mac reads the body, and its connection
    /// closes (`docs/security.md`).
    pub fn call_raw_within(
        &self,
        call: &Call,
        body: &[u8],
        max_body: u64,
    ) -> ApiResult<(Box<RawValue>, Vec<u8>)> {
        self.call_raw_limited(call, body, Some(max_body))
    }

    /// Sends a call: with `max_body`, as [`Pool::call_raw_within`]; without it, with the
    /// body limit of the protocol, as [`Pool::call_raw`].
    fn call_raw_limited(
        &self,
        call: &Call,
        body: &[u8],
        max_body: Option<u64>,
    ) -> ApiResult<(Box<RawValue>, Vec<u8>)> {
        // At most MAX_CONNECTIONS calls at once, so at most as many connections: the
        // idle ones are those of calls that ended.
        let _slot = self.slot();
        // An idle connection that the server closed meanwhile goes before the call.
        let reused = loop {
            match self.idle.lock().pop() {
                Some(link) if link.closed() => continue,
                other => break other,
            }
        };
        let (mut link, mut fresh) = match reused {
            Some(link) => (link, false),
            None => (self.open().map_err(Failure::into_error)?, true),
        };
        loop {
            let answer = match max_body {
                Some(max) => link.call_within(call, body, max),
                None => link.call(call, body),
            };
            match answer {
                // The server stopped since this connection opened: it may run again. A call
                // that ran until the server gave up the libraries may have done a part of
                // its work: it goes no second time (`docs/engine/server.md`, "The drain").
                Ok((RawReply::Err(error), _))
                    if error.kind == ErrorKind::Network
                        && error.mark != Some(ryn_api::ErrorMark::LibrariesClosed)
                        && !fresh =>
                {
                    link = self.open().map_err(Failure::into_error)?;
                    fresh = true;
                }
                Ok((reply, out)) => {
                    let result = match reply {
                        RawReply::Ok(value) => Ok((value, out)),
                        RawReply::Err(mut error) => {
                            error.message = ryn_api::system::of_this_device(error.message);
                            Err(error)
                        }
                    };
                    let ends = matches!(&result, Err(e)
                        if e.kind == ErrorKind::NotConnected || e.kind == ErrorKind::Network);
                    if !ends {
                        self.idle.lock().push(link);
                    }
                    return result;
                }
                // A call that went out goes no second time: the server may have done it
                // (a highlight, a status), and only its answer was lost. A call that did
                // not go out whole goes on a new connection.
                Err(CallError::NotSent(_)) if !fresh => {
                    link = self.open().map_err(Failure::into_error)?;
                    fresh = true;
                }
                Err(error) => {
                    let error = error.io();
                    if error.kind() == io::ErrorKind::TimedOut {
                        // The other idle connections go to the same Mac: each would
                        // wait for the check again.
                        self.close();
                    }
                    // The server closes the connections of a Mac that it removed, or when
                    // Readwyn server turns off (`docs/engine/server.md`, "Pairing"). A reused
                    // connection that it closed just before the call ends without an
                    // answer. The call does not go again, but a new handshake tells this
                    // Mac whether the server still lets it in.
                    let closed = matches!(
                        error.kind(),
                        io::ErrorKind::UnexpectedEof
                            | io::ErrorKind::ConnectionReset
                            | io::ErrorKind::ConnectionAborted
                            | io::ErrorKind::BrokenPipe
                    );
                    if closed && !fresh {
                        match self.open() {
                            Ok(link) => self.idle.lock().push(link),
                            Err(failure @ Failure::Unreachable(_)) => drop(failure),
                            Err(refused) => return Err(refused.into_error()),
                        }
                    }
                    // The words of the system ("Connection reset by peer") do not tell the
                    // user more than the message of the fault (`docs/storage.md`).
                    return Err(Fault::NetworkLost.error());
                }
            }
        }
    }

    /// Sends a call whose answer is a value without a body: an answer that announces a
    /// body fails before this Mac reads it (`docs/security.md`).
    pub fn call<T: DeserializeOwned>(&self, call: Call) -> ApiResult<T> {
        let (value, _) = self.call_raw_within(&call, &[], 0)?;
        self.read_answer(value.get())
    }

    /// The value of an answer whose JSON is `json`. An answer that this version cannot read
    /// gives [`Pool::bad_answer`].
    pub fn read_answer<T: DeserializeOwned>(&self, json: &str) -> ApiResult<T> {
        serde_json::from_str(json).map_err(|error| self.bad_answer(&error))
    }

    /// The error of an answer of the server that this version cannot read, for example an
    /// answer of a newer version. The user reads the name of the server; the words of the
    /// parser (`error`) go to the log of the app (`docs/build-and-test.md`, "The log of the
    /// app").
    pub fn bad_answer(&self, error: &dyn std::fmt::Display) -> ApiError {
        let name = self
            .welcome()
            .map(|welcome| welcome.server_name)
            .unwrap_or_else(|| self.endpoint.address());
        // Not UI text: the log, for developers.
        log::warn!("an answer of {name} did not read: {error}");
        ApiError::other(text!("client-bad-answer", name = name.as_str()))
    }
}

#[cfg(test)]
#[path = "conn_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "conn_server_id_check_tests.rs"]
mod conn_server_id_check_tests;

#[cfg(test)]
#[path = "conn_socket_peer_and_body_limit_tests.rs"]
mod conn_socket_peer_and_body_limit_tests;

#[cfg(test)]
#[path = "conn_stall_check_needs_the_pinned_key_tests.rs"]
mod conn_stall_check_needs_the_pinned_key_tests;

/// The fake servers of the unit tests: TLS and a `ServerProof` with one key.
#[cfg(test)]
#[path = "conn_fake_tests.rs"]
pub(crate) mod fake;

#[cfg(test)]
#[path = "conn_texts_of_the_server_tests.rs"]
mod conn_texts_of_the_server_tests;
