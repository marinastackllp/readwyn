use ryn_text::text;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs::{self, File, TryLockError};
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
    ApiError, ApiResult, Backend, ConnectedMacs, CoverSource, ErrorKind, GuestSees, Level,
    ListenAddress, PairingCode, ServerStatus, SpineSource, SyncDirection, Timestamp,
};
use ryn_core::Core;
use ryn_protocol::cpace::Role;
use ryn_protocol::keys::{self, HybridKey, PublicKey};
use ryn_protocol::local::{UnixListener, UnixStream};
use ryn_protocol::tls::{self, Exporter};
use ryn_protocol::wire::{
    Admission, Call, CallHead, Greeting, Hello, MAX_PICTURES, MacStatus, Opening, PROTOCOL,
    PairStep, RawReply, Reply, Standing, read_call_head, read_handshake_frame, write_frame,
    write_frame_from,
};
use ryn_store::Clock;
use serde::Serialize;

use crate::config::{self, ServerConfig};
use crate::limits::{Deadline, Gate, Ticket, Timeout, WriteStall};
use crate::macs::{Asked, Macs, PairError};
use crate::opds::apps::ReaderAppStore;
use crate::pairing;

/// A socket path must be shorter than 104 bytes. No other user can write into the folder of a long
/// path, so no other user can make a socket there first.
pub fn socket_path(app_support: &Path) -> PathBuf {
    let container = std::env::var_os("APP_SANDBOX_CONTAINER_ID")
        .and(std::env::var_os("HOME"))
        .map(PathBuf::from);
    socket_path_in(app_support, container.as_deref(), &user_socket_folder())
}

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

#[cfg(windows)]
pub fn user_socket_folder() -> PathBuf {
    std::env::temp_dir().join("readwyn-sockets")
}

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
        let result = file.try_lock();
        LibraryLock::of_try_lock(&path, file, result)
    }

    fn of_try_lock(
        path: &Path,
        file: File,
        result: Result<(), TryLockError>,
    ) -> ApiResult<Option<LibraryLock>> {
        match result {
            Ok(()) => Ok(Some(LibraryLock { _file: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(ryn_api::fault::io_error(path, &error)),
        }
    }
}

pub const SERVER_KEY_SECRET: &str = "server-identity";

struct KeyFault {
    message: String,
    damaged: bool,
}

impl KeyFault {
    fn of_store(error: String) -> KeyFault {
        log::warn!("the key of the server cannot be read or stored: {error}");
        let damaged = ryn_core::never_reads(&error);
        // The other errors of a store are for developers.
        let reason = if damaged || ryn_api::fault::is_file_fault(&error) {
            error
        } else {
            text!("core-secret-store-failed").to_owned()
        };
        KeyFault {
            message: text!("server-key-not-stored", reason = reason),
            damaged,
        }
    }
}

/// A stored key that does not parse stays: a newer version can have stored it.
fn server_key(core: &Core) -> (HybridKey, Option<KeyFault>) {
    let secrets = core.secrets();
    let stored = match secrets.get(SERVER_KEY_SECRET) {
        Ok(Some(text)) => text,
        Ok(None) => {
            let key = HybridKey::generate();
            match secrets.set_if_none(SERVER_KEY_SECRET, &key.secret()) {
                Ok(text) => text,
                Err(error) => return (key, Some(KeyFault::of_store(error))),
            }
        }
        Err(error) => return (HybridKey::generate(), Some(KeyFault::of_store(error))),
    };
    match HybridKey::from_secret(&stored) {
        Some(key) => (key, None),
        None => (
            HybridKey::generate(),
            Some(KeyFault {
                message: text!("server-key-unreadable").to_owned(),
                damaged: true,
            }),
        ),
    }
}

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

type EnableHook = Box<dyn Fn(bool) -> ApiResult<()> + Send + Sync>;

pub const HANDSHAKE_DEADLINE: std::time::Duration = std::time::Duration::from_secs(10);

/// A new connection to a full gate closes the oldest waiting one of the address with the most.
pub const MAX_HANDSHAKES: usize = 64;

/// The client opens at most 8 connections at once for thumbnails (`PARALLEL` in
/// `crates/ryn-client/src/files.rs`) and a few more: the limit is 4 times that.
pub const MAX_HANDSHAKES_PER_ADDRESS: usize = 32;

/// In bytes. A peer that has not signed in chooses the name. A real name has a few dozen
/// characters.
pub const MAX_MAC_NAME: usize = 1 << 10;

/// The client runs at most 16 calls at once (`MAX_CONNECTIONS` in `crates/ryn-client/src/conn.rs`):
/// the limit is twice that.
pub const MAX_CONNECTIONS_PER_MAC: usize = 32;

pub const UPLOAD_RESERVE_PERCENT: u64 = 5;

/// For each paired Mac. "Add books" uploads each book in its own folder: 10,000 are more than one
/// interrupted run of a large library leaves.
pub const MAX_REMOVED_UPLOADS: usize = 10_000;

/// For each paired Mac. A folder with a small file takes about 8 KB. "Add books" of 10,000 books
/// uploads each book in its own folder first.
pub const MAX_UPLOAD_FOLDERS: usize = 10_000;

/// In bytes. The upload folder and the name must stay within `PATH_MAX` (4,096 bytes on Linux).
pub const MAX_UPLOAD_NAME: usize = 1024;
/// The longest file name.
pub const MAX_UPLOAD_NAME_PART: usize = 255;

/// A file manager can start the app once for each selected file, all before the window reads the
/// status.
const MAX_SHOWS: usize = 100;

pub const SESSION_WRITE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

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

pub fn interrupted_upload() -> &'static str {
    text!("server-upload-interrupted")
}

pub use ryn_api::volume::VolumeSpace;

type SpaceSource = Box<dyn Fn(&Path) -> std::io::Result<VolumeSpace> + Send + Sync>;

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

#[cfg(unix)]
pub use ryn_api::volume::space as volume_space;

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

/// `write_frame` flushes after each frame, but the session decides when its answers go out.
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
    Local { same_user: bool },
    Network(SocketAddr),
}

