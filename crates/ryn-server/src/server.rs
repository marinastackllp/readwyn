//! The server of this Mac: the business logic behind the protocol.
//!
//! The server listens on two places:
//!
//! - A Unix socket in the app folder, for the app of the same macOS user on the same Mac.
//!   The server checks the user of the other end; that app needs no pairing and is always
//!   an Admin. Other macOS users cannot use it.
//! - A TCP port, by default on 127.0.0.1 only. Every connection through the port runs
//!   inside TLS 1.3 (`ryn_protocol::tls`) and must pair, also from the same Mac.
//!
//! One process at a time holds the libraries: the app, the background server, or the
//! command host of `readwyn-cli`. The file lock `server.lock` in the app folder decides
//! which.

use ryn_text::text;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use parking_lot::{Mutex, RwLock};
use ryn_api::calls::*;
use ryn_api::{
    ApiError, ApiResult, Backend, ConnectedMacs, CoverSource, ErrorKind, Level, ListenAddress,
    PairingCode, ServerStatus, SpineSource, SyncDirection, Timestamp,
};
use ryn_core::Core;
use ryn_protocol::cpace::Role;
use ryn_protocol::keys::{self, HybridKey, PublicKey};
use ryn_protocol::local::{UnixListener, UnixStream};
use ryn_protocol::tls::{self, Exporter};
use ryn_protocol::wire::{
    Admission, Call, CallHead, Greeting, Hello, MacStatus, Opening, PROTOCOL, PairStep, RawReply,
    Reply, Standing, read_call_head, read_handshake_frame, write_frame, write_frame_from,
};
use ryn_store::Clock;
use serde::Serialize;

use crate::config::{self, ServerConfig};
use crate::limits::{Deadline, Gate, Ticket, Timeout, WriteStall};
use crate::macs::{Asked, Macs, PairError};
use crate::opds::apps::ReaderAppStore;
use crate::pairing;

/// The Unix socket of the server of this Mac: `server.sock` in the app folder. A socket
/// path must be shorter than 104 bytes. A path of 100 bytes or more goes to the folder of
/// the user ([`user_socket_folder`]) as `readwyn-<16 hex>.sock`: the first 16 hex digits
/// of the SHA-256 of the path of the app folder ([`socket_path_in`]). In the App Sandbox,
/// it is in the container of the app instead. No other user can write
/// into either folder, so no other user can make a socket at the path first. The socket
/// is readable by its user only (the mode `0600`), and the server checks the user of each
/// connection. The client computes the path with this function too, so it finds the
/// socket at the same place.
pub fn socket_path(app_support: &Path) -> PathBuf {
    let container = std::env::var_os("APP_SANDBOX_CONTAINER_ID")
        .and(std::env::var_os("HOME"))
        .map(PathBuf::from);
    socket_path_in(app_support, container.as_deref(), &user_socket_folder())
}

/// [`socket_path`] with the container of a sandboxed app (its home folder), if any, and
/// the folder of the user for a long app folder outside the sandbox.
pub fn socket_path_in(app_support: &Path, container: Option<&Path>, user: &Path) -> PathBuf {
    let path = app_support.join("server.sock");
    if path.as_os_str().len() < 100 {
        return path;
    }
    let hash = ryn_hash::sha256_hex(app_support.as_os_str().as_encoded_bytes());
    let name = format!("readwyn-{}.sock", &hash[..16]);
    match container {
        Some(home) => home.join(name),
        None => user.join(name),
    }
}

/// The folder of the user for the socket of a long app folder. macOS: the temporary
/// folder of the user (`confstr(_CS_DARWIN_USER_TEMP_DIR)`). Linux: `$XDG_RUNTIME_DIR`.
/// Either only if it belongs to the user and has the mode `0700`. Else
/// `/tmp/readwyn-<uid>`, which the server makes with the mode `0700`
/// ([`prepare_socket_folder`]).
/// On Windows: a folder in the temporary folder of the user. The server gives it an ACL
/// for its owner only ([`prepare_socket_folder`]).
#[cfg(windows)]
pub fn user_socket_folder() -> PathBuf {
    std::env::temp_dir().join("readwyn-sockets")
}

/// On Windows, the server gives the folder of the socket an ACL for its owner only, and
/// checks that this user owns it (`ryn_protocol::local::prepare_private_folder`).
#[cfg(windows)]
pub(crate) fn prepare_socket_folder(folder: &Path) -> Result<(), String> {
    ryn_protocol::local::prepare_private_folder(folder)
}

#[cfg(unix)]
pub fn user_socket_folder() -> PathBuf {
    // SAFETY: geteuid has no preconditions and cannot fail.
    let uid = unsafe { libc::geteuid() };
    choose_user_folder(system_user_folder().as_deref(), uid)
}

#[cfg(target_os = "macos")]
fn system_user_folder() -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let mut buffer = vec![0u8; libc::PATH_MAX as usize];
    // SAFETY: confstr writes at most `buffer.len()` bytes, with the final NUL, and
    // returns the length that the whole value needs.
    let needed = unsafe {
        libc::confstr(
            libc::_CS_DARWIN_USER_TEMP_DIR,
            buffer.as_mut_ptr().cast(),
            buffer.len(),
        )
    };
    if needed == 0 || needed > buffer.len() {
        return None;
    }
    let value = &buffer[..needed - 1];
    Some(PathBuf::from(std::ffi::OsStr::from_bytes(value)))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn system_user_folder() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)
}

/// `candidate` if it is a folder of user `uid` with the mode `0700`, and the socket path
/// in it stays short. Else the private folder `/tmp/readwyn-<uid>`.
#[cfg(unix)]
fn choose_user_folder(candidate: Option<&Path>, uid: u32) -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    let private = |folder: &Path| {
        folder.is_absolute()
            && folder
                .join("readwyn-0123456789abcdef.sock")
                .as_os_str()
                .len()
                < 100
            && fs::metadata(folder).is_ok_and(|meta| {
                meta.is_dir() && meta.uid() == uid && meta.mode() & 0o7777 == 0o700
            })
    };
    match candidate {
        Some(folder) if private(folder) => folder.to_owned(),
        _ => PathBuf::from(format!("/tmp/readwyn-{uid}")),
    }
}

/// Makes the folder of the socket with the mode `0700` if it does not exist, and checks
/// that it is a folder (not a link) of this user with the mode `0700`. The error tells
/// why the server does not start the socket: another user can have made the folder. The
/// server logs `Readwyn server does not start its Unix socket: <reason>`, and its TCP port
/// starts as usual.
#[cfg(unix)]
pub(crate) fn prepare_socket_folder(folder: &Path) -> Result<(), String> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    let made = fs::DirBuilder::new().mode(0o700).create(folder);
    if let Err(error) = &made
        && error.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(format!("{}: {error}", folder.display()));
    }
    let meta = fs::symlink_metadata(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    // SAFETY: geteuid has no preconditions and cannot fail.
    let uid = unsafe { libc::geteuid() };
    if !meta.is_dir() {
        // Not UI text: an error of the check of the socket folder, for developers.
        return Err(format!("{} is not a folder", folder.display()));
    }
    if meta.uid() != uid {
        return Err(format!(
            // Not UI text: the same error.
            "{} belongs to the user {}, not to this user ({uid})",
            folder.display(),
            meta.uid()
        ));
    }
    if meta.mode() & 0o7777 != 0o700 {
        return Err(format!(
            // Not UI text: the same error.
            "{} has the mode {:o}, not 700",
            folder.display(),
            meta.mode() & 0o7777
        ));
    }
    Ok(())
}

pub fn lock_path(app_support: &Path) -> PathBuf {
    app_support.join("server.lock")
}

/// The exclusive lock of the libraries of this Mac (`server.lock`, [`lock_path`]). It holds
/// while the value lives. One process holds the libraries of a user: the process that holds
/// this lock.
#[derive(Debug)]
pub struct LibraryLock {
    _file: File,
}

impl LibraryLock {
    pub fn try_take(app_support: &Path) -> ApiResult<Option<LibraryLock>> {
        fs::create_dir_all(app_support).map_err(|e| ryn_api::fault::io_error(app_support, &e))?;
        let path = lock_path(app_support);
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| ryn_api::fault::io_error(&path, &e))?;
        // An exclusive lock without a wait: `flock` on macOS and Linux, `LockFileEx` on
        // Windows.
        Ok(file
            .try_lock()
            .is_ok()
            .then_some(LibraryLock { _file: file }))
    }
}

