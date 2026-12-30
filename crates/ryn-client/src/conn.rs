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

#[cfg(not(test))]
const STALL: Duration = Duration::from_secs(4);
#[cfg(test)]
const STALL: Duration = Duration::from_millis(300);

#[cfg(not(test))]
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
#[cfg(test)]
const PROBE_TIMEOUT: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Endpoint {
    Socket(PathBuf),
    Tcp(String),
}

impl Endpoint {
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

    pub fn address(&self) -> String {
        match self {
            Endpoint::Socket(path) => path.display().to_string(),
            Endpoint::Tcp(address) => address.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub mac_id: String,
    pub mac_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Welcome {
    pub server_id: String,
    pub server_name: String,
    pub level: Level,
    pub server_version: String,
    pub server_platform: String,
    pub server_build: String,
    pub headless: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Unreachable(String),
    /// The background server of this computer. The words of the system are only for the log.
    ServerStopped {
        socket: PathBuf,
        words: String,
    },
    Refused {
        status: MacStatus,
        message: String,
        server_id: String,
        server_name: String,
        headless: bool,
        sent_nothing: bool,
        refused_pin: Option<String>,
    },
    Waiting {
        server_id: String,
        server_name: String,
    },
    NeedsPairing {
        server_id: String,
        server_name: String,
        headless: bool,
    },
}

impl Failure {
    pub fn not_admitted(greeting: Greeting) -> Failure {
        let name = greeting.server_name.as_str();
        let message = match greeting.status {
            MacStatus::Waiting => text!("client-waiting-to-allow", name = name),
            MacStatus::Denied => text!("client-did-not-allow-this-mac", name = name),
            MacStatus::Removed => text!("client-removed-this-mac", name = name),
            MacStatus::Other => text!("client-bad-answer", name = name),
            MacStatus::Unknown | MacStatus::Paired => {
                return Failure::NeedsPairing {
                    server_id: greeting.server_id,
                    server_name: greeting.server_name,
                    headless: greeting.headless,
                };
            }
        };
        Failure::Refused {
            status: greeting.status,
            message,
            server_id: greeting.server_id,
            server_name: greeting.server_name,
            headless: greeting.headless,
            sent_nothing: false,
            refused_pin: None,
        }
    }

    pub fn into_error(self) -> ApiError {
        match self {
            Failure::Unreachable(message) => ApiError::new(ErrorKind::Network, message),
            Failure::ServerStopped { socket, words } => {
                log::warn!("no server at {}: {words}", socket.display());
                ApiError::new(ErrorKind::Network, text!("client-server-stopped"))
            }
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
    NotSent(io::Error),
    /// The server may have done the call.
    NoAnswer(io::Error),
}

impl CallError {
    fn io(&self) -> &io::Error {
        match self {
            CallError::NotSent(error) | CallError::NoAnswer(error) => error,
        }
    }
}

/// The only value of a call that has no JSON form is a path that is not UTF-8. No byte went out.
fn is_no_json(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|error| error.is::<serde_json::Error>())
}

type Writer = BufWriter<Box<dyn Write + Send>>;

pub struct Link {
    read: Reader,
    write: Writer,
    pub welcome: Welcome,
}

/// A Mac that sleeps or leaves the network sends no reset: without the check, a read can wait for
/// minutes.
/// The check cannot tell that an open connection died while the other Mac still takes new ones: the
/// system notices it with `ryn_protocol::local::keep_alive`.
struct Watched {
    stream: TcpStream,
    address: String,
    /// The check must see the same ID and key again: another device at the address must not hold
    /// the call open.
    proven: Arc<OnceLock<(String, PublicKey)>>,
}

impl Watched {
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

trait Duplex: Read + Write + Send {}

impl<T: Read + Write + Send> Duplex for T {}

type Tls = tls::Half<rustls::ClientConnection, Box<dyn Duplex>>;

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

/// The `bool` is true if the signatures of the proof are correct for the key of the TLS handshake.
pub type KeyCheck<'a> = &'a dyn Fn(&ServerProof, bool) -> Result<(), Failure>;

#[derive(Debug, Clone)]
pub struct ServerKey {
    pub exporter: tls::Exporter,
    pub proof: ServerProof,
}

fn not_the_paired_server(name: &str) -> String {
    text!("client-not-the-paired", name = name)
}

fn wrong_server(proof: &ServerProof, pinned_id: &str, name: &str) -> Failure {
    Failure::Refused {
        status: MacStatus::Denied,
        message: not_the_paired_server(name),
        server_id: proof.server_id.clone(),
        server_name: name.to_owned(),
        headless: false,
        sent_nothing: true,
        refused_pin: Some(pinned_id.to_owned()),
    }
}

fn unreachable(address: &str) -> Failure {
    Failure::Unreachable(text!("client-cant-reach-address", address = address))
}

fn portal() -> Failure {
    Failure::Unreachable(Fault::NetworkPortal.message())
}

fn not_readwyn(address: &str) -> Failure {
    Failure::Unreachable(text!("client-not-readwyn", address = address))
}

fn tcp(address: &str, watch: bool) -> Result<(TcpStream, SocketHandle), Failure> {
    let addrs: Vec<_> = address
        .to_socket_addrs()
        .map_err(|_| unreachable(address))?
        .collect();
    let (connect, stall) = if watch {
        (CONNECT_TIMEOUT, STALL)
    } else {
        (PROBE_TIMEOUT, PROBE_TIMEOUT)
    };
    for addr in addrs {
        if let Ok(stream) = TcpStream::connect_timeout(&addr, connect) {
            let _ = stream.set_nodelay(true);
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

fn streams(
    endpoint: &Endpoint,
    watch: bool,
    check: KeyCheck,
) -> Result<(Reader, Writer, Option<ServerKey>), Failure> {
    match endpoint {
        Endpoint::Socket(path) => {
            let stopped = |error: io::Error| Failure::ServerStopped {
                socket: path.clone(),
                // Not UI text: the words of the system, for the log.
                words: error.to_string(),
            };
            let stream = UnixStream::connect(path).map_err(stopped)?;
            if !ryn_protocol::local::peer_is_this_user(&stream) {
                log::warn!("the server at {} is of another user", path.display());
                return Err(Failure::Unreachable(
                    text!("client-socket-of-another-user").to_owned(),
                ));
            }
            let clone = || stream.try_clone().map_err(stopped);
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

fn not_tls(error: &io::Error) -> bool {
    error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<rustls::Error>())
        .is_some_and(|inner| matches!(inner, rustls::Error::InvalidMessage(_)))
}

fn io_failure(_: io::Error) -> Failure {
    Failure::Unreachable(Fault::NetworkLost.message())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pinned {
    pub key: PublicKey,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct PairedKey {
    pub server_id: String,
    pub mac: HybridKey,
    pub pinned: Pinned,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub number: String,
    pub server_id: String,
    pub pinned: Pinned,
}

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
                headless: false,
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
    let (mut greeting, _) = read_handshake_frame::<Greeting>(&mut read).map_err(io_failure)?;
    // The server of this computer hides its ID from a program whose user it cannot check.
    if greeting.server_id.is_empty() && matches!(endpoint, Endpoint::Socket(_)) {
        return Err(Failure::Refused {
            status: greeting.status,
            message: text!("client-user-not-recognized").to_owned(),
            server_id: String::new(),
            server_name: String::new(),
            headless: greeting.headless,
            sent_nothing: false,
            refused_pin: None,
        });
    }
    greeting.server_name = ryn_parse::clean::clean_value(&greeting.server_name)
        .unwrap_or_else(|| greeting.server_id.clone());
    let same_id = key
        .as_ref()
        .is_none_or(|key| key.proof.server_id == greeting.server_id);
    // `local` lets a Mac in without a key: a server sends it only on its Unix socket.
    let local_over_tcp = greeting.local && matches!(endpoint, Endpoint::Tcp(_));
    if !plain_server_id(&greeting.server_id) || !same_id || local_over_tcp {
        return Err(not_readwyn(&endpoint.address()));
    }
    Ok((read, write, greeting, key))
}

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
            message: ryn_api::system::of_this_device(ryn_parse::clean::clean_text(&message)),
            server_id: greeting.server_id.clone(),
            server_name: greeting.server_name.clone(),
            headless: greeting.headless,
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
    match step(&mut read, &mut write, opening)? {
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
    // A server that refuses the `Hello` closes at once: the write can fail while the refusal waits.
    let _ = write_frame(write, frame, &[]);
    read_handshake_frame::<Admission>(read)
        .map(|(admission, _)| admission)
        .map_err(io_failure)
}

impl Link {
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
            return Err(Failure::not_admitted(greeting));
        };
        let greeted = greeting.clone();
        admit(read, write, greeting, &opening, &address).map_err(|failure| match failure {
            Failure::Refused {
                status: status @ (MacStatus::Waiting | MacStatus::Denied),
                ..
            } => Failure::not_admitted(Greeting { status, ..greeted }),
            other => other,
        })
    }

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
            return Err(Failure::Refused {
                status: MacStatus::Unknown,
                message: text!(
                    "client-code-not-right",
                    name = greeting.server_name.as_str()
                ),
                server_id: greeting.server_id,
                server_name: greeting.server_name,
                headless: greeting.headless,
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
                        headless: greeting.headless,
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

    pub fn status(
        endpoint: &Endpoint,
        identity: &Identity,
        check: KeyCheck,
    ) -> Result<Greeting, Failure> {
        greet(endpoint, identity, true, check).map(|(_, _, greeting, _)| greeting)
    }

    pub fn call(&mut self, call: &Call, body: &[u8]) -> Result<(RawReply, Vec<u8>), CallError> {
        write_frame(&mut self.write, call, body).map_err(CallError::NotSent)?;
        read_frame(&mut self.read).map_err(CallError::NoAnswer)
    }

    /// After a body over the limit, do not use the connection again: the rest of the answer is
    /// still on the stream.
    pub fn call_within(
        &mut self,
        call: &Call,
        body: &[u8],
        max_body: u64,
    ) -> Result<(RawReply, Vec<u8>), CallError> {
        write_frame(&mut self.write, call, body).map_err(CallError::NotSent)?;
        read_frame_with_body_limit(&mut self.read, max_body).map_err(CallError::NoAnswer)
    }

    pub fn closed(&self) -> bool {
        if !self.read.buffer().is_empty() {
            return true;
        }
        peek_closed(&self.read.get_ref().socket)
    }
}

/// The most open connections to one server: well under the 32 waiting handshakes that it lets one
/// address have (`MAX_HANDSHAKES_PER_ADDRESS`).
const MAX_CONNECTIONS: usize = 16;

pub struct Pool {
    endpoint: Endpoint,
    identity: Identity,
    key: Option<PairedKey>,
    idle: Mutex<Vec<Link>>,
    welcome: Mutex<Option<Welcome>>,
    busy: Mutex<usize>,
    free: Condvar,
}

/// `rustls` gives `InvalidData` too, for a record that the network damaged.
fn breaks_the_protocol(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::InvalidData
        && !error.get_ref().is_some_and(|e| e.is::<rustls::Error>())
}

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

    pub fn welcome(&self) -> Option<Welcome> {
        self.welcome.lock().clone()
    }

    pub fn open(&self) -> Result<Link, Failure> {
        let link = Link::open(&self.endpoint, &self.identity, self.key.as_ref())?;
        *self.welcome.lock() = Some(link.welcome.clone());
        Ok(link)
    }

    pub fn close(&self) {
        self.idle.lock().clear();
    }

    pub fn call_raw(&self, call: &Call, body: &[u8]) -> ApiResult<(Box<RawValue>, Vec<u8>)> {
        self.call_raw_limited(call, body, None)
    }

    pub fn call_raw_within(
        &self,
        call: &Call,
        body: &[u8],
        max_body: u64,
    ) -> ApiResult<(Box<RawValue>, Vec<u8>)> {
        self.call_raw_limited(call, body, Some(max_body))
    }

    fn call_raw_limited(
        &self,
        call: &Call,
        body: &[u8],
        max_body: Option<u64>,
    ) -> ApiResult<(Box<RawValue>, Vec<u8>)> {
        let _slot = self.slot();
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
                Err(CallError::NotSent(error)) if is_no_json(&error) => {
                    self.idle.lock().push(link);
                    return Err(ApiError::invalid(text!("client-name-not-readable")));
                }
                Err(CallError::NotSent(_)) if !fresh => {
                    link = self.open().map_err(Failure::into_error)?;
                    fresh = true;
                }
                Err(error) => {
                    let error = error.io();
                    if breaks_the_protocol(error) {
                        return Err(self.bad_answer(error));
                    }
                    if error.kind() == io::ErrorKind::TimedOut {
                        // The other idle connections go to the same Mac: each would wait for the
                        // check again.
                        self.close();
                    }
                    // The server closes the connections of a Mac that it removed. Only a new
                    // handshake tells if it still lets this Mac in.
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
                            Err(Failure::Unreachable(_) | Failure::ServerStopped { .. }) => {}
                            Err(refused) => return Err(refused.into_error()),
                        }
                    }
                    return Err(Fault::NetworkLost.error());
                }
            }
        }
    }

    pub fn call<T: DeserializeOwned>(&self, call: Call) -> ApiResult<T> {
        let (value, _) = self.call_raw_within(&call, &[], 0)?;
        self.read_answer(value.get())
    }

    pub fn read_answer<T: DeserializeOwned>(&self, json: &str) -> ApiResult<T> {
        serde_json::from_str(json).map_err(|error| self.bad_answer(&error))
    }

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

#[cfg(test)]
#[path = "conn_fake_tests.rs"]
pub(crate) mod fake;

#[cfg(test)]
#[path = "conn_texts_of_the_server_tests.rs"]
mod conn_texts_of_the_server_tests;