#[derive(Debug, Clone)]
struct Session {
    /// `None` for the local app.
    mac: Option<String>,
    /// If the Mac ID pairs again with another key, the calls of this connection end.
    key: Option<PublicKey>,
}

#[derive(Default)]
struct SignedIn {
    next: u64,
    macs: HashMap<String, VecDeque<(u64, TcpStream)>>,
}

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
    fn tcp_address(&self) -> Option<SocketAddr> {
        match &self.wake {
            WakeAddress::Tcp(addr) => Some(*addr),
            WakeAddress::Unix(_) => None,
        }
    }

    fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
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
    key: HybridKey,
    tls: Arc<rustls::ServerConfig>,
    /// With a fault, `key` is a key of this run only: no device may see it.
    fault: Option<KeyFault>,
}

impl ServerIdentity {
    fn new(key: HybridKey, fault: Option<KeyFault>) -> ServerIdentity {
        let tls = tls::server_config(&key.ed25519_seed());
        ServerIdentity { key, tls, fault }
    }
}

/// The direction of the preview, or `None` for another call that writes.
type WriteCopy = (Option<SyncDirection>, PathBuf);

pub struct Server {
    core: Arc<Core>,
    identity: RwLock<Option<Arc<ServerIdentity>>>,
    making_identity: Mutex<()>,
    headless: std::sync::atomic::AtomicBool,
    app_support: PathBuf,
    uploads: PathBuf,
    clock: Arc<dyn Clock>,
    name: String,
    config: Mutex<ServerConfig>,
    config_error: Mutex<Option<ApiError>>,
    macs: Mutex<Macs>,
    tcp: Mutex<Option<Listening>>,
    unix: Mutex<Option<Listening>>,
    listen_error: Mutex<Option<String>>,
    shows: Mutex<VecDeque<ryn_api::ShowRequest>>,
    on_stop: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    on_enable: Mutex<Option<EnableHook>>,
    on_change: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    /// The SHA-256 of each file, before the server worked on it.
    device_copies: Mutex<HashMap<PathBuf, BTreeMap<String, String>>>,
    lock: Mutex<Option<LibraryLock>>,
    reader_apps: Mutex<ReaderAppStore>,
    opds: Mutex<Option<Listening>>,
    opds_error: Mutex<Option<String>>,
    opds_connections: Arc<std::sync::atomic::AtomicUsize>,
    opds_by_app: Arc<Mutex<HashMap<String, usize>>>,
    opds_generation: std::sync::atomic::AtomicU64,
    opds_waiting: Arc<Gate>,
    handshakes: Arc<Gate>,
    signed_in: Mutex<SignedIn>,
    device_previews: Mutex<HashMap<u64, (String, SyncDirection)>>,
    volume_space: Mutex<SpaceSource>,
    uploads_in_flight: Mutex<u64>,
    /// The Mac reads the changed files of a copy after the call, so the copy stays.
    write_copies: Mutex<HashMap<String, Vec<WriteCopy>>>,
    importing: Arc<Mutex<std::collections::HashSet<PathBuf>>>,
    removed_uploads: Mutex<HashMap<String, VecDeque<String>>>,
    upload_folders: Mutex<HashMap<PathBuf, usize>>,
    call_watch: Mutex<Option<CallWatch>>,
    command_host: bool,
    on_show: Mutex<Option<ShowHook>>,
    calls: Mutex<drain::Calls>,
    call_ended: parking_lot::Condvar,
    local_connections: std::sync::atomic::AtomicUsize,
    build: Mutex<String>,
    network_paused: AtomicBool,
    attached_networks: Mutex<AttachedNetworks>,
    network_watch: AtomicBool,
    handshake_deadline: Mutex<std::time::Duration>,
}