/// The name of the secret that holds the private key of the server: the Keychain on macOS,
/// the Secret Service on a Linux desktop, or `secrets.json` of the headless server. It
/// holds the private key of the server as `{"type", "ed25519", "mldsa65"}`: the seed of
/// each part in hexadecimal, 32 bytes each.
pub const SERVER_KEY_SECRET: &str = "server-identity";

/// The key of the server: from the secrets of the core, or a new key that the server
/// stores there at its first start. If the secrets cannot be read (for example, a `HOME`
/// without a keychain), the server makes a key for this run only, and says why on
/// stderr: the paired Macs then refuse it ("This is not the … that this Mac paired
/// with.").
///
/// A stored key that does not parse (a newer version stored it, or it is damaged) stays as
/// it is: the server stores no new key over it. It makes a key for this run only, and
/// gives the message `server-key-unreadable`: no device connects over the network or pairs
/// while the key does not read. Settings shows the message under the switch of Readwyn
/// server (`ServerStatus::listen_error`), with "Reset…" (`ServerStatus::damaged`,
/// [`Server::reset_damaged_file`]).
fn server_key(core: &Core) -> (HybridKey, Option<String>) {
    let secrets = core.secrets();
    let stored = match secrets.get(SERVER_KEY_SECRET) {
        Ok(Some(text)) => text,
        Ok(None) => {
            let key = HybridKey::generate();
            // A locked keyring can hide the stored key from the read: the store of the new
            // key then finds the stored one, and the server uses that.
            match secrets.set_if_none(SERVER_KEY_SECRET, &key.secret()) {
                Ok(text) => text,
                Err(error) => {
                    eprintln!(
                        "readwyn: the key of the server cannot be stored ({error}); a key for this run"
                    );
                    return (key, None);
                }
            }
        }
        Err(error) => {
            eprintln!(
                "readwyn: the key of the server cannot be read ({error}); a key for this run"
            );
            return (HybridKey::generate(), None);
        }
    };
    match HybridKey::from_secret(&stored) {
        Some(key) => (key, None),
        None => (
            HybridKey::generate(),
            Some(text!("server-key-unreadable").to_owned()),
        ),
    }
}

/// The read side and the write side of a connection as one stream, for TLS.
struct Duplex<R, W> {
    read: R,
    write: W,
}

impl<R: Read, W> Read for Duplex<R, W> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.read.read(buf)
    }
}

impl<R, W: Write> Write for Duplex<R, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.write.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.write.flush()
    }
}

/// What the setting "Readwyn server" does in the app.
type EnableHook = Box<dyn Fn(bool) -> ApiResult<()> + Send + Sync>;

/// A connection must finish its handshake (the [`Hello`] and the [`Opening`]) within
/// this time, counted from its start.
pub const HANDSHAKE_DEADLINE: std::time::Duration = std::time::Duration::from_secs(10);

/// The TCP connections that wait for their handshake, at most. A new connection to a
/// full gate closes the oldest waiting connection of the address with the most waiting
/// connections (`crate::limits::Gate`).
pub const MAX_HANDSHAKES: usize = 64;

/// The TCP connections of one address that wait for their handshake, at most. A new
/// connection of an address at the limit closes the oldest of that address, so one
/// device that opens connection after connection closes only its own. The client opens
/// at most 8 connections at once for the thumbnails (`PARALLEL` of
/// `crates/ryn-client/src/files.rs`), and a few more for other calls and the check of
/// the connection: the limit is 4 times that, so the bursts of a paired Mac never reach
/// it.
pub const MAX_HANDSHAKES_PER_ADDRESS: usize = 32;

/// The longest name of a device that pairs (`Hello::mac_name`), in bytes. A request to
/// pair shows the name in the notification of the owner and in Settings, and a pairing
/// stores it in `macs.json`; a peer that has not signed in chooses it. A name of a Mac
/// (`ComputerName`) or of a Linux host has a few dozen characters: the limit leaves room
/// for a long name in any script. A longer name is refused when the device asks to
/// pair or pairs with a code.
pub const MAX_MAC_NAME: usize = 1 << 10;

/// The TCP connections of one paired Mac after its handshake, at most. A new connection
/// of a Mac at the limit closes the oldest connection of that Mac, so one Mac cannot
/// make the server keep a thread and the buffers of a call for any number of
/// connections. The client runs at most 16 calls at once (`MAX_CONNECTIONS` of
/// `crates/ryn-client/src/conn.rs`) and keeps a connection for each, and opens one or
/// two short connections for its checks: the limit is twice that, so a paired Mac never
/// reaches it.
pub const MAX_CONNECTIONS_PER_MAC: usize = 32;

/// The free space that an upload of a paired Mac leaves on the volume of the caches, at
/// least, in percent of the size of the volume. An upload that leaves less is refused.
pub const UPLOAD_RESERVE_PERCENT: u64 = 5;

/// The upload folders (`PutFile` `dir`) of each paired Mac that the server remembers as
/// removed with the last connection of the Mac or with a new pairing of its ID, newest
/// last. The server keeps them while its process runs. A `PutFile` into such a
/// folder, and a call that names a file in one, gets [`interrupted_upload`]. The client
/// names each folder upload with a new UUID, and adds each book in a folder of its own:
/// 10,000 folders are more than one interrupted "Add books" of a large library leaves.
pub const MAX_REMOVED_UPLOADS: usize = 10_000;

/// The upload folders that one paired Mac can have at one time. `PutFile` without a
/// `dir`, or with a new `dir`, makes a folder; a call that uses the folder once, the end
/// of an import, and the last connection of the Mac remove it. A `PutFile` that would
/// make one more folder is refused. Each folder with a small file takes about 8 KB of
/// blocks, so a Mac that uploads one byte at a time cannot fill the disk with folders.
/// The same figure as [`MAX_REMOVED_UPLOADS`]: "Add books" of 10,000 books from another
/// Mac uploads each book in a folder of its own before it adds them.
pub const MAX_UPLOAD_FOLDERS: usize = 10_000;

/// The longest name of an upload (`PutFile` `name`), in bytes, and the longest part of
/// it between two slashes. A name of a book, or a path in a calibre library or in the
/// copy of a device, has a few parts of some dozen bytes. The upload folder of the Mac
/// and the parts must stay within the longest path of the system (`PATH_MAX`, 4,096
/// bytes on Linux), and a part within the longest file name (255 bytes).
pub const MAX_UPLOAD_NAME: usize = 1024;
/// See [`MAX_UPLOAD_NAME`].
pub const MAX_UPLOAD_NAME_PART: usize = 255;

/// The time that a write of the answers to another device may wait for the device to
/// read. A device that stops reading its answers, while it sends more calls, ends its
/// connection after this time, so the thread and the buffers of the connection do not
/// wait for ever. The same figure as the wait of the catalogue
/// (`crate::opds::WRITE_TIMEOUT`): a device that reads keeps up within it.
pub const SESSION_WRITE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

/// The name of an upload as an error shows it: under the clean text rule, and at most 100
/// characters, with "…" after a longer name.
fn shown_upload_name(name: &str) -> String {
    const SHOWN: usize = 100;
    let clean = ryn_parse::clean::clean_text(name);
    if clean.chars().count() <= SHOWN {
        return clean;
    }
    let mut short: String = clean.chars().take(SHOWN).collect();
    short.push('\u{2026}');
    short
}

/// The error of a call on an upload folder that the server removed when the last
/// connection of the Mac closed, or when the Mac ID paired again: the upload is not
/// whole.
pub fn interrupted_upload() -> &'static str {
    text!("server-upload-interrupted")
}

pub use ryn_api::volume::VolumeSpace;

/// Where the server reads the space of the volume of a folder ([`volume_space`]; a test
/// gives its own).
type SpaceSource = Box<dyn Fn(&Path) -> std::io::Result<VolumeSpace> + Send + Sync>;

/// The space of the volume of `path` (`GetDiskFreeSpaceExW`), or of the nearest folder above
/// it that exists.
#[cfg(windows)]
pub fn volume_space(path: &Path) -> std::io::Result<VolumeSpace> {
    let path = path
        .ancestors()
        .find(|folder| folder.exists())
        .unwrap_or(path);
    let space = ryn_device::facts::space(path).ok_or_else(std::io::Error::last_os_error)?;
    Ok(VolumeSpace {
        free: space.free,
        total: space.total,
    })
}

/// The space of the volume of `path` (`statvfs`), or of the nearest folder above it that
/// exists.
#[cfg(unix)]
pub use ryn_api::volume::space as volume_space;

/// The body of one call: the next `len` bytes of the connection, which the call reads as
/// it needs them (`PutFile` writes them into its file). A connection that ends before the
/// last byte is an error ([`std::io::ErrorKind::UnexpectedEof`]), not the end of the body.
struct Body<R: Read> {
    rest: std::io::Take<R>,
}

impl<R: Read> Body<R> {
    fn new(read: R, len: u64) -> Self {
        Body {
            rest: read.take(len),
        }
    }

    fn drain(&mut self) -> std::io::Result<()> {
        std::io::copy(self, &mut std::io::sink()).map(|_| ())
    }
}

impl<R: Read> Read for Body<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() || self.rest.limit() == 0 {
            return Ok(0);
        }
        match self.rest.read(buf)? {
            0 => Err(std::io::ErrorKind::UnexpectedEof.into()),
            n => Ok(n),
        }
    }
}

/// A writer whose own `flush` does nothing: `write_frame` flushes after each frame, and
/// the session decides when its answers go out (`Server::serve_session`).
struct Held<'a, W: Write>(&'a mut W);

impl<W: Write> Write for Held<'_, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Peer {
    /// The Unix socket. The flag says if the other end is the same macOS user.
    Local {
        same_user: bool,
    },
    Network(SocketAddr),
}

/// One open connection after the handshake.
#[derive(Debug, Clone)]
struct Session {
    /// The paired Mac, or `None` for the local app.
    mac: Option<String>,
    /// The public key with which the paired Mac signed in. If the Mac ID pairs again with
    /// another key, the calls of this connection end: a connection never takes the level
    /// or the state of a newer pairing.
    key: Option<PublicKey>,
}

/// The signed-in TCP connections of each paired Mac, oldest first, with a handle that
/// closes each.
#[derive(Default)]
struct SignedIn {
    next: u64,
    macs: HashMap<String, VecDeque<(u64, TcpStream)>>,
}

/// The space of one upload of a paired Mac in flight ([`Server::reserve_space`]). The
/// drop gives it back.
struct UploadSpace<'a> {
    in_flight: &'a Mutex<u64>,
    len: u64,
}

impl Drop for UploadSpace<'_> {
    fn drop(&mut self) {
        let mut in_flight = self.in_flight.lock();
        *in_flight = in_flight.saturating_sub(self.len);
    }
}

/// A CPace run of a pairing with a code, from [`Macs::code_for`] on. While `open`, its
/// drop ends the run without a wrong proof ([`Macs::release_code`]): the Mac sent a
/// message that is not a point, closed the connection, or sent no key.
struct CodeRun<'a> {
    server: &'a Server,
    address: &'a str,
    code: &'a str,
    open: bool,
}

impl Drop for CodeRun<'_> {
    fn drop(&mut self) {
        if self.open {
            let now = self.server.clock.now();
            self.server
                .macs
                .lock()
                .release_code(self.address, self.code, now);
        }
    }
}

struct Listening {
    stop: Arc<AtomicBool>,
    wake: WakeAddress,
    thread: Option<thread::JoinHandle<()>>,
}

enum WakeAddress {
    Tcp(SocketAddr),
    Unix(PathBuf),
}

impl Listening {
    /// The address of a TCP listener. The listener of the Unix socket has none.
    fn tcp_address(&self) -> Option<SocketAddr> {
        match &self.wake {
            WakeAddress::Tcp(addr) => Some(*addr),
            WakeAddress::Unix(_) => None,
        }
    }

    fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // A connection wakes the accept loop, which then sees the flag.
        match &self.wake {
            WakeAddress::Tcp(addr) => {
                let _ = TcpStream::connect_timeout(addr, std::time::Duration::from_secs(1));
            }
            WakeAddress::Unix(path) => {
                let _ = UnixStream::connect(path);
            }
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct ServerIdentity {
    /// The key of the server: it signs `ServerProof`, and its Ed25519 part is the TLS key.
    key: HybridKey,
    tls: Arc<rustls::ServerConfig>,
    /// The message of a stored key that does not parse ([`server_key`]). The key above is
    /// then a key of this run only, and no device connects over the network or pairs.
    unreadable: Option<String>,
}

impl ServerIdentity {
    fn new(key: HybridKey, unreadable: Option<String>) -> ServerIdentity {
        let tls = tls::server_config(&key.ed25519_seed());
        ServerIdentity {
            key,
            tls,
            unreadable,
        }
    }
}

/// A kept device copy of a paired Mac: the direction of its preview (`None` for another call
/// that writes), and its upload folder.
type WriteCopy = (Option<SyncDirection>, PathBuf);

pub struct Server {
    core: Arc<Core>,
    /// The key of the server and the TLS config of the protocol port
    /// ([`Server::identity`]). A thread that [`Server::with_lock`] starts makes them, off
    /// the start path: only network peers use them. "Reset…" of a stored key that does not
    /// parse replaces them ([`Server::reset_damaged_file`]).
    identity: RwLock<Option<Arc<ServerIdentity>>>,
    /// Held while a thread reads, makes, or resets the key: another call waits for that key.
    making_identity: Mutex<()>,
    /// Set by `ryn-server`: the server runs without the app.
    headless: std::sync::atomic::AtomicBool,
    app_support: PathBuf,
    uploads: PathBuf,
    clock: Arc<dyn Clock>,
    name: String,
    config: Mutex<ServerConfig>,
    /// The error of a `server.json` that did not read or parse at the start: the server
    /// runs with the defaults, and writes no settings over the file
    /// ([`Server::write_config`]). A file that does not parse has the mark
    /// `ErrorMark::FileDoesNotParse`, and the status offers "Reset…" for it.
    config_error: Mutex<Option<ApiError>>,
    macs: Mutex<Macs>,
    tcp: Mutex<Option<Listening>>,
    unix: Mutex<Option<Listening>>,
    listen_error: Mutex<Option<String>>,
    /// The last page that the menu bar icon asked the app to show.
    show: Mutex<Option<ryn_api::ShowRequest>>,
    /// Set by the background server: what [`Call::StopServer`] does.
    on_stop: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    /// Set by the app: what the setting "Readwyn server" does.
    on_enable: Mutex<Option<EnableHook>>,
    /// Set by the background server: called when the settings or the Macs change, so
    /// the menu bar icon follows.
    on_change: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    /// The SHA-256 of each file of each uploaded copy of a device, before the server
    /// worked on it.
    device_copies: Mutex<HashMap<PathBuf, BTreeMap<String, String>>>,
    /// The lock of the libraries. [`Server::release`] gives it up.
    lock: Mutex<Option<LibraryLock>>,
    /// The reader apps of the OPDS catalogue (`reader-apps.json`).
    reader_apps: Mutex<ReaderAppStore>,
    opds: Mutex<Option<Listening>>,
    /// The catalogue could not listen.
    opds_error: Mutex<Option<String>>,
    opds_connections: Arc<std::sync::atomic::AtomicUsize>,
    /// The connections of the catalogue that signed in, by reader app
    /// ([`crate::opds::MAX_CONNECTIONS_PER_APP`]).
    opds_by_app: Arc<Mutex<HashMap<String, usize>>>,
    /// The generation of the listener of the catalogue: each restart counts up, and a
    /// connection of an older generation ends at its next request.
    opds_generation: std::sync::atomic::AtomicU64,
    /// The connections of the catalogue that have not signed in yet.
    opds_waiting: Arc<Gate>,
    /// The TCP connections that wait for their handshake.
    handshakes: Arc<Gate>,
    /// The TCP connections of each paired Mac after its handshake
    /// ([`MAX_CONNECTIONS_PER_MAC`]).
    signed_in: Mutex<SignedIn>,
    /// The latest device sync of each direction that each paired Mac previewed: the ID of
    /// the preview, the Mac, and the direction. A Mac applies only its own latest preview of
    /// a direction: the review of a sync shows both directions of one device.
    device_previews: Mutex<HashMap<u64, (String, SyncDirection)>>,
    volume_space: Mutex<SpaceSource>,
    /// The bytes of the uploads of paired Macs in flight ([`Server::reserve_space`]).
    uploads_in_flight: Mutex<u64>,
    /// The upload folders of the device copies of each paired Mac that a sync wrote or will
    /// write: the Mac reads the changed files of the copy after the call. The copy of a
    /// preview stays until the next preview of its direction or an apply; the copy of
    /// another call that writes stays until the next copy. The last connection of the Mac
    /// ends them all.
    write_copies: Mutex<HashMap<String, Vec<WriteCopy>>>,
    /// The upload folders that a running import reads. They stay until the import ends.
    importing: Arc<Mutex<std::collections::HashSet<PathBuf>>>,
    /// The upload folders of each paired Mac that its last connection or a new pairing
    /// removed, newest last ([`MAX_REMOVED_UPLOADS`]).
    removed_uploads: Mutex<HashMap<String, VecDeque<String>>>,
    /// The upload folders that exist now, by the upload folder of their paired Mac
    /// ([`Server::uploads_of`], [`MAX_UPLOAD_FOLDERS`]).
    upload_folders: Mutex<HashMap<PathBuf, usize>>,
    /// What a test sees of each call that the server answers ([`Server::watch_calls`]).
    call_watch: Mutex<Option<CallWatch>>,
    /// True for the server of the command host (`readwyn --cli-host`): it never opens a TCP
    /// port, makes no pairing code, and serves no reader app, whatever `server.json` says
    /// ([`Server::for_command_host`]).
    command_host: bool,
    /// Set by the command host: what [`Call::ShowUrls`] does instead of
    /// [`Server::request_show_all`].
    on_show: Mutex<Option<ShowHook>>,
    /// The calls that run now and the drain ([`Server::drain`]).
    calls: Mutex<drain::Calls>,
    /// Wakes [`Server::drain`] when a call ends.
    call_ended: parking_lot::Condvar,
    /// The open connections of the Unix socket.
    local_connections: std::sync::atomic::AtomicUsize,
    /// The build that the greeting gives: `ryn_core::updates::build`, or the build of a
    /// test ([`Server::set_build`]).
    build: Mutex<String>,
    /// Sharing pauses: this computer is on a network that the user did not share on
    /// (`network_watch`).
    network_paused: AtomicBool,
    /// The networks of this computer now: `network_marks::attached`, or the networks of a
    /// test ([`Server::set_attached_networks`]).
    attached_networks: Mutex<AttachedNetworks>,
    /// The thread of `network_watch` runs.
    network_watch: AtomicBool,
}

/// The source of the networks of this computer ([`Server::set_attached_networks`]).
type AttachedNetworks = Arc<dyn Fn() -> Vec<crate::network_marks::Attached> + Send + Sync>;

/// What the command host does with the URLs of [`Call::ShowUrls`].
type ShowHook = Box<dyn Fn(&[String]) + Send + Sync>;

/// A test hook that sees each call before the server answers it.
type CallWatch = Box<dyn Fn(&Call) + Send + Sync>;

/// Sends [`Admission::Refused`]. The server closes the connection after it.
fn refuse(write: &mut (impl Write + ?Sized), status: MacStatus, message: &str) {
    let mut write = write;
    let _ = write_frame(
        &mut write,
        &Admission::Refused {
            status,
            message: message.to_owned(),
        },
        &[],
    );
}

/// The body of a reply that has one: a file, which the server copies into the frame as
/// it writes it (`GetFile`), so a reply never holds a whole file in memory.
struct FileBody {
    file: File,
    len: u64,
}

/// A reply and its body, if any.
type Answer = (RawReply, Option<FileBody>);

/// The answer of a result: its JSON as text, never a tree of `serde_json::Value`
/// ([`RawReply`]).
fn ok(value: impl Serialize) -> Answer {
    match serde_json::value::to_raw_value(&value) {
        Ok(value) => (RawReply::Ok(value), None),
        Err(error) => (
            RawReply::Err(ApiError::other({
                log::warn!("an answer cannot be sent: {error}");
                text!("server-answer-not-sent")
            })),
            None,
        ),
    }
}

fn reply<T: Serialize>(result: ApiResult<T>) -> Answer {
    match result {
        Ok(value) => ok(value),
        Err(error) => (RawReply::Err(error), None),
    }
}

/// The receiver of a plain call: [`Server`] for the path `host`, else the business logic.
macro_rules! route_target {
    (host $server:ident $core:ident) => {
        $server
    };
    ($path:ident $server:ident $core:ident) => {
        $core
    };
}

/// Defines [`answer_plain`] and `plain_call!` from the list of `ryn_api::backend_calls!`.
macro_rules! define_plain_route {
    ($(
        $area:ident {
            $(#[$area_doc:meta])*
            plain {$(
                $(#[$doc:meta])*
                $level:ident $path:ident $variant:ident
                fn $method:ident(
                    &$self_:ident $(, $($arg:ident: $mode:ident $($ty:ty)?),+ $(,)?)?
                ) -> $answer:ty $(= $fake:expr)?;
            )*}
            special $special:tt
        }
    )*) => {
        /// Runs one plain call. The caller checked the level.
        fn answer_plain(
            server: &Arc<Server>,
            core: &dyn Backend,
            call: Call,
        ) -> Answer {
            match call {
                $($(
                    Call::$variant $({ $($arg),+ })? => reply(
                        route_target!($path server core)
                            .$method($($(ryn_api::call_arg!(receive $mode $arg)),+)?)
                    ),
                )*)*
                // `dispatch_with` sends only the calls of `plain_call!` here.
                _ => (
                    // Not UI text: an error for developers: `dispatch_with` sends only the plain calls here.
                    RawReply::Err(ApiError::other("This call has no plain route.")),
                    None,
                ),
            }
        }

        macro_rules! plain_call {
            () => { $($(| Call::$variant { .. })*)* };
        }
    };
}

ryn_api::backend_calls!(define_plain_route);

// After the macros above: `dispatch` uses `plain_call!`, which is in scope only below them.
mod dispatch;
mod drain;
mod files;
pub use drain::{Activity, DRAIN_LIMIT};
mod handshake;
mod listen;
mod network_watch;
mod reader_apps;
mod session;
mod uploads;
mod wire_names;

fn forbidden(message: impl Into<String>) -> ApiError {
    ApiError::new(ErrorKind::Forbidden, message)
}

/// True if the missing path `path` would be under one of `roots` (canonical paths): its
/// nearest folder that exists, with its symbolic links resolved, is under a root, and the
/// rest of the path has only plain names. So the answer "not found" tells nothing about
/// a place outside the roots.
fn missing_under(path: &Path, roots: &[PathBuf]) -> bool {
    for folder in path.ancestors().skip(1) {
        let Ok(real) = fs::canonicalize(folder) else {
            continue;
        };
        let plain = path.strip_prefix(folder).is_ok_and(|rest| {
            rest.components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
        });
        return plain && roots.iter().any(|root| real.starts_with(root));
    }
    false
}

/// True if `reply` ends the connection: a removed Mac, and every Mac after the server
/// stopped, loses its connection. An e-reader that left during the call
/// (`Fault::DeviceGone`, also `NotConnected`) stops only the call.
fn ends_connection(reply: &RawReply) -> bool {
    matches!(reply, RawReply::Err(e)
        if e.kind == ErrorKind::Network
            || (e.kind == ErrorKind::NotConnected
                && e.message != ryn_api::fault::Fault::DeviceGone.message()))
}

/// The upload folder of a paired Mac that holds `path`: `<uploads>/macs/<Mac>/<folder>`.
/// `None` for a path outside the uploads, or with a name that is not plain (`..`).
fn upload_folder_in(uploads: &Path, path: &Path) -> Option<PathBuf> {
    let macs = uploads.join("macs");
    let rest = path.strip_prefix(&macs).ok()?;
    if !rest
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)))
    {
        return None;
    }
    let mut parts = rest.components();
    let (mac, folder) = (parts.next()?, parts.next()?);
    Some(macs.join(mac).join(folder))
}

/// Removes everything in `folder` except the folders `keep` and the folders that hold
/// them.
fn remove_all_but(folder: &Path, keep: &[PathBuf]) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if keep.contains(&path) {
            continue;
        }
        if keep.iter().any(|kept| kept.starts_with(&path)) {
            remove_all_but(&path, keep);
            continue;
        }
        let _ = if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
    }
}

impl Server {
    /// The server over `core`. It takes the lock of the libraries; if another process
    /// holds it, the server does not start.
    pub fn new(core: Arc<Core>, clock: Arc<dyn Clock>) -> ApiResult<Arc<Server>> {
        let app_support = core.paths().app_support.clone();
        let lock = LibraryLock::try_take(&app_support)?
            .ok_or_else(|| ApiError::other(text!("server-libraries-held")))?;
        Server::with_lock(core, clock, lock, config::mac_name())
    }