type AttachedNetworks = Arc<dyn Fn() -> Vec<crate::network_marks::Attached> + Send + Sync>;

type ShowHook = Box<dyn Fn(&[String]) + Send + Sync>;

type CallWatch = Box<dyn Fn(&Call) + Send + Sync>;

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

struct FileBody {
    file: File,
    len: u64,
}

type Answer = (RawReply, Option<FileBody>);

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

macro_rules! route_target {
    (host $server:ident $core:ident) => {
        $server
    };
    ($path:ident $server:ident $core:ident) => {
        $core
    };
}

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
        /// The caller checked the level.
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

mod dispatch;
mod drain;
mod files;
mod guest;
pub use drain::{Activity, DRAIN_LIMIT};
mod handshake;
mod listen;
mod network_watch;
mod reader_apps;
mod session;
mod uploads;
mod wire_names;

fn damaged_if_unparsed(
    error: &ApiError,
    file: ryn_api::DamagedFile,
) -> Option<ryn_api::DamagedFile> {
    (error.mark == Some(ryn_api::ErrorMark::FileDoesNotParse)).then_some(file)
}

fn forbidden(message: impl Into<String>) -> ApiError {
    ApiError::new(ErrorKind::Forbidden, message)
}

/// The answer "not found" must tell nothing about a place outside the roots.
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