    /// The server over `core`, with the lock of the libraries that the caller took. The
    /// settings of the server (`server.json`), the paired Macs (`macs.json`), and the reader
    /// apps (`reader-apps.json`) follow the libraries: this server reads these files once,
    /// here, and keeps them in memory. So a change of them must reach the process that holds
    /// the libraries (`Client::server_call` in `ryn-client`).
    pub fn with_lock(
        core: Arc<Core>,
        clock: Arc<dyn Clock>,
        lock: LibraryLock,
        name: String,
    ) -> ApiResult<Arc<Server>> {
        Server::build(core, clock, lock, name, false)
    }

    /// The server of the command host (`readwyn --cli-host`): the Unix socket only. It never
    /// opens a TCP port, makes no pairing code, and serves no reader app, also if
    /// `server.json` turns Readwyn server on. No call can change that: the role is fixed
    /// when the server is made. Its status gives the process ID in
    /// `ServerStatus::command_host`, no addresses, and `background: false`.
    pub fn for_command_host(
        core: Arc<Core>,
        clock: Arc<dyn Clock>,
        lock: LibraryLock,
        name: String,
    ) -> ApiResult<Arc<Server>> {
        Server::build(core, clock, lock, name, true)
    }

    fn build(
        core: Arc<Core>,
        clock: Arc<dyn Clock>,
        lock: LibraryLock,
        name: String,
        command_host: bool,
    ) -> ApiResult<Arc<Server>> {
        let app_support = core.paths().app_support.clone();
        // This process holds the libraries from now on: its core opens them again.
        core.hold_libraries();
        // A book that stayed open in a reader reads on here.
        core.continue_handed_sessions();
        // Not UI text: the name of a folder.
        let uploads = core.paths().cache_root.join("Server").join("uploads");
        // The uploads of the paired Macs go: a Mac sends a folder again. An import that the
        // process before handed over reads its upload folder: that folder stays until the
        // import ends here. A list of the handed jobs that does not read keeps every upload
        // folder: the folders of its imports are not known.
        let handed: Vec<(ryn_api::JobId, PathBuf)> = match core.handed_imports() {
            Ok(all) => {
                let handed: Vec<(ryn_api::JobId, PathBuf)> = all
                    .into_iter()
                    .filter_map(|(job, source)| Some((job, upload_folder_in(&uploads, &source)?)))
                    .collect();
                let kept: Vec<PathBuf> = handed.iter().map(|(_, folder)| folder.clone()).collect();
                if kept.is_empty() {
                    let _ = fs::remove_dir_all(&uploads);
                } else {
                    remove_all_but(&uploads, &kept);
                }
                handed
            }
            Err(_) => Vec::new(),
        };
        let kept: Vec<PathBuf> = handed.iter().map(|(_, folder)| folder.clone()).collect();
        let macs = Macs::load(&app_support.join("macs.json"))?;
        let reader_apps = ReaderAppStore::load(&app_support.join("reader-apps.json"))?;
        // The process with the lock holds the libraries: a server without a library
        // gets its first one, "My library".
        core.ensure_a_library()?;
        // A job that the process before stopped when it gave up the libraries goes on
        // here.
        core.continue_handed_jobs();
        // Settings that do not read or parse: the server runs with the defaults (Readwyn
        // server off), and its status gives the message until a write of the settings
        // works ([`Server::write_config`]).
        let (config, config_error) = match ServerConfig::read(&app_support) {
            Ok(config) => (config, None),
            Err(error) => (ServerConfig::default(), Some(error)),
        };
        let server = Arc::new(Server {
            identity: RwLock::new(None),
            making_identity: Mutex::new(()),
            headless: std::sync::atomic::AtomicBool::new(false),
            config: Mutex::new(config),
            config_error: Mutex::new(config_error),
            macs: Mutex::new(macs),
            core,
            app_support,
            uploads,
            clock,
            name,
            tcp: Mutex::new(None),
            unix: Mutex::new(None),
            listen_error: Mutex::new(None),
            show: Mutex::new(None),
            on_stop: Mutex::new(None),
            on_enable: Mutex::new(None),
            on_change: Mutex::new(None),
            device_copies: Mutex::new(HashMap::new()),
            lock: Mutex::new(Some(lock)),
            reader_apps: Mutex::new(reader_apps),
            opds: Mutex::new(None),
            opds_error: Mutex::new(None),
            opds_connections: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            opds_by_app: Arc::new(Mutex::new(HashMap::new())),
            opds_generation: std::sync::atomic::AtomicU64::new(0),
            opds_waiting: Gate::new(
                crate::opds::MAX_WAITING,
                crate::opds::MAX_WAITING_PER_ADDRESS,
            ),
            handshakes: Gate::new(MAX_HANDSHAKES, MAX_HANDSHAKES_PER_ADDRESS),
            signed_in: Mutex::new(SignedIn::default()),
            device_previews: Mutex::new(HashMap::new()),
            volume_space: Mutex::new(Box::new(volume_space)),
            uploads_in_flight: Mutex::new(0),
            write_copies: Mutex::new(HashMap::new()),
            importing: Arc::new(Mutex::new(kept.into_iter().collect())),
            removed_uploads: Mutex::new(HashMap::new()),
            upload_folders: Mutex::new(HashMap::new()),
            call_watch: Mutex::new(None),
            command_host,
            on_show: Mutex::new(None),
            calls: Mutex::new(drain::Calls::new()),
            call_ended: parking_lot::Condvar::new(),
            local_connections: std::sync::atomic::AtomicUsize::new(0),
            build: Mutex::new(ryn_core::updates::build().to_owned()),
            network_paused: AtomicBool::new(false),
            attached_networks: Mutex::new(Arc::new(crate::network_marks::attached)),
            network_watch: AtomicBool::new(false),
        });
        for (job, folder) in handed {
            server.watch_import(job, folder);
        }
        // The key is made (or read) at the first start, but on a thread: the Keychain
        // and the key generation stay off the start of the app. A spawn error is
        // harmless: the first user of the key makes it.
        let making = server.clone();
        let _ = thread::Builder::new()
            .name("ryn-server-key".into())
            .spawn(move || {
                making.identity();
                // The status gives the message of a stored key that does not parse.
                if making.key_unreadable().is_some() {
                    making.changed();
                }
            });
        Ok(server)
    }

    /// The key of the server and the TLS config of the protocol port. The first call
    /// reads or makes the key ([`server_key`]); a call while another call makes it waits
    /// for that key.
    fn identity(&self) -> Arc<ServerIdentity> {
        if let Some(identity) = self.identity.read().clone() {
            return identity;
        }
        let _making = self.making_identity.lock();
        if let Some(identity) = self.identity.read().clone() {
            return identity;
        }
        let (key, unreadable) = server_key(&self.core);
        let identity = Arc::new(ServerIdentity::new(key, unreadable));
        *self.identity.write() = Some(identity.clone());
        identity
    }

    /// The message of a stored key of the server that does not parse, once the key thread
    /// read it ([`server_key`]). It does not wait for that thread.
    fn key_unreadable(&self) -> Option<String> {
        self.identity
            .read()
            .as_ref()
            .and_then(|i| i.unreadable.clone())
    }

    pub fn core(&self) -> &Arc<Core> {
        &self.core
    }

    /// Gives the greeting another build than the build of this process: a test makes a
    /// server of another build with it.
    pub fn set_build(&self, build: &str) {
        *self.build.lock() = build.to_owned();
    }

    /// The build that the greeting gives.
    fn greeting_build(&self) -> String {
        self.build.lock().clone()
    }