fn ends_connection(reply: &RawReply) -> bool {
    matches!(reply, RawReply::Err(e)
        if e.kind == ErrorKind::Network
            || (e.kind == ErrorKind::NotConnected
                && e.message != ryn_api::fault::Fault::DeviceGone.message()))
}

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
    pub fn new(core: Arc<Core>, clock: Arc<dyn Clock>) -> ApiResult<Arc<Server>> {
        let app_support = core.paths().app_support.clone();
        let lock = LibraryLock::try_take(&app_support)?
            .ok_or_else(|| ApiError::other(text!("server-libraries-held")))?;
        Server::with_lock(core, clock, lock, config::mac_name())
    }

    pub fn with_lock(
        core: Arc<Core>,
        clock: Arc<dyn Clock>,
        lock: LibraryLock,
        name: String,
    ) -> ApiResult<Arc<Server>> {
        Server::build(core, clock, lock, name, false)
    }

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
        core.hold_libraries();
        core.continue_handed_sessions();
        // Not UI text: the name of a folder.
        let uploads = core.paths().cache_root.join("Server").join("uploads");
        // An import that the process before handed over still reads its upload folder. If the list
        // of these imports does not read, every folder stays.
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
        let macs = Macs::open(&app_support.join("macs.json"));
        let reader_apps = ReaderAppStore::open(&app_support.join("reader-apps.json"));
        core.ensure_a_library()?;
        core.continue_handed_jobs();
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
            shows: Mutex::new(VecDeque::new()),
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
            handshake_deadline: Mutex::new(HANDSHAKE_DEADLINE),
        });
        for (job, folder) in handed {
            server.watch_import(job, folder);
        }
        // The Keychain and the key generation stay off the start of the app. If no thread starts,
        // the first user of the key makes it.
        let making = server.clone();
        let _ = thread::Builder::new()
            .name("ryn-server-key".into())
            .spawn(move || {
                making.identity();
                if making.key_fault().is_some() {
                    making.changed();
                }
            });
        Ok(server)
    }

    fn identity(&self) -> Arc<ServerIdentity> {
        if let Some(identity) = self.identity.read().clone() {
            return identity;
        }
        let _making = self.making_identity.lock();
        if let Some(identity) = self.identity.read().clone() {
            return identity;
        }
        self.make_identity()
    }

    /// The caller holds `making_identity`.
    fn make_identity(&self) -> Arc<ServerIdentity> {
        let (key, fault) = server_key(&self.core);
        let identity = Arc::new(ServerIdentity::new(key, fault));
        *self.identity.write() = Some(identity.clone());
        identity
    }

    /// Only a step of the user reads the store again: each read can ask for the password of the
    /// store.
    fn identity_to_pair(&self) -> Arc<ServerIdentity> {
        let not_stored =
            |identity: &ServerIdentity| identity.fault.as_ref().is_some_and(|f| !f.damaged);
        let identity = self.identity();
        if !not_stored(&identity) || !self.holds_libraries() {
            return identity;
        }
        let making = self.making_identity.lock();
        let now = self.identity();
        if !not_stored(&now) {
            return now;
        }
        let identity = self.make_identity();
        drop(making);
        self.changed();
        identity
    }

    /// Does not wait for the thread that makes the key.
    fn key_fault(&self) -> Option<(String, bool)> {
        let identity = self.identity.read();
        let fault = identity.as_ref()?.fault.as_ref()?;
        Some((fault.message.clone(), fault.damaged))
    }

    pub fn core(&self) -> &Arc<Core> {
        &self.core
    }

    pub fn set_build(&self, build: &str) {
        *self.build.lock() = build.to_owned();
    }

    fn greeting_build(&self) -> String {
        self.build.lock().clone()
    }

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

    /// If the file did not read at the start, `config` holds only the defaults: the change goes on
    /// the values of the file.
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

    pub fn set_on_show(&self, f: impl Fn(&[String]) + Send + Sync + 'static) {
        *self.on_show.lock() = Some(Box::new(f));
    }

    pub fn is_command_host(&self) -> bool {
        self.command_host
    }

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
        let background = self.on_stop.lock().is_some() && !self.command_host;
        let networks = config::networks();
        let now = self.clock.now();
        let (listen_error, damaged) = self.listen_problem();
        let mut shows = self.shows.lock().clone();
        let show = shows.pop_back();
        let mut macs = self.macs.lock();
        let devices_unread = macs.unread().is_some();
        ServerStatus {
            enabled: config.enabled,
            running: true,
            name: self.name.clone(),
            addresses: if self.shares_network(&config) && !self.network_paused() && !devices_unread
            {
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
            show,
            earlier_shows: shows.into(),
            access_requests: macs.access_request_count(now),
            background,
            command_host: self.command_host.then(std::process::id),
            network_paused: self.network_paused(),
            damaged,
            devices_unread,
            guest_sees: config.guest_sees,
        }
    }

    fn listen_problem(&self) -> (Option<String>, Option<ryn_api::DamagedFile>) {
        if let Some(error) = self.listen_error.lock().clone() {
            return (Some(error), None);
        }
        if let Some(error) = self.config_error.lock().clone() {
            let damaged = damaged_if_unparsed(&error, ryn_api::DamagedFile::ServerSettings);
            return (Some(error.message), damaged);
        }
        if let Some(error) = self.macs.lock().unread() {
            return (
                Some(error.message.clone()),
                damaged_if_unparsed(error, ryn_api::DamagedFile::PairedDevices),
            );
        }
        match self.key_fault() {
            Some((message, damaged)) => (
                Some(message),
                damaged.then_some(ryn_api::DamagedFile::ServerKey),
            ),
            None => (None, None),
        }
    }

    pub fn request_show(&self, url: &str) {
        self.request_show_all(&[url.to_owned()]);
    }

    pub fn request_show_all(&self, urls: &[String]) {
        let Some((url, more)) = urls.split_first() else {
            return;
        };
        let mut shows = self.shows.lock();
        let id = shows.back().map_or(1, |s| s.id + 1);
        shows.push_back(ryn_api::ShowRequest {
            id,
            url: url.clone(),
            more: more.to_vec(),
            at: self.clock.now(),
        });
        while shows.len() > MAX_SHOWS {
            shows.pop_front();
        }
    }

    pub fn reset_damaged_file(self: &Arc<Self>, file: ryn_api::DamagedFile) -> ApiResult<()> {
        match file {
            ryn_api::DamagedFile::ServerSettings => self.reset_settings(),
            ryn_api::DamagedFile::ServerKey => self.reset_key(),
            ryn_api::DamagedFile::FolderAccess => self.core.reset_damaged_file(file),
            ryn_api::DamagedFile::PairedDevices => {
                let done = self.macs.lock().reset(self.clock.now());
                self.restart_protocol();
                self.changed();
                done
            }
            ryn_api::DamagedFile::ReaderApps => {
                let done = self.reader_apps.lock().reset(self.clock.now());
                self.restart_opds();
                self.changed();
                done
            }
        }
    }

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

    /// The damaged key goes aside before the new key replaces it: if the store refuses a step, the
    /// damaged key stays at its place.
    fn reset_key(&self) -> ApiResult<()> {
        if !self.holds_libraries() {
            return Err(ryn_core::libraries_closed());
        }
        let _making = self.making_identity.lock();
        let secrets = self.core.secrets();
        let text = match secrets.get(SERVER_KEY_SECRET) {
            Ok(Some(text)) if HybridKey::from_secret(&text).is_none() => Some(text),
            // `set` keeps it beside the new key.
            Err(error) if ryn_core::never_reads(&error) => None,
            Ok(_) => return Err(ApiError::invalid(text!("server-key-reset-reads"))),
            Err(error) => return Err(ApiError::other(error)),
        };
        if let Some(text) = text {
            let aside = self.free_damaged_name(secrets.as_ref())?;
            secrets.set(&aside, &text).map_err(ApiError::other)?;
        }
        let key = HybridKey::generate();
        secrets
            .set(SERVER_KEY_SECRET, &key.secret())
            .map_err(ApiError::other)?;
        *self.identity.write() = Some(Arc::new(ServerIdentity::new(key, None)));
        self.changed();
        Ok(())
    }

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

    /// A process that ends right after the start could cut the write of the key.
    pub fn wait_for_key(&self) {
        let _ = self.identity();
    }

    pub fn release(&self) {
        self.drain();
        // The key is stored before another server can hold the libraries: that server could else
        // store another key.
        let _ = self.identity();
        self.stop();
        self.macs.lock().close();
        self.reader_apps.lock().close();
        self.close_connections();
        self.core.release_libraries();
        // A change of the settings that runs ends before the lock goes.
        let _config = self.config.lock();
        *self.lock.lock() = None;
    }

    pub fn holds_libraries(&self) -> bool {
        self.lock.lock().is_some()
    }

    fn change_config<T>(
        self: &Arc<Self>,
        change: impl FnOnce(&mut ServerConfig) -> T,
    ) -> ApiResult<T> {
        self.set_config(&[], change)
    }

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

    /// Works also after the release: the switch writes the setting back if the background server
    /// does not start.
    pub fn save_enabled(self: &Arc<Self>, on: bool) -> ApiResult<()> {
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
            self.close_connections();
        }
        self.changed();
        Ok(())
    }

    /// This is no choice of the user, so the shared networks stay as they are.
    pub fn turn_on_again(&self) -> ApiResult<()> {
        let mut config = self.config.lock();
        self.write_config(&mut config, &["/enabled".to_owned()], |config| {
            config.enabled = true;
        })
    }

    pub fn set_enabled(self: &Arc<Self>, on: bool) -> ApiResult<()> {
        if self.command_host {
            return Err(ApiError::invalid(text!("server-command-host-no-network")));
        }
        if let Some(f) = self.on_enable.lock().as_ref() {
            f(on)?;
        }
        self.save_enabled(on)
    }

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
            // A connection of the old listener can come from a network that the new address no
            // longer reaches.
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

    pub fn new_pairing_code(&self, level: Level) -> ApiResult<PairingCode> {
        let config = self.config();
        if !self.shares_network(&config) {
            return Err(ApiError::invalid(text!("server-turn-on-to-connect")));
        }
        if self.network_paused() {
            return Err(ApiError::invalid(text!("server-sharing-paused")));
        }
        if let Some(error) = self.macs.lock().unread() {
            return Err(error.clone());
        }
        if let Some(fault) = &self.identity_to_pair().fault {
            return Err(ApiError::other(fault.message.clone()));
        }
        let addresses = config::addresses(&config.listen, config.port, &config::networks());
        Ok(self
            .macs
            .lock()
            .pairing_code(level, self.clock.now(), &self.name, addresses))
    }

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

    pub fn set_mac_level(&self, id: &str, level: Level) -> ApiResult<()> {
        let result = self.macs.lock().set_level(id, level);
        self.changed();
        result
    }

    pub fn remove_mac(&self, id: &str) -> ApiResult<()> {
        let result = self.macs.lock().remove(id);
        if result.is_ok() {
            self.close_signed_in(Some(id));
        }
        self.changed();
        result
    }

    fn close_connections(&self) {
        // The handshakes first: a connection signs in before it leaves their gate.
        self.handshakes.close_all();
        self.close_signed_in(None);
    }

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
        let guest_sees = self.config().guest_sees;
        self.macs
            .lock()
            .standing(id, self.clock.now())
            .map(|standing| Standing {
                guest_sees,
                ..standing
            })
            .ok_or_else(|| {
                ApiError::new(
                    ErrorKind::NotConnected,
                    text!("server-removed-this-mac", name = self.name.as_str()),
                )
            })
    }
}