    /// Marks the server as headless (`ryn-server`): the greeting tells the other devices,
    /// so the app words the pairing for `ryn-server code`.
    pub fn set_headless(&self) {
        self.headless
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    fn is_headless(&self) -> bool {
        self.headless.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> &str {
        self.core.device_id()
    }

    pub fn config(&self) -> ServerConfig {
        self.config.lock().clone()
    }

    /// Changes a copy of the settings `config` with `change`, writes the copy to
    /// `server.json` ([`ServerConfig::write`]), and keeps the copy only after the write. So
    /// after a fault the server and the file agree. The write never makes the app folder
    /// again: if it is gone, the call gives `fault-folder-gone`. A file that does not read
    /// or parse now stays as it is: the call gives its error and changes nothing
    /// ([`ServerConfig::read`]). If the file did not read or parse at the start and reads
    /// now, `config` holds only the defaults: the change goes on the values of the file, and
    /// the server then runs with them.
    fn write_config<T>(
        &self,
        config: &mut ServerConfig,
        set: &[String],
        change: impl FnOnce(&mut ServerConfig) -> T,
    ) -> ApiResult<T> {
        let held = ServerConfig::read(&self.app_support)?;
        let mut next = if self.config_error.lock().is_some() {
            held
        } else {
            config.clone()
        };
        let value = change(&mut next);
        next.write_set(&self.app_support, set)?;
        *self.config_error.lock() = None;
        *config = next;
        Ok(value)
    }

    pub fn set_on_stop(&self, f: impl Fn() + Send + Sync + 'static) {
        *self.on_stop.lock() = Some(Box::new(f));
    }

    pub fn set_on_enable(&self, f: impl Fn(bool) -> ApiResult<()> + Send + Sync + 'static) {
        *self.on_enable.lock() = Some(Box::new(f));
    }

    /// Set by the command host: [`Call::ShowUrls`] calls `f` instead of keeping the URLs for
    /// the window.
    pub fn set_on_show(&self, f: impl Fn(&[String]) + Send + Sync + 'static) {
        *self.on_show.lock() = Some(Box::new(f));
    }

    /// True if this is the server of the command host ([`Server::for_command_host`]).
    pub fn is_command_host(&self) -> bool {
        self.command_host
    }

    /// True if the settings let the server open its network ports: Readwyn server is on,
    /// and the server is not the command host.
    fn shares_network(&self, config: &ServerConfig) -> bool {
        config.enabled && !self.command_host
    }

    pub fn set_on_change(&self, f: impl Fn() + Send + Sync + 'static) {
        *self.on_change.lock() = Some(Box::new(f));
    }

    fn changed(&self) {
        if let Some(f) = self.on_change.lock().as_ref() {
            f();
        }
    }

    pub fn status(&self) -> ServerStatus {
        let config = self.config();
        // The command host also takes `StopServer`, but it is no background server, and it
        // listens on no address whatever the setting says.
        let background = self.on_stop.lock().is_some() && !self.command_host;
        let networks = config::networks();
        let now = self.clock.now();
        // Settings or a stored key that do not read close the server to the other devices:
        // the status says why. Settings or a key that do not parse can be reset.
        let (listen_error, damaged) = self.listen_problem();
        let mut macs = self.macs.lock();
        ServerStatus {
            enabled: config.enabled,
            running: true,
            name: self.name.clone(),
            addresses: if self.shares_network(&config) && !self.network_paused() {
                config::addresses(&config.listen, config.port, &networks)
            } else {
                Vec::new()
            },
            listen: config.listen,
            port: config.port,
            networks,
            connected_macs: macs.connected_count(),
            menu_bar_icon: config.menu_bar_icon,
            requests: macs.request_count(now),
            listen_error,
            show: self.show.lock().clone(),
            access_requests: macs.access_request_count(now),
            background,
            command_host: self.command_host.then(std::process::id),
            network_paused: self.network_paused(),
            damaged,
        }
    }

    /// The message of the status under the line "Network", and the file of this Mac that
    /// "Reset…" can move aside for it: a failure to listen first, then settings that do not
    /// read, then a stored key that does not parse.
    fn listen_problem(&self) -> (Option<String>, Option<ryn_api::DamagedFile>) {
        if let Some(error) = self.listen_error.lock().clone() {
            return (Some(error), None);
        }
        if let Some(error) = self.config_error.lock().clone() {
            let damaged = (error.mark == Some(ryn_api::ErrorMark::FileDoesNotParse))
                .then_some(ryn_api::DamagedFile::ServerSettings);
            return (Some(error.message), damaged);
        }
        match self.key_unreadable() {
            Some(message) => (Some(message), Some(ryn_api::DamagedFile::ServerKey)),
            None => (None, None),
        }
    }

    /// Asks the app that runs to show `url`, for example `readwyn://server/pair`. The app
    /// reads the request with the status of the server.
    pub fn request_show(&self, url: &str) {
        self.request_show_all(&[url.to_owned()]);
    }

    /// Asks the app that runs to open `urls`: a `readwyn://` page, or book files as
    /// `file://` URLs. The first URL is the request; the app gets the others with it.
    pub fn request_show_all(&self, urls: &[String]) {
        let Some((url, more)) = urls.split_first() else {
            return;
        };
        let mut show = self.show.lock();
        let id = show.as_ref().map_or(1, |s| s.id + 1);
        *show = Some(ryn_api::ShowRequest {
            id,
            url: url.clone(),
            more: more.to_vec(),
            at: self.clock.now(),
        });
    }

    /// "Reset…" of a file of the server that reads but does not parse (a newer version wrote
    /// it, or it is damaged): `server.json` or the stored key. Only while this process holds
    /// the libraries: the process that holds them read the file at its start. A file that
    /// parses, or that does not read for another reason, is an error, and nothing changes.
    /// `access.json` belongs to the core.
    pub fn reset_damaged_file(&self, file: ryn_api::DamagedFile) -> ApiResult<()> {
        match file {
            ryn_api::DamagedFile::ServerSettings => self.reset_settings(),
            ryn_api::DamagedFile::ServerKey => self.reset_key(),
            ryn_api::DamagedFile::FolderAccess => self.core.reset_damaged_file(file),
        }
    }

    /// The reset of a `server.json` that does not parse: the file goes aside, and the
    /// settings that the server runs with replace it (`ryn_core::config::reset_unparsed_file`).
    /// If the file did not parse at the start, those are the defaults, and Readwyn server
    /// stays off: no change of a setting goes through before the file parses. The paired
    /// devices (`macs.json`) and the reader apps (`reader-apps.json`) stay.
    fn reset_settings(&self) -> ApiResult<()> {
        let config = self.config.lock();
        if !self.holds_libraries() {
            return Err(ryn_core::libraries_closed());
        }
        let path = ServerConfig::file(&self.app_support);
        let fresh = serde_json::to_vec_pretty(&*config)
            .map_err(|e| ApiError::other(format!("{}: {e}", path.display())))?;
        ryn_core::config::reset_unparsed_file(
            &path,
            |bytes| serde_json::from_slice::<ServerConfig>(bytes).is_ok(),
            &fresh,
            self.clock.now(),
        )?;
        *self.config_error.lock() = None;
        drop(config);
        self.changed();
        Ok(())
    }

    /// The reset of a stored key that does not parse. The reset reads the item again: if the
    /// item parses or is not there, the reset changes nothing and fails with
    /// `server-key-reset-reads`. Else the text of the key goes first to the secret
    /// `server-identity.damaged-<time>` (`ryn_core::config::damaged_name`, the next free
    /// second if that item exists), then a new key replaces it, and the server uses the new
    /// key at once. If the store refuses a step, the damaged key stays at its place, and the
    /// server stays closed to the other devices. Each device that paired before must pair
    /// again: it pinned the old key, so on that device the user chooses "Forget <name>…",
    /// then pairs again. The reader apps sign in with their password, not with the key: they
    /// stay.
    fn reset_key(&self) -> ApiResult<()> {
        if !self.holds_libraries() {
            return Err(ryn_core::libraries_closed());
        }
        let _making = self.making_identity.lock();
        let secrets = self.core.secrets();
        let text = match secrets.get(SERVER_KEY_SECRET) {
            Ok(Some(text)) if HybridKey::from_secret(&text).is_none() => text,
            Ok(_) => return Err(ApiError::invalid(text!("server-key-reset-reads"))),
            Err(error) => return Err(ApiError::other(error)),
        };
        let aside = self.free_damaged_name(secrets.as_ref())?;
        secrets.set(&aside, &text).map_err(ApiError::other)?;
        let key = HybridKey::generate();
        secrets
            .set(SERVER_KEY_SECRET, &key.secret())
            .map_err(ApiError::other)?;
        *self.identity.write() = Some(Arc::new(ServerIdentity::new(key, None)));
        self.changed();
        Ok(())
    }

    /// A name for a damaged key that no secret has: the time of now, or the next free
    /// second, as a damaged file takes (`ryn_core::config::reset_unparsed_file`).
    fn free_damaged_name(&self, secrets: &dyn ryn_core::SecretStore) -> ApiResult<String> {
        let now = self.clock.now();
        for second in 0..60 {
            let at = Timestamp(now.0 + second * 1000);
            let name = ryn_core::config::damaged_name(SERVER_KEY_SECRET, at);
            if secrets.get(&name).map_err(ApiError::other)?.is_none() {
                return Ok(name);
            }
        }
        // Not UI text: 60 resets of the key in one minute do not happen.
        Err(ApiError::other("no free name for the damaged key"))
    }

    /// Waits until the key of the server is read or made. The start makes the key on a
    /// thread of its own; a process or a test that ends right after the start calls this
    /// first, so that its end cannot cut the write of the key.
    pub fn wait_for_key(&self) {
        let _ = self.identity();
    }

    /// Stops the listeners and gives up the lock of the libraries, so another process
    /// can hold them. The calls of open connections fail from now on.
    ///
    /// Before the lock goes, each running job stops and ends, every library closes, and
    /// the core opens no library until this process holds them again
    /// (`Core::release_libraries`): no job and no call of this process writes next to the
    /// process that takes the libraries. A job that the user did not stop goes on in that
    /// process. A job keeps its own store of its library: a job that went on would be a
    /// second writer of the log next to the other process, the two writers would give the
    /// same sequence numbers to different records, and the cache would skip the records of
    /// one of them.
    ///
    /// From the release on, this server changes none of `server.json`, `macs.json`, and
    /// `reader-apps.json`: the stores of the Macs and of the reader apps close, a change
    /// gets the network error of the switch, and a connection that ends after the release
    /// writes no time of its last connection. A change of the settings gets the same error,
    /// and the release waits until a change of the settings that runs ends. The one
    /// exception is the setting "Readwyn server" ([`Server::save_enabled`]): the switch
    /// writes it back if the background server does not start.
    pub fn release(&self) {
        // The calls that run end and send their answers first; a later call is refused
        // before it runs, and its client sends it again to the next holder.
        self.drain();
        // The key is stored before another server can hold the libraries: otherwise a
        // second server of this process could store another key while the key thread of
        // this one still runs, and the stored key would not match the pinned one.
        let _ = self.identity();
        self.stop();
        // The paired Macs and the reader apps stay as they are now: the process that takes
        // the libraries reads their files once. A connection that ends from now on writes
        // nothing.
        self.macs.lock().close();
        self.reader_apps.lock().close();
        // A paired Mac can make no call now: its connections end.
        self.close_connections();
        self.core.release_libraries();
        // A change of the settings that runs ends before the lock goes; a later one fails
        // (`Server::change_config`).
        let _config = self.config.lock();
        *self.lock.lock() = None;
    }

    pub fn holds_libraries(&self) -> bool {
        self.lock.lock().is_some()
    }

    /// Changes the settings with `change` and stores them, while this process holds the
    /// libraries. After the release the change fails with the network error of the
    /// switch: the process that took the libraries read the settings when it took them. The
    /// setting "Readwyn server" does not go through here ([`Server::save_enabled`]). The
    /// write keeps the rules of [`Server::write_config`].
    fn change_config<T>(
        self: &Arc<Self>,
        change: impl FnOnce(&mut ServerConfig) -> T,
    ) -> ApiResult<T> {
        self.set_config(&[], change)
    }

    /// [`Server::change_config`] for a change that sets the keys `set` of `server.json`:
    /// they go into the file also if they are the values that this version read in place
    /// of values of a newer version ([`ServerConfig::write_set`]). If the change took the
    /// values of a file that did not read at the start ([`Server::write_config`]), the
    /// listeners start again with them.
    fn set_config<T>(
        self: &Arc<Self>,
        set: &[&str],
        change: impl FnOnce(&mut ServerConfig) -> T,
    ) -> ApiResult<T> {
        let mut config = self.config.lock();
        if !self.holds_libraries() {
            return Err(ryn_core::libraries_closed());
        }
        let set: Vec<String> = set.iter().map(|key| format!("/{key}")).collect();
        let ran_with_defaults = self.config_error.lock().is_some();
        let value = self.write_config(&mut config, &set, change)?;
        drop(config);
        if ran_with_defaults && self.unix.lock().is_some() {
            self.open_ports();
        }
        Ok(value)
    }

    /// Stores the setting "Readwyn server", and opens or closes the TCP port to match.
    /// It does not start or stop the background server.
    pub fn save_enabled(self: &Arc<Self>, on: bool) -> ApiResult<()> {
        // The user turns sharing on here: the server shares on the networks of now.
        let attached = if on { self.networks_now() } else { Vec::new() };
        {
            let mut config = self.config.lock();
            self.write_config(&mut config, &["/enabled".to_owned()], |config| {
                config.enabled = on;
                network_watch::share_on(config, &attached);
            })?;
        }
        self.share_goes_on();
        if self.unix.lock().is_some() {
            self.restart_tcp();
        }
        if !on {
            // Another Mac keeps no connection while Readwyn server is off.
            self.close_connections();
        }
        self.changed();
        Ok(())
    }

    /// Stores that Readwyn server is on again, for the background server that starts next.
    /// This is no choice of the user: the shared networks stay as they are, and no port
    /// opens here.
    pub fn turn_on_again(&self) -> ApiResult<()> {
        let mut config = self.config.lock();
        self.write_config(&mut config, &["/enabled".to_owned()], |config| {
            config.enabled = true;
        })
    }

    /// Stores the setting "Readwyn server". The app's hook starts or stops the
    /// background server.
    pub fn set_enabled(self: &Arc<Self>, on: bool) -> ApiResult<()> {
        if self.command_host {
            return Err(ApiError::invalid(text!("server-command-host-no-network")));
        }
        if let Some(f) = self.on_enable.lock().as_ref() {
            f(on)?;
        }
        self.save_enabled(on)
    }

    /// Stores a new "Network" and port, and restarts the listener. A change closes the
    /// connections of every other device: a paired Mac connects again through the
    /// new listener, if the new address reaches it, so "This Mac only" also ends the
    /// connections that came from the Wi-Fi. The server adds the marks of the networks of
    /// now to the shared networks, also for the same address ("Share on this network").
    pub fn set_listen(self: &Arc<Self>, address: ListenAddress, port: u16) -> ApiResult<()> {
        if port == 0 {
            return Err(ApiError::invalid(text!("server-port-range")));
        }
        if let ListenAddress::Network(ip) = &address
            && ip.parse::<std::net::IpAddr>().is_err()
        {
            return Err(ApiError::invalid(text!(
                "server-not-an-ip",
                ip = ip.to_string()
            )));
        }
        // The user chooses the address on the networks of now: the server shares on them,
        // also after a pause ("Share on this network" sends the same address again).
        let attached = self.networks_now();
        let moved = self.set_config(&["listen", "port"], |config| {
            let moved = config.listen != address || config.port != port;
            config.listen = address;
            config.port = port;
            network_watch::share_on(config, &attached);
            moved
        })?;
        self.share_goes_on();
        self.restart_tcp();
        if moved {
            // A connection of the old listener can come from a network that the new
            // address no longer reaches: every paired Mac connects again, through the new
            // listener if it can.
            self.close_connections();
        }
        self.changed();
        match self.listen_error.lock().clone() {
            Some(error) => Err(ApiError::other(error)),
            None => Ok(()),
        }
    }

    pub fn set_menu_bar_icon(self: &Arc<Self>, on: bool) -> ApiResult<()> {
        self.change_config(|config| config.menu_bar_icon = on)?;
        self.changed();
        Ok(())
    }

    pub fn connected_macs(&self) -> ConnectedMacs {
        self.macs.lock().list(self.clock.now())
    }

    /// A pairing code for another Mac. Only while Readwyn server is on: else no other
    /// Mac can connect.
    pub fn new_pairing_code(&self, level: Level) -> ApiResult<PairingCode> {
        let config = self.config();
        if !self.shares_network(&config) {
            return Err(ApiError::invalid(text!("server-turn-on-to-connect")));
        }
        // A pairing would pin a key of this run only.
        if let Some(message) = &self.identity().unreadable {
            return Err(ApiError::other(message.clone()));
        }
        let addresses = config::addresses(&config.listen, config.port, &config::networks());
        Ok(self
            .macs
            .lock()
            .pairing_code(level, self.clock.now(), &self.name, addresses))
    }

    /// Allows or denies the request to pair of Mac `id` that the owner saw: the request
    /// whose `at` is `at` (`PairRequest::at`). If another request of the same Mac ID
    /// replaced it, nothing happens, and the answer is an `ErrorKind::Invalid` error
    /// ([`Macs::answer_shown`]). Settings and the notifications answer with this call: no answer goes by
    /// the ID alone.
    pub fn answer_request_shown(
        &self,
        id: &str,
        at: Timestamp,
        allow: bool,
        level: Level,
    ) -> ApiResult<()> {
        let result = self
            .macs
            .lock()
            .answer_shown(id, at, allow, level, self.clock.now());
        if allow && result.is_ok() {
            self.forget_state_of(id);
        }
        self.changed();
        result
    }

    /// Sets the level of a paired Mac. Its access request, if any, ends.
    pub fn set_mac_level(&self, id: &str, level: Level) -> ApiResult<()> {
        let result = self.macs.lock().set_level(id, level);
        self.changed();
        result
    }

    /// Removes paired Mac `id`, and closes its signed-in connections: their threads end,
    /// and the last one removes the uploads of the Mac and ends its open books
    /// ([`Server::connection_closed`]). An idle connection would else wait for a call
    /// without end.
    pub fn remove_mac(&self, id: &str) -> ApiResult<()> {
        let result = self.macs.lock().remove(id);
        if result.is_ok() {
            self.close_signed_in(Some(id));
        }
        self.changed();
        result
    }

    /// Closes the TCP connections of every other device, also those in their handshake.
    fn close_connections(&self) {
        // The handshakes first: a connection signs in before it leaves their gate.
        self.handshakes.close_all();
        self.close_signed_in(None);
    }

    /// Closes the signed-in TCP connections of paired Mac `mac`, or of every paired Mac.
    /// The thread of each reads the end of its stream and ends.
    fn close_signed_in(&self, mac: Option<&str>) {
        let closed: Vec<(u64, TcpStream)> = {
            let mut signed_in = self.signed_in.lock();
            match mac {
                Some(mac) => signed_in.macs.remove(mac).into_iter().flatten().collect(),
                None => signed_in
                    .macs
                    .drain()
                    .flat_map(|(_, streams)| streams)
                    .collect(),
            }
        };
        for (_, stream) in closed {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    pub fn ask_for_level(&self, id: &str, level: Level) -> ApiResult<()> {
        let result = self.macs.lock().ask_access(id, level, self.clock.now());
        self.changed();
        result
    }

    /// Allows or denies the access request of paired Mac `id` that the owner saw: the
    /// request for `level` whose `at` is `at` (`AccessRequest::level` and
    /// `AccessRequest::at`). If the Mac asked again since, nothing happens, and the answer
    /// is an `ErrorKind::Invalid` error ([`Macs::answer_access_shown`]). Settings and
    /// the notifications answer with this call: no answer goes by the ID alone.
    pub fn answer_access_request_shown(
        &self,
        id: &str,
        allow: bool,
        level: Level,
        at: Timestamp,
    ) -> ApiResult<()> {
        let result = self
            .macs
            .lock()
            .answer_access_shown(id, allow, level, at, self.clock.now());
        self.changed();
        result
    }

    pub fn standing(&self, id: &str) -> ApiResult<Standing> {
        self.macs
            .lock()
            .standing(id, self.clock.now())
            .ok_or_else(|| {
                ApiError::new(
                    ErrorKind::NotConnected,
                    text!("server-removed-this-mac", name = self.name.as_str()),
                )
            })
    }
}

/// The SHA-256 of each file under `root`, by relative path with `/`. Each file goes
/// through the hash in small pieces: an uploaded copy of a device never stays whole in
/// memory.
fn hash_tree(root: &Path) -> Result<BTreeMap<String, String>, (PathBuf, std::io::Error)> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_owned()];
    // A folder or a file that does not read is an error, never a file that is gone: a
    // file that looked gone would make the write-back remove it from the e-reader.
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| (dir.clone(), e))? {
            let path = entry.map_err(|e| (dir.clone(), e))?.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(relative) = path.strip_prefix(root) {
                let hash = hash_file(&path).map_err(|e| (path.clone(), e))?;
                out.insert(ryn_parse::path::slash_path(relative), hash);
            }
        }
    }
    Ok(out)
}

/// The SHA-256 of the file at `path`, in hexadecimal, read in small pieces.
fn hash_file(path: &Path) -> std::io::Result<String> {
    ryn_hash::sha256_hex_of(File::open(path)?)
}

/// The place of the upload `name` in the upload folder `dir` (a new folder if `None`)
/// under `root`. Each component of `name` must be a plain name: no `..`, no root.
fn upload_path(root: &Path, name: &str, dir: Option<&str>) -> ApiResult<PathBuf> {
    // A NUL ends the name for the system; a name or a part over the limits of the
    // system makes no folder (`MAX_UPLOAD_NAME`).
    if name.contains('\0') || name.len() > MAX_UPLOAD_NAME {
        return Err(ApiError::invalid(text!(
            "server-not-a-plain-file-name",
            name = shown_upload_name(name)
        )));
    }
    let mut relative = PathBuf::new();
    for component in Path::new(name).components() {
        match component {
            std::path::Component::Normal(part) if part.len() <= MAX_UPLOAD_NAME_PART => {
                relative.push(part)
            }
            _ => {
                return Err(ApiError::invalid(text!(
                    "server-not-a-plain-file-name",
                    name = shown_upload_name(name)
                )));
            }
        }
    }
    if relative.as_os_str().is_empty() {
        relative.push("file");
    }
    let dir = match dir {
        Some(dir) if !dir.is_empty() && dir.chars().all(|c| c.is_ascii_alphanumeric()) => {
            dir.to_owned()
        }
        Some(_) => return Err(ApiError::invalid(text!("server-upload-folder-not-valid"))),
        None => keys::random_hex(8),
    };
    Ok(root.join(dir).join(relative))
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "server_paired_mac_sessions_tests.rs"]
mod server_paired_mac_sessions_tests;