fn hash_tree(root: &Path) -> Result<BTreeMap<String, String>, (PathBuf, std::io::Error)> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_owned()];
    // A file that does not read is an error: if it looked gone, the write-back would remove it from
    // the e-reader.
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

fn hash_file(path: &Path) -> std::io::Result<String> {
    ryn_hash::sha256_hex_of(File::open(path)?)
}

fn name_on_disk(name: &str, windows: bool) -> String {
    let held =
        name.len() <= MAX_UPLOAD_NAME_PART && (!windows || ryn_device::files::windows_holds(name));
    if held || matches!(name, "" | "." | "..") || name.contains(['/', '\0']) {
        return name.to_owned();
    }
    let clean = |part: &str| {
        // A book without a title gets its title from the name of the file.
        ryn_device::files::sanitize_component(&ryn_api::file_name::of_title(part, ' '))
    };
    match name.rsplit_once('.') {
        Some((stem, extension))
            if matches!(extension.len(), 1..=16) && !extension.contains(' ') =>
        {
            format!("{}.{}", clean(stem), clean(extension))
        }
        _ => clean(name),
    }
}

fn upload_path(root: &Path, name: &str, dir: Option<&str>) -> ApiResult<PathBuf> {
    let not_plain = |name: &str| {
        ApiError::invalid(text!(
            "server-not-a-plain-file-name",
            name = shown_upload_name(name)
        ))
    };
    let too_long = |name: &str| {
        ApiError::invalid(text!(
            "server-file-name-too-long",
            name = shown_upload_name(name)
        ))
    };
    if name.contains('\0') {
        return Err(not_plain(name));
    }
    if name.len() > MAX_UPLOAD_NAME {
        return Err(too_long(name));
    }
    // The names in a folder stay exact: the databases of calibre and the e-readers find the files
    // by them.
    let name = match dir {
        Some(_) => name.to_owned(),
        None => name_on_disk(name, cfg!(windows)),
    };
    let mut relative = PathBuf::new();
    for component in Path::new(&name).components() {
        match component {
            std::path::Component::Normal(part) if part.len() <= MAX_UPLOAD_NAME_PART => {
                relative.push(part)
            }
            std::path::Component::Normal(part) => return Err(too_long(&part.to_string_lossy())),
            _ => return Err(not_plain(&name)),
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

#[cfg(test)]
#[path = "server_upload_names_tests.rs"]
mod server_upload_names_tests;

#[cfg(test)]
#[path = "server_stops_without_its_address_tests.rs"]
mod server_stops_without_its_address_tests;

#[cfg(test)]
#[path = "server_library_lock_faults_tests.rs"]
mod server_library_lock_faults_tests;