#[cfg(test)]
#[path = "server_call_bodies_tests.rs"]
mod server_call_bodies_tests;

#[cfg(test)]
#[path = "server_pairing_handshake_tests.rs"]
mod server_pairing_handshake_tests;

#[cfg(test)]
#[path = "server_answers_to_shown_requests_tests.rs"]
mod server_answers_to_shown_requests_tests;

#[cfg(test)]
#[path = "server_socket_peer_user_tests.rs"]
mod server_socket_peer_user_tests;

#[cfg(test)]
#[path = "server_upload_space_and_cleanup_tests.rs"]
mod server_upload_space_and_cleanup_tests;

#[cfg(test)]
#[path = "server_added_files_stay_in_the_upload_folder_tests.rs"]
mod server_added_files_stay_in_the_upload_folder_tests;

#[cfg(test)]
#[path = "server_interrupted_uploads_tests.rs"]
mod server_interrupted_uploads_tests;

#[cfg(test)]
#[path = "server_files_of_this_mac_stay_here_tests.rs"]
mod server_files_of_this_mac_stay_here_tests;

#[cfg(test)]
#[path = "server_connections_end_with_their_mac_tests.rs"]
mod server_connections_end_with_their_mac_tests;

#[cfg(test)]
#[path = "server_uploads_in_flight_tests.rs"]
mod server_uploads_in_flight_tests;

#[cfg(test)]
#[path = "server_get_file_streams_tests.rs"]
mod server_get_file_streams_tests;

#[cfg(test)]
#[path = "server_settings_stay_with_their_file_tests.rs"]
mod server_settings_stay_with_their_file_tests;

#[cfg(test)]
#[path = "server_hash_tree_errors_tests.rs"]
mod hash_tree_errors_tests;

#[cfg(test)]
#[path = "server_get_file_hides_what_exists_tests.rs"]
mod server_get_file_hides_what_exists_tests;

#[cfg(test)]
#[path = "server_library_paths_go_to_admins_only_tests.rs"]
mod server_library_paths_go_to_admins_only_tests;

#[cfg(test)]
#[path = "server_pairing_name_has_no_control_characters_tests.rs"]
mod server_pairing_name_has_no_control_characters_tests;

#[cfg(test)]
#[path = "server_hostile_peers_tests.rs"]
mod server_hostile_peers_tests;

#[cfg(test)]
#[path = "server_answers_of_calls_that_come_together_tests.rs"]
mod server_answers_of_calls_that_come_together_tests;

#[cfg(test)]
#[path = "server_device_copy_note_faults_tests.rs"]
mod server_device_copy_note_faults_tests;

#[cfg(test)]
#[path = "server_write_back_from_a_removed_copy_tests.rs"]
mod server_write_back_from_a_removed_copy_tests;

#[cfg(test)]
#[path = "server_no_server_path_goes_to_another_mac_tests.rs"]
mod server_no_server_path_goes_to_another_mac_tests;
