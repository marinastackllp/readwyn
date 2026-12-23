//! The app's backend: the libraries of one server, and the settings of this Mac.
//!
//! [`Client`] implements [`Backend`] for the UI. It sends each library call to the server
//! that the app shows: the server of this Mac (in the app, or the background server
//! through its Unix socket), or the server of another Mac: the libraries, the books and
//! their files, the reading data, the highlights and notes, the bookmarks, My Words, the
//! reading services, and the language and voice of each book.
//!
//! These calls go to the local `Core` of this Mac, so they belong to each Mac:
//!
//! - The theme, the reader settings, and the fonts that the reader added.
//! - A book file from the desktop outside the libraries.
//! - Dictionary lookup (with `words_saved` from the server for the saved state), and the
//!   dictionaries with their order and their downloads: each Mac downloads Open English
//!   WordNet for itself.
//! - Speech (with the speech tag of the book from the server) and the list of voices:
//!   speech plays on the Mac where the user reads, with its voices, and a Mac without the
//!   voice of the book uses its closest voice.
//! - The detection of devices, the device options (the defaults and the options of each
//!   device), the setting "When an e-reader connects", eject, and the folder of the device
//!   backups.
//! - The settings of the 3D library (the look speed, the card of the controls, and the
//!   tier of each library).
//! - The check for a new version on Linux. The version and the system of the server come
//!   from its greeting.
//!
//! The devices of the libraries (`KnownDevices`) and the files of a book on a device
//! (`BookDevicePaths`) come from the server without the device. The client marks the
//! devices that are connected to this Mac, and finds the book files on them.

use ryn_text::text;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::{Mutex, RwLock};
use ryn_api::calls::*;
use ryn_api::fault::is_file_fault;
use ryn_api::*;
use ryn_core::{Core, SecretStore};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{MacStatus, Standing};
use ryn_server::{LibraryLock, Server};
use serde::{Deserialize, Serialize};

use crate::conn::{
    Asked, Endpoint, Failure, Identity, KeyCheck, Link, PairedKey, Pinned, Pool, only, pin_check,
};
use crate::device::{BookFiles, DeviceCopy};
use crate::offline::{Offline, OpenReading, Queued};
use crate::wired::Wired;

/// Starts and stops the background server: a login item of the app.
pub trait Agent: Send + Sync {
    /// Registers the background server with macOS and starts it.
    fn register(&self) -> ApiResult<()>;
    /// Unregisters the background server. macOS stops it.
    fn unregister(&self) -> ApiResult<()>;
    /// True if macOS has the background server and starts it, for example at login. The
    /// app then waits for it, so the two do not race for the libraries.
    fn is_loaded(&self) -> bool {
        false
    }
}

/// An agent that cannot start a background server, for tests and for a build outside
/// an app bundle.
pub struct NoAgent;

impl Agent for NoAgent {
    fn register(&self) -> ApiResult<()> {
        Err(ApiError::other(text!("client-server-needs-app")))
    }

    fn unregister(&self) -> ApiResult<()> {
        Ok(())
    }
}

/// The server of this Mac, as the app reaches it.
pub enum Host {
    /// The app holds the libraries: Readwyn server is off, so the app took the lock and runs
    /// the server in the app, with the Unix socket only. Library calls go to `Core`
    /// directly, so the default setup is as fast as without a server.
    InProcess(Arc<Server>),
    /// The background server holds them (Readwyn server is on); the app talks to it through
    /// the Unix socket.
    Socket(Arc<Wired>),
}

/// A check of the proof of a server, boxed: a pairing checks one of two ways.
type ProofCheck<'a> =
    Box<dyn Fn(&ryn_protocol::wire::ServerProof, bool) -> Result<(), Failure> + 'a>;

struct Remote {
    wired: Arc<Wired>,
    server_id: String,
    server_name: String,
}

/// The copy of the device that a sync preview through another Mac read, until a sync
/// applies.
struct PreviewCopy {
    preview: u64,
    direction: SyncDirection,
    mount: PathBuf,
    copy: DeviceCopy,
}

/// A pairing in progress with another Mac.
#[derive(Clone)]
struct Pending {
    address: String,
    endpoint: Endpoint,
    /// The key of a request that waits for Allow.
    key: Option<HybridKey>,
    asked: Option<Asked>,
}

/// `connection.json`: the server that the app shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct ConnectionFile {
    target: Target,
    server_id: Option<String>,
    server_name: Option<String>,
    level: Option<Level>,
    /// The address of the Mac that this Mac asked to pair, while the request waits. The
    /// key of the request is in the Keychain (`pending-key:<address>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    waiting: Option<String>,
}

/// The bit of the ID of a job of the local `Core` among the jobs of another server
/// (`Client::jobs`). A core counts its jobs from 1.
const LOCAL_JOB: u64 = 1 << 62;

pub struct Client {
    local: Arc<Core>,
    identity: Identity,
    secrets: Arc<dyn SecretStore>,
    agent: Arc<dyn Agent>,
    host: RwLock<Host>,
    /// Held while the libraries move: while the app gives them to the background server,
    /// and while it takes them back, so that only one thread does it. Another thread that
    /// needs the libraries back waits, then finds `Host::InProcess` and continues. Without
    /// the mutex, the switch waits 20 s for a lock that its own process holds. A call of the
    /// window for the server itself also holds it (`Client::server_call`). The window keeps
    /// its calls during a switch: a call that meets the network error of the release goes to
    /// the host that the switch gives (`Client::recovered_host`). A call of a device or of
    /// the speech that reads the core of the app directly fails with that error during the
    /// switch, and the user tries again.
    taking_back: Mutex<()>,
    remote: RwLock<Option<Remote>>,
    pending: Mutex<Option<Pending>>,
    state: Mutex<Connection>,
    offline: Arc<Offline>,
    /// The copy of the device of the last sync preview of each direction of one device,
    /// until a sync applies: the review shows the other direction again without a new
    /// read of the device (`crates/ryn-device-sync/src/device_sync.rs`).
    device_copies: Mutex<Vec<PreviewCopy>>,
    /// The device of the last sync preview: the apply writes to it.
    preview_mount: Mutex<Option<PathBuf>>,
    /// The error of the read of `connection.json` (or of the key that it names) at the
    /// start, while the file does not read: for example, another program holds it. Each
    /// call that needs the libraries that the app shows reads the file again first
    /// ([`Client::restored`]).
    unrestored: Mutex<Option<ApiError>>,
    /// The largest name, in bytes of UTF-8, that a device copy holds
    /// (`ryn_device::files::MAX_NAME_BYTES`; [`Client::set_copy_name_limit`]).
    copy_name_limit: std::sync::atomic::AtomicUsize,
    /// The books whose queued changes the other Mac refused for good, until
    /// [`ServerCalls::take_refused_books`] takes them: one entry for each book, in the
    /// order of its first refused change.
    refused: Mutex<Vec<RefusedBook>>,
    /// How the client finds the process that holds the libraries after the holder went
    /// away ([`Client::set_host_finder`]). `None` for the app: it connects again, or holds
    /// the libraries itself.
    host_finder: Mutex<Option<HostFinder>>,
}

/// Finds the process that holds the libraries, through its socket: `readwyn-cli` connects
/// to the app, or starts the command host.
pub type HostFinder = Box<dyn Fn() -> ApiResult<Arc<Wired>> + Send + Sync>;

fn secret_name(server_id: &str) -> String {
    // Not UI text: a key of the keychain.
    format!("server-key:{server_id}")
}

/// The Keychain item `server-key:<server_id>`: the key of this Mac for the server (`mac`:
/// its type and the seed of each part, in the form of `server-identity`) and the pinned key
/// of the server (`server`: `key`, the type and both public parts, and `name`, the name of
/// the server), in one item. The pin lives and goes with the key of this Mac: a Mac without
/// its key pairs again, and the new pairing writes a new item. The client deletes the
/// item only when the user forgets that server: "Forget <name>…" on a connection that the
/// pin of that server refused. Disconnect keeps the item.
#[derive(Serialize, Deserialize)]
struct KeyItem {
    mac: serde_json::Value,
    server: Pinned,
}

/// The Keychain item `pending-key:<address>`: the key of a request to pair that waits
/// (`mac`), and, once the server took the request, the ID of the server (`server_id`), the
/// key and the name of the server as in [`KeyItem`] (`server`), and the pairing number
/// (`number`). After Allow, the client moves the key and the pin to `server-key:<server_id>`
/// and deletes this item.
#[derive(Serialize, Deserialize)]
struct PendingItem {
    mac: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    server_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    server: Option<Pinned>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    number: Option<String>,
}

fn key_value(key: &HybridKey) -> serde_json::Value {
    serde_json::from_str(&key.secret()).expect("the secret text is JSON")
}

fn key_of_value(value: &serde_json::Value) -> Option<HybridKey> {
    HybridKey::from_secret(&value.to_string())
}

impl PendingItem {
    fn parse(text: &str) -> Option<(HybridKey, Option<Asked>)> {
        let item: PendingItem = serde_json::from_str(text).ok()?;
        let key = key_of_value(&item.mac)?;
        let asked = match (item.server_id, item.server, item.number) {
            (Some(server_id), Some(pinned), Some(number)) => Some(Asked {
                number,
                server_id,
                pinned,
            }),
            _ => None,
        };
        Some((key, asked))
    }

    fn text(key: &HybridKey, asked: Option<&Asked>) -> String {
        serde_json::to_string(&PendingItem {
            mac: key_value(key),
            server_id: asked.map(|a| a.server_id.clone()),
            server: asked.map(|a| a.pinned.clone()),
            number: asked.map(|a| a.number.clone()),
        })
        .expect("a `PendingItem` has only strings and JSON values")
    }
}

/// The key of this Mac for the server that took the request to pair `asked` with the key
/// `mac`, once its owner allowed it.
fn paired_as_asked(mac: Option<HybridKey>, asked: Option<Asked>) -> Option<PairedKey> {
    let asked = asked?;
    Some(PairedKey {
        server_id: asked.server_id,
        mac: mac?,
        pinned: asked.pinned,
    })
}

fn pending_secret_name(address: &str) -> String {
    // Not UI text: a key of the keychain.
    format!("pending-key:{address}")
}

/// The message of the state "Unreachable" of the other Mac `name` after a network error
/// with the message `error`: the message of a fault of the network if the error has one (a
/// portal of a hotel network, a network without a name service, a connection that was
/// lost), else "Can't reach <name>."
fn unreachable_message(error: &str, name: &str) -> String {
    let faults = [
        ryn_api::fault::Fault::NetworkLost,
        ryn_api::fault::Fault::NetworkSlow,
        ryn_api::fault::Fault::NetworkOffline,
        ryn_api::fault::Fault::NetworkPortal,
    ];
    if faults.iter().any(|fault| fault.message() == error) {
        error.to_owned()
    } else {
        text!("client-cant-reach", name = name)
    }
}

/// The message of the connection after a flush of the queue of changes with `result`, from
/// the message `message` before it. A fault of this computer that stopped the flush (the
/// error kind `Io`: the server refuses no change with an error of the flush) is the
/// message, so the user reads why the changes still wait. A flush that works removes the
/// message of such a fault. A network error and every other message stay as
/// [`Client::note`] gives them.
fn flush_message(message: Option<String>, result: &ApiResult<()>) -> Option<String> {
    // A change of a newer version of the app stops the flush too: it waits in the queue
    // (`Offline::flush`), and its message shows until a flush works.
    let newer = text!("client-queue-newer");
    match result {
        Err(error) if error.kind == ErrorKind::Io || error.message == newer => {
            Some(error.message.clone())
        }
        Ok(())
            if message
                .as_deref()
                .is_some_and(|m| is_file_fault(m) || m == newer) =>
        {
            None
        }
        _ => message,
    }
}

/// `connection.json` as it reads: a byte order mark of UTF-8 in front of it is not part of
/// it, as in the other files of the app (`ryn_parse::bytes::without_utf8_bom`).
fn parse_connection(bytes: &[u8]) -> serde_json::Result<ConnectionFile> {
    serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(bytes))
}

/// The error of a write of `connection.json` at `path` that failed with `error`. On
/// Windows, a rename over a file that another program holds without sharing gives "access
/// denied". An open of the file then gives the sharing violation: the error is
/// `fault-file-in-use`, not `fault-no-access`, so the user knows what to do.
fn save_error(path: &Path, error: &std::io::Error) -> ApiError {
    use ryn_api::fault::Fault;
    if Fault::of_io(path, error) == Some(Fault::NoAccess)
        && let Err(open) = fs::File::open(path)
        && Fault::of_io(path, &open) == Some(Fault::FileInUse)
    {
        return Fault::FileInUse.error();
    }
    ryn_api::fault::io_error(path, error)
}

/// True if a row of the list shows another reading than the row of the kept copy: the
/// progress, the last reading, or the status.
fn row_reading_changed(kept: &BookRow, row: &BookRow) -> bool {
    kept.percent_read != row.percent_read
        || kept.last_read != row.last_read
        || kept.status != row.status
}

/// True if the details show another reading than the details of the kept copy: also the
/// time read, which changes with a reading that stays in one percent.
fn reading_changed(kept: &BookDetail, detail: &BookDetail) -> bool {
    row_reading_changed(&kept.row, &detail.row)
        || kept.time_spent_seconds != detail.time_spent_seconds
}

impl Client {
    pub fn new(
        local: Arc<Core>,
        host: Host,
        identity: Identity,
        secrets: Arc<dyn SecretStore>,
        agent: Arc<dyn Agent>,
    ) -> Client {
        // Not UI text: the name of a folder.
        let offline = Arc::new(Offline::new(local.paths().app_support.join("Offline")));
        // The temporary files that a stopped process left in the offline files and in the
        // file caches of every server go, also of a server that the app does not show.
        offline.sweep_all();
        // Not UI text: the name of a folder.
        crate::files::sweep_caches(&local.paths().cache_root.join("Remote"));
        let client = Client {
            state: Mutex::new(Connection::this_mac(identity.mac_name.clone())),
            local,
            identity,
            secrets,
            agent,
            host: RwLock::new(host),
            taking_back: Mutex::new(()),
            remote: RwLock::new(None),
            pending: Mutex::new(None),
            offline,
            device_copies: Mutex::new(Vec::new()),
            preview_mount: Mutex::new(None),
            unrestored: Mutex::new(None),
            copy_name_limit: std::sync::atomic::AtomicUsize::new(ryn_device::files::MAX_NAME_BYTES),
            refused: Mutex::new(Vec::new()),
            host_finder: Mutex::new(None),
        };
        if let Err(error) = client.restore() {
            *client.unrestored.lock() = Some(error);
        }
        client
    }

    /// Gives the device copies a lower limit of a name than the file system of this
    /// computer has, for tests: a test folder cannot hold a name over
    /// `ryn_device::files::MAX_NAME_BYTES`, so a name over the lower limit stands for a
    /// long name of a FAT volume (`DeviceCopy::make_limited`).
    pub fn set_copy_name_limit(&self, bytes: usize) {
        self.copy_name_limit
            .store(bytes, std::sync::atomic::Ordering::Relaxed);
    }

    /// Sets how the client finds the process that holds the libraries after the holder
    /// went away. With a finder, the client never takes the libraries itself: a command of
    /// `readwyn-cli` is always a client of the app or of the command host.
    pub fn set_host_finder(&self, finder: HostFinder) {
        *self.host_finder.lock() = Some(finder);
    }

    fn connection_file(&self) -> PathBuf {
        self.local.paths().app_support.join("connection.json")
    }

    /// Shows the server of the last session again. The connection opens at the first
    /// call: the app does not wait for another Mac at its start. A file that is not there
    /// shows this Mac. A file or a key that does not read (another program holds it, a disk
    /// error, no permission), and a file that does not parse (a newer version wrote it, or
    /// it is damaged), are the error of the call, and nothing changes: the caller keeps the
    /// error ([`Client::restored`]), so the app does not show this Mac as if the user made
    /// no choice, and the file stays as it is.
    fn restore(&self) -> ApiResult<()> {
        let path = self.connection_file();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(ryn_api::fault::io_error(&path, &error)),
        };
        let Ok(file) = parse_connection(&bytes) else {
            return Err(ryn_core::config::unreadable_file_error(&path));
        };
        if let Some(address) = &file.waiting {
            return self.restore_waiting(address, &file);
        }
        let (Target::AnotherMac { address }, Some(server_id)) = (&file.target, &file.server_id)
        else {
            return Ok(());
        };
        let Ok(endpoint) = Endpoint::tcp(address) else {
            return Ok(());
        };
        let name = file.server_name.clone().unwrap_or_else(|| address.clone());
        // A store of secrets that does not read is no Mac without a key.
        self.secret_fault(&secret_name(server_id))?;
        // Without its key (after a reinstall, or a new signature that the Keychain
        // refused), this Mac cannot prove that it paired: it pairs again, and shows its
        // own libraries until then.
        let Some(key) = self.key_of(server_id) else {
            *self.pending.lock() = Some(Pending {
                address: address.clone(),
                endpoint,
                key: None,
                asked: None,
            });
            self.set_state(self.remote_connection(
                address,
                LinkState::NeedsPairing,
                &name,
                None,
                None,
            ));
            return Ok(());
        };
        let pool = Pool::new(endpoint, self.identity.clone(), Some(key));
        *self.remote.write() = Some(Remote {
            wired: Arc::new(Wired::remote(pool, self.remote_cache(server_id))),
            server_id: server_id.clone(),
            server_name: name.clone(),
        });
        self.offline.set_server(Some(server_id));
        *self.state.lock() = Connection {
            target: file.target.clone(),
            state: LinkState::Connected,
            name,
            level: file.level,
            message: None,
            asked_for: None,
            headless: false,
            pairing_number: None,
            sent_nothing: false,
            refused_pin: None,
        };
        Ok(())
    }

    fn restore_waiting(&self, address: &str, file: &ConnectionFile) -> ApiResult<()> {
        self.secret_fault(&pending_secret_name(address))?;
        let (Some((key, asked)), Ok(endpoint)) = (self.pending_of(address), Endpoint::tcp(address))
        else {
            return Ok(());
        };
        let number = asked.as_ref().map(|a| a.number.clone());
        *self.pending.lock() = Some(Pending {
            address: address.to_owned(),
            endpoint,
            key: Some(key),
            asked,
        });
        let name = file
            .server_name
            .clone()
            .unwrap_or_else(|| address.to_owned());
        self.set_state(Connection {
            pairing_number: number,
            ..self.remote_connection(address, LinkState::Waiting, &name, None, None)
        });
        Ok(())
    }

    /// Reads `connection.json` again if its read at the start failed ([`Client::restore`]).
    /// Each call that needs the libraries that the app shows calls this first. While the
    /// file does not read, the call fails with the error of the read and changes nothing.
    /// Once the file reads, the app shows the choice of the file.
    fn restored(&self) -> ApiResult<()> {
        let mut unrestored = self.unrestored.lock();
        if unrestored.is_none() {
            return Ok(());
        }
        let result = self.restore();
        *unrestored = result.as_ref().err().cloned();
        result
    }

    /// The error of a read of the item `name` of the store of secrets, if the error is a
    /// fault of a file of this computer ([`ryn_api::fault::FILE_FAULTS`]): for example,
    /// another program holds `secrets.json`. Every other error of the store reads as no
    /// item, as before.
    fn secret_fault(&self, name: &str) -> ApiResult<()> {
        match self.secrets.get(name) {
            Err(message) if is_file_fault(&message) => Err(ApiError::new(ErrorKind::Io, message)),
            _ => Ok(()),
        }
    }

    /// Writes the state of the connection to `connection.json` ([`Client::write_connection`]).
    fn save_connection(&self) -> ApiResult<()> {
        let state = self.state.lock().clone();
        let file = {
            let remote = self.remote.read();
            let waiting = (state.state == LinkState::Waiting)
                .then(|| self.pending.lock().as_ref().map(|p| p.address.clone()))
                .flatten();
            ConnectionFile {
                target: state.target.clone(),
                server_id: remote.as_ref().map(|r| r.server_id.clone()),
                server_name: remote
                    .as_ref()
                    .map(|r| r.server_name.clone())
                    .or_else(|| waiting.as_ref().map(|_| state.name.clone())),
                level: state.level,
                waiting,
            }
        };
        self.write_connection(&file)
    }

    /// Writes `file` to `connection.json` in one step (`ryn_api::fs_temp::replace`): a
    /// fault leaves the file of the last choice, never a part of a file. The app folder is
    /// not made again: the core made it at its start, and a folder that is gone gives its
    /// fault. A new choice of the server goes through this before the app changes what it
    /// shows ([`Client::connected`], [`Client::use_this_mac`]): a choice that the file
    /// cannot keep changes nothing. A pairing that the file cannot keep keeps its key in the
    /// Keychain: the next connection to the address needs no code. The key of a request to
    /// pair goes only after the file kept the connection.
    fn write_connection(&self, file: &ConnectionFile) -> ApiResult<()> {
        self.write_connection_set(file, &[])
    }

    /// [`Client::write_connection`] with the values that the user set (`set`, JSON
    /// pointers): they go into the file, also when this version read the same value in
    /// place of a value of a newer version (`ryn_core::kept_json`).
    fn write_connection_set(&self, file: &ConnectionFile, set: &[String]) -> ApiResult<()> {
        let path = self.connection_file();
        // The keys of a newer version stay (`ryn_core::kept_json`).
        let json = ryn_core::kept_json::bytes_over(
            &path,
            file,
            ryn_core::kept_json::Lists::default(),
            set,
        )
        .expect("a `ConnectionFile` has only strings and enums");
        ryn_api::fs_temp::replace(&path, &json).map_err(|e| save_error(&path, &e))
    }

    /// The file cache of the server `server_id`: always one folder inside
    /// `<cache_root>/Remote`. The server ID comes from the other Mac (and from
    /// `connection.json`), so it goes through [`ryn_api::id_folder_name`] first: an absolute
    /// ID or an ID with `..` must not move the cache out of `Remote`.
    fn remote_cache(&self, server_id: &str) -> PathBuf {
        self.local
            .paths()
            .cache_root
            // Not UI text: the name of a folder.
            .join("Remote")
            .join(ryn_api::id_folder_name(server_id))
            .join("files")
    }

    /// The key of this Mac for the server `server_id`, with the pinned key of that
    /// server: the Keychain item `server-key:<server_id>`.
    fn key_of(&self, server_id: &str) -> Option<PairedKey> {
        let text = self.secrets.get(&secret_name(server_id)).ok().flatten()?;
        let item: KeyItem = serde_json::from_str(&text).ok()?;
        Some(PairedKey {
            server_id: server_id.to_owned(),
            mac: key_of_value(&item.mac)?,
            pinned: item.server,
        })
    }

    fn pinned_of(&self, server_id: &str) -> Option<Pinned> {
        self.key_of(server_id).map(|key| key.pinned)
    }

    fn store_key(&self, key: &PairedKey) -> ApiResult<()> {
        let item = KeyItem {
            mac: key_value(&key.mac),
            server: key.pinned.clone(),
        };
        let text =
            serde_json::to_string(&item).expect("a `KeyItem` has only strings and JSON values");
        self.secrets
            .set(&secret_name(&key.server_id), &text)
            .map_err(ApiError::other)
    }

    /// The key of the request to pair that waits at `address`, with its pairing number
    /// and the key of the server once the server took it: `pending-key:<address>`.
    fn pending_of(&self, address: &str) -> Option<(HybridKey, Option<Asked>)> {
        let text = self
            .secrets
            .get(&pending_secret_name(address))
            .ok()
            .flatten()?;
        PendingItem::parse(&text)
    }

    pub fn local(&self) -> &Arc<Core> {
        &self.local
    }

    pub fn in_process(&self) -> Option<Arc<Server>> {
        match &*self.host.read() {
            Host::InProcess(server) => Some(server.clone()),
            Host::Socket(_) => None,
        }
    }

    fn host_backend(&self) -> Arc<dyn Backend> {
        backend_of(&self.host.read())
    }

    /// True if the libraries that the app shows are not the libraries of the local `Core`:
    /// they are on another computer, or the background server holds them.
    fn libraries_are_elsewhere(&self) -> bool {
        self.remote_wired().is_some() || self.in_process().is_none()
    }

    fn remote_wired(&self) -> Option<Arc<Wired>> {
        self.remote.read().as_ref().map(|r| r.wired.clone())
    }

    /// The jobs of the local `Core`, each with [`LOCAL_JOB`] in its ID.
    fn local_jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        let mut jobs = self.local.jobs()?;
        for job in &mut jobs {
            job.id.0 |= LOCAL_JOB;
        }
        Ok(jobs)
    }

    /// The business logic of the server that the app shows.
    fn libraries_backend(&self) -> Arc<dyn Backend> {
        match self.remote_wired() {
            Some(wired) => wired,
            None => self.host_backend(),
        }
    }

    /// Runs a call on the server that the app shows, and follows the state of the
    /// connection: a network error makes the other Mac unreachable, and a removal ends
    /// the connection. A `connection.json` that did not read is read again first
    /// ([`Client::restored`]).
    fn lib<T>(&self, f: impl Fn(&dyn Backend) -> ApiResult<T>) -> ApiResult<T> {
        self.restored()?;
        // The kind of the host and the backend come from one read: a switch between two
        // reads would judge the result of a socket as a result of this process.
        let (remote, socket, backend) = match self.remote_wired() {
            Some(wired) => (Some(wired.clone()), false, wired as Arc<dyn Backend>),
            None => {
                let host = self.host.read();
                (None, matches!(&*host, Host::Socket(_)), backend_of(&host))
            }
        };
        let result = f(backend.as_ref());
        if let Some(wired) = remote {
            self.note(&wired, &result);
        } else if matches!(&result, Err(e) if e.kind == ErrorKind::Network)
            && let Some(holder) = self.recovered_host()
            && runs_again(&result, socket)
        {
            // The libraries moved: the call goes to the process that holds them now.
            return f(holder.as_ref());
        }
        result
    }

    /// Removes the audiobooks of this computer whose book or library `b` no longer has.
    fn remove_gone_audiobooks(&self, b: &dyn Backend, library: &LibraryId) {
        let listening = self.local.listening();
        listening.remove_gone_audiobooks(&*self.local, b, library);
    }

    /// Runs a call of an e-reader of this Mac on the server of this Mac. If another process
    /// holds the libraries and the connection to it is lost, that process stopped (it
    /// quit, or the background server stopped): the app holds the libraries again
    /// ([`Client::recover_host`]) and runs the call once more, if the call did not reach
    /// that process ([`runs_again`]). The stopped process kept the preview of a sync: an
    /// apply after it gives `core-sync-out-of-date`, so no change of the stopped process is
    /// applied twice.
    fn on_host<T>(&self, f: impl Fn(&Host) -> ApiResult<T>) -> ApiResult<T> {
        self.on_host_with(false, f)
    }

    /// [`Client::on_host`] for a call of the server of this Mac itself; `no_switch` holds
    /// off a switch "Readwyn server" while each run of `f` lasts ([`Client::server_call`]).
    /// The lock is free while the app takes the libraries back.
    fn on_host_with<T>(&self, no_switch: bool, f: impl Fn(&Host) -> ApiResult<T>) -> ApiResult<T> {
        let run = || {
            let _no_switch = no_switch.then(|| self.taking_back.lock());
            let host = self.host.read();
            (f(&host), matches!(&*host, Host::Socket(_)))
        };
        let (result, socket) = run();
        if socket
            && matches!(&result, Err(e) if e.kind == ErrorKind::Network)
            && self.recover_host()
            && runs_again(&result, socket)
        {
            return run().0;
        }
        result
    }

    /// After the background server stopped (for example from its menu bar icon): the
    /// app connects to it again if it runs, else it holds the libraries itself. True if
    /// the server of this Mac can be reached again. A call of the window that failed with a
    /// network error comes here; it runs again on the libraries that the client took back
    /// only if it did not reach the background server (`runs_again`). A call whose answer
    /// was lost fails with `fault-network-lost`: the server may have done it.
    pub fn recover_host(&self) -> bool {
        self.recovered_host().is_some()
    }

    /// The process that holds the libraries of this Mac after a call met a network
    /// error, if the libraries moved:
    /// - While the switch "Readwyn server" gives them to the background server, the core
    ///   of the app refuses each call (`Core::release_libraries`): the call goes to the
    ///   background server as soon as its socket opens, or to the host that the switch
    ///   leaves when it ends. It never writes a library from the app. If no switch runs and
    ///   the app still does not hold the libraries, the call fails with the error.
    /// - After the background server stopped, the app connects to it again if it runs,
    ///   else it holds the libraries itself.
    fn recovered_host(&self) -> Option<Arc<dyn Backend>> {
        let socket = ryn_server::socket_path(&self.local.paths().app_support);
        let released = match &*self.host.read() {
            Host::InProcess(server) if server.holds_libraries() => return None,
            Host::InProcess(_) => true,
            Host::Socket(_) => false,
        };
        if released {
            return self.through_the_switch(&socket);
        }
        let _taking_back = self.taking_back.lock();
        if !matches!(&*self.host.read(), Host::Socket(_)) {
            // The switch "Readwyn server" took the libraries back meanwhile.
            return Some(self.host_backend());
        }
        if let Some(find) = self.host_finder.lock().as_ref() {
            let wired = find().ok()?;
            *self.host.write() = Host::Socket(wired.clone());
            return Some(wired as Arc<dyn Backend>);
        }
        if let Ok(link) = Link::open(&Endpoint::Socket(socket.clone()), &self.identity, None) {
            let pool = Pool::with_link(Endpoint::Socket(socket), self.identity.clone(), None, link);
            let wired = Arc::new(Wired::local(pool));
            // A command host of `readwyn-cli` gives the app the libraries.
            if !crate::start::stop_command_host_of(&wired) {
                *self.host.write() = Host::Socket(wired.clone());
                return Some(wired as Arc<dyn Backend>);
            }
        }
        self.take_back_in_process().ok()?;
        Some(self.host_backend())
    }

    /// The process that holds the libraries while the server in the app gave them up: the
    /// background server, through its socket, once it listens; or the host that the
    /// switch leaves when it ends. `None` if no switch runs and the server in the app
    /// still does not hold them.
    fn through_the_switch(&self, socket: &Path) -> Option<Arc<dyn Backend>> {
        loop {
            if let Some(_ended) = self.taking_back.try_lock() {
                return match &*self.host.read() {
                    Host::InProcess(server) if !server.holds_libraries() => None,
                    Host::InProcess(server) => Some(server.core().clone() as Arc<dyn Backend>),
                    Host::Socket(wired) => Some(wired.clone() as Arc<dyn Backend>),
                };
            }
            let endpoint = Endpoint::Socket(socket.to_owned());
            if let Ok(link) = Link::open(&endpoint, &self.identity, None) {
                let pool = Pool::with_link(endpoint, self.identity.clone(), None, link);
                return Some(Arc::new(Wired::local(pool)) as Arc<dyn Backend>);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Runs a call of the server of this Mac itself on the process that holds the libraries:
    /// Settings › Other devices and Settings › Reader apps, that is the calls with the path
    /// `host`, and `connected_macs`, `answer_request`, `answer_access_request`, and
    /// `reader_apps`. A switch "Readwyn server" that runs ends first, and none starts until
    /// the call ends: the server that gives up the libraries changes nothing
    /// ([`Server::release`]), and the process that takes them read the files of the server
    /// (`server.json`, `macs.json`, `reader-apps.json`) once when it took them
    /// ([`Server::with_lock`]).
    /// If that process stopped, the app takes the libraries back and the call runs once
    /// more, as [`Client::on_host`] gives.
    fn server_call<T>(&self, call: impl Fn(&Host) -> ApiResult<T>) -> ApiResult<T> {
        self.on_host_with(true, call)
    }

    /// Changes the connection state after an answer of the server behind `wired`, if the app
    /// still shows that server. The user can choose another one while a call waits for its
    /// answer: the answer then says nothing about the libraries that the app shows, and the
    /// state stays (`None`). The lock of the remote holds until the state changed, so a new
    /// choice comes before the change, or replaces it.
    fn change_state_of<T>(
        &self,
        wired: &Arc<Wired>,
        change: impl FnOnce(&mut Connection) -> T,
    ) -> Option<T> {
        let remote = self.remote.read();
        remote
            .as_ref()
            .filter(|shown| Arc::ptr_eq(&shown.wired, wired))
            .map(|_| change(&mut self.state.lock()))
    }

    /// Updates the connection state after a call to the other Mac behind `wired`.
    fn note<T>(&self, wired: &Arc<Wired>, result: &ApiResult<T>) {
        match result {
            Ok(_) => {
                self.change_state_of(wired, |state| {
                    if state.state == LinkState::Unreachable {
                        state.state = LinkState::Connected;
                        state.message = None;
                    }
                });
            }
            Err(error) if error.kind == ErrorKind::Network => {
                self.unreachable(wired, &error.message);
            }
            Err(error) if error.kind == ErrorKind::NotConnected => self.check_admission(wired),
            Err(_) => {}
        }
    }

    /// The state after a network error with the message `error` of the server behind `wired`.
    fn unreachable(&self, wired: &Arc<Wired>, error: &str) {
        self.change_state_of(wired, |state| {
            state.state = LinkState::Unreachable;
            state.message = Some(unreachable_message(error, &state.name));
        });
    }

    /// After a call that the other Mac refused: a device or a reading service that is
    /// not connected gives the same error kind as a Mac that the other Mac no longer
    /// lets in. A new handshake tells them apart. If the other Mac does not let this Mac
    /// in, the app shows the libraries of this Mac, and this Mac can pair again.
    fn check_admission(&self, wired: &Arc<Wired>) {
        match wired.pool().open() {
            Ok(_) => {}
            Err(Failure::Unreachable(message)) => self.unreachable(wired, &message),
            Err(failure) => {
                let shown = self.change_state_of(wired, |state| state.target.clone());
                if let Some(Target::AnotherMac { address }) = shown {
                    let endpoint = wired.pool().endpoint().clone();
                    self.failed(&address, endpoint, failure);
                }
            }
        }
    }

    fn leave_remote(&self) {
        if let Some(remote) = self.remote.write().take() {
            remote.wired.pool().close();
        }
        self.offline.set_server(None);
    }

    fn set_state(&self, connection: Connection) -> Connection {
        *self.state.lock() = connection.clone();
        connection
    }

    fn remote_connection(
        &self,
        address: &str,
        state: LinkState,
        name: &str,
        level: Option<Level>,
        message: Option<String>,
    ) -> Connection {
        Connection {
            target: Target::AnotherMac {
                address: address.to_owned(),
            },
            state,
            name: name.to_owned(),
            level,
            message,
            asked_for: None,
            headless: false,
            pairing_number: None,
            sent_nothing: false,
            refused_pin: None,
        }
    }

    fn keep_pending(&self, address: &str, endpoint: Endpoint) -> Option<Asked> {
        let mut pending = self.pending.lock();
        let (key, asked) = match pending.as_ref() {
            Some(p) => (p.key.clone(), p.asked.clone()),
            None => (None, None),
        };
        *pending = Some(Pending {
            address: address.to_owned(),
            endpoint,
            key,
            asked: asked.clone(),
        });
        asked
    }

    /// Shows the libraries of the other Mac through `link`. The link proved the pinned
    /// key of `key`; only then does the queue of changes that waited go.
    /// `connection.json` keeps the choice first. If the file cannot keep it, the call gives
    /// the message of the fault and changes nothing: the app shows the server that the file
    /// names, and no change that waits goes.
    fn connected(
        &self,
        address: &str,
        endpoint: Endpoint,
        link: Link,
        key: Option<PairedKey>,
    ) -> ApiResult<Connection> {
        let welcome = link.welcome.clone();
        let connection = self.remote_connection(
            address,
            LinkState::Connected,
            &welcome.server_name,
            Some(welcome.level),
            None,
        );
        self.write_connection(&ConnectionFile {
            target: connection.target.clone(),
            server_id: Some(welcome.server_id.clone()),
            server_name: Some(welcome.server_name.clone()),
            level: connection.level,
            waiting: None,
        })?;
        let pool = Pool::with_link(endpoint, self.identity.clone(), key, link);
        *self.remote.write() = Some(Remote {
            wired: Arc::new(Wired::remote(pool, self.remote_cache(&welcome.server_id))),
            server_id: welcome.server_id.clone(),
            server_name: welcome.server_name.clone(),
        });
        *self.pending.lock() = None;
        self.offline.set_server(Some(&welcome.server_id));
        let connection = self.set_state(connection);
        self.refresh_standing();
        let _ = self.flush_offline();
        Ok(self.connection().unwrap_or(connection))
    }

    /// [`Client::connected`] for a link that `paired`, the key of an allowed request, opened.
    /// The key of the request goes only after `connection.json` kept the choice: until then,
    /// the file names the request.
    fn connected_as_asked(
        &self,
        address: &str,
        endpoint: Endpoint,
        link: Link,
        paired: PairedKey,
    ) -> ApiResult<Connection> {
        self.store_key(&paired)?;
        let connection = self.connected(address, endpoint, link, Some(paired))?;
        let _ = self.secrets.delete(&pending_secret_name(address));
        Ok(connection)
    }

    /// Reads the level of this Mac on the other Mac and the state of its access request.
    /// True if the other Mac answered.
    fn refresh_standing(&self) -> bool {
        let Some(wired) = self.remote_wired() else {
            return false;
        };
        let result = wired.standing();
        self.note(&wired, &result);
        match result {
            Ok(standing) => {
                self.apply_standing(&wired, standing);
                true
            }
            Err(_) => false,
        }
    }

    fn apply_standing(&self, wired: &Arc<Wired>, standing: Standing) {
        let changed = self.change_state_of(wired, |state| {
            let before = state.level;
            state.level = Some(standing.level);
            state.asked_for = standing.asked_for;
            if state.state == LinkState::Connected {
                state.message = standing.denied.map(|level| {
                    text!(
                        "client-did-not-allow",
                        name = state.name.as_str(),
                        access = level.access()
                    )
                });
            }
            before != state.level
        });
        // The level shows again at the next connection: a file that cannot change now
        // loses nothing.
        if changed == Some(true) {
            let _ = self.save_connection();
        }
    }

    /// A connection or a pairing that did not open: the app shows the libraries of this
    /// Mac, and the state says why.
    fn failed(&self, address: &str, endpoint: Endpoint, failure: Failure) -> Connection {
        self.leave_remote();
        match failure {
            Failure::Unreachable(message) => {
                *self.pending.lock() = None;
                self.set_state(self.remote_connection(
                    address,
                    LinkState::NoAnswer,
                    address,
                    None,
                    Some(message),
                ))
            }
            // The state says it; it is not an error (`PairEnter.dc.html`).
            Failure::NeedsPairing {
                server_name,
                headless,
                ..
            } => {
                self.keep_pending(address, endpoint);
                self.set_state(Connection {
                    headless,
                    ..self.remote_connection(
                        address,
                        LinkState::NeedsPairing,
                        &server_name,
                        None,
                        None,
                    )
                })
            }
            Failure::Waiting { server_name, .. } => {
                let asked = self.keep_pending(address, endpoint);
                self.set_state(Connection {
                    pairing_number: asked.map(|a| a.number),
                    ..self.remote_connection(address, LinkState::Waiting, &server_name, None, None)
                })
            }
            Failure::Refused {
                status,
                message,
                server_name,
                sent_nothing,
                refused_pin,
                ..
            } => {
                let asked = self.keep_pending(address, endpoint);
                let state = match status {
                    MacStatus::Waiting => LinkState::Waiting,
                    MacStatus::Denied => LinkState::Denied,
                    MacStatus::Removed => LinkState::Removed,
                    MacStatus::Paired | MacStatus::Unknown => LinkState::NeedsPairing,
                    // A newer server: this Mac cannot use it until both run the same version.
                    MacStatus::Other => LinkState::Unreachable,
                };
                // The request waits since an earlier connection: its number shows again.
                let waits = asked.filter(|_| state == LinkState::Waiting);
                self.set_state(Connection {
                    pairing_number: waits.map(|a| a.number),
                    sent_nothing,
                    refused_pin,
                    ..self.remote_connection(address, state, &server_name, None, Some(message))
                })
            }
        }
    }

    /// Sends the changes that waited while the other Mac could not be reached. True if
    /// nothing waits now. The books of the changes that the other Mac refused for good
    /// go to the refused books ([`ServerCalls::take_refused_books`]).
    fn flush_offline(&self) -> bool {
        match self.remote_wired() {
            Some(wired) => {
                let (refused, result) = match self.offline.flush(wired.as_ref()) {
                    Ok(refused) => (refused, Ok(())),
                    // A flush that stopped keeps the changes that the other Mac refused
                    // before the stop.
                    Err(error) => (self.offline.take_refused(), Err(error)),
                };
                self.keep_refused(&refused);
                self.note(&wired, &result);
                self.change_state_of(&wired, |state| {
                    state.message = flush_message(state.message.take(), &result);
                });
                result.is_ok()
            }
            None => true,
        }
    }

    /// Adds the book of each change of `changes` to the refused books, once for each
    /// book, with the title of the details that this Mac keeps of the book.
    fn keep_refused(&self, changes: &[Queued]) {
        for change in changes {
            let (library, book) = change.book();
            let title = self
                .offline
                .detail(library, book)
                .or_else(|| self.offline.copy_detail(library, book))
                .map(|detail| detail.row.title);
            let mut refused = self.refused.lock();
            if !refused
                .iter()
                .any(|known| known.library == *library && known.book == book)
            {
                refused.push(RefusedBook {
                    library: library.clone(),
                    book,
                    title,
                });
            }
        }
    }

    /// True unless changes wait for the other Mac and still cannot go: a change to the
    /// reading data goes after the changes that wait, never before them.
    fn queue_sent(&self) -> bool {
        !(self.offline.has_queued() || self.offline.wants_reopen()) || self.flush_offline()
    }

    /// A change to the reading data of the server that the app shows, in its order with
    /// the changes that wait: `online` runs after the queue went, and `queue` adds the
    /// change behind the queue if the queue cannot go or `online` meets a network error.
    fn change<T>(
        &self,
        online: impl Fn(&dyn Backend) -> ApiResult<T>,
        queue: impl FnOnce() -> ApiResult<T>,
    ) -> ApiResult<T> {
        self.restored()?;
        if !self.queue_sent() {
            return queue();
        }
        let remote = self.remote_wired().is_some();
        let result = self.lib(online);
        if goes_to_queue(remote, &result) {
            return queue();
        }
        result
    }

    /// A change that has the form of a queued change, in its order with the changes that
    /// wait ([`Client::change`]): a page turn, a progress, the status of one book, a change
    /// or a delete of a highlight, a bookmark of a comic, the removal of a bookmark, a saved
    /// word, and the close of a reading. A new highlight, a new bookmark of a book, and the
    /// status of several books go with
    /// their own calls. To another Mac, it goes as the flush sends a queued
    /// change: with a mark ([`OfflineCalls::send_queued`]). If its answer is lost, the
    /// server may have applied it: it waits in the queue with the same mark, so the server
    /// does not apply it a second time over a change that another Mac made since. A change
    /// of the highlights or the bookmarks that the server stored also goes into the
    /// details that this Mac keeps of the book ([`Client::sent`]).
    fn change_once(
        &self,
        change: Queued,
        plain: impl Fn(&dyn Backend) -> ApiResult<()>,
        queue: impl FnOnce() -> ApiResult<()>,
    ) -> ApiResult<()> {
        if self.remote_wired().is_none() {
            return self.change(|b| self.sent(plain(b), |()| change.clone()), queue);
        }
        let mark = Offline::new_mark();
        self.change(
            |b| self.sent(b.send_queued(&mark, &change), |()| change.clone()),
            || self.offline.queue_lost(&change, &mark, queue),
        )
    }

    /// Brings the copy of a book that this Mac keeps to the reading on the server: the
    /// copy opens where the reader of the server opens the book now
    /// ([`ReaderCalls::open_position`]), so a page turn offline goes on from the place
    /// where the reading stopped on any Mac. A book that the reader of this Mac shows from
    /// the server keeps the place of its page turns. A page turn of this Mac that waits in
    /// the queue is newer ([`Offline::remember_server_position`]).
    ///
    /// The last position of a copy is the place where the reader of the server opens the
    /// book now (the place of `open_reader`, without a reading session), or the last page
    /// turn of this Mac. The copy takes that place at "Available offline", at each open and
    /// close of the book on the server, and, while the server can be reached, each time the client
    /// sees that the book was read since the copy took its details: the book screen gets
    /// details with another progress, last reading, status, or time read than the details
    /// of the copy, or the list gets a row of a kept book with another progress, last
    /// reading, or status. The client then also takes the new details into the copy. So a
    /// page turn offline goes on from the place where the reading stopped on any Mac, also
    /// on a Mac that read the book after the keep, and its progress does not replace the
    /// progress of the server with the progress of an older place.
    fn follow_reading(&self, wired: &Wired, library: &LibraryId, detail: &BookDetail) {
        let book = detail.row.id;
        if detail.is_comic() || self.offline.is_reading(library, book) {
            return;
        }
        if let Ok(position) = wired.open_position(library, book) {
            self.offline
                .remember_server_position(library, book, position.as_ref());
        }
    }

    /// The result of a change of the highlights or the bookmarks that the server stored
    /// (also from the book screen, and the Undo of a delete): the change also goes into the
    /// details that this Mac keeps of the book (`Offline::keep_sent`), so a kept copy shows
    /// it while the server cannot be reached.
    fn sent<T>(&self, result: ApiResult<T>, change: impl FnOnce(&T) -> Queued) -> ApiResult<T> {
        let value = result?;
        self.offline.keep_sent(&change(&value));
        Ok(value)
    }

    /// Sends the changes that wait before a call that reads and writes the reading data
    /// as a whole: a sync with a reading service, the preview and the apply of a device
    /// sync, "Send to device", "Remove from device", and an import. Fails with the network
    /// error while they cannot go.
    fn after_queue(&self) -> ApiResult<()> {
        self.restored()?;
        if self.queue_sent() {
            Ok(())
        } else {
            Err(ApiError::new(
                ErrorKind::Network,
                text!("client-other-mac-unreachable"),
            ))
        }
    }

    /// A change to the reading data that has no place in the queue (rating, review,
    /// shelves, smart shelves, the Undo of a delete, removing saved words): it goes after
    /// the queue, or fails with the network error while the queue cannot go.
    fn change_after_queue<T>(&self, online: impl Fn(&dyn Backend) -> ApiResult<T>) -> ApiResult<T> {
        // The changes that wait go first. The call keeps its own error: a fault of the
        // network of a reading service gives its message, not the message of the other Mac.
        self.after_queue()?;
        self.lib(online)
    }

    /// Turns the setting "Readwyn server" on: the app gives the libraries to the
    /// background server and talks to it through its Unix socket.
    ///
    /// The app saves `enabled: true` with `save_on`, releases the lock
    /// ([`Server::release`]: the running jobs stop first), and registers the agent. The
    /// background server takes the lock, and the app connects to its socket. If the socket
    /// does not open within 20 s, the app unregisters the agent, saves `enabled: false`,
    /// takes the libraries back, and the switch fails with `client-server-did-not-start`.
    fn hand_over_to_agent(
        &self,
        save_on: impl FnOnce(&Arc<Server>) -> ApiResult<()>,
    ) -> ApiResult<()> {
        // A call of the window during the switch waits for its end, or goes to the
        // background server once its socket opens (`Client::recovered_host`).
        let _switching = self.taking_back.lock();
        let server = match &*self.host.read() {
            Host::InProcess(server) => server.clone(),
            Host::Socket(_) => return Ok(()),
        };
        save_on(&server)?;
        server.release();
        self.local.close_all();
        // On a failure the setting goes back first: the server in the app reads it.
        if let Err(error) = self.agent.register() {
            server.save_enabled(false)?;
            self.take_back_in_process()?;
            return Err(error);
        }
        let socket = ryn_server::socket_path(&self.local.paths().app_support);
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Ok(link) = Link::open(&Endpoint::Socket(socket.clone()), &self.identity, None) {
                let pool =
                    Pool::with_link(Endpoint::Socket(socket), self.identity.clone(), None, link);
                *self.host.write() = Host::Socket(Arc::new(Wired::local(pool)));
                return Ok(());
            }
            if Instant::now() > deadline {
                let _ = self.agent.unregister();
                server.save_enabled(false)?;
                self.take_back_in_process()?;
                return Err(ApiError::other(text!("client-server-did-not-start")));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// Takes the libraries back into the app: the core first closes every store that it kept
    /// (`Core::close_all`), then the app takes the lock and runs the server in the app. If
    /// the lock does not come within 20 s, the call fails with `client-server-did-not-stop`.
    fn take_back_in_process(&self) -> ApiResult<()> {
        // The background server wrote the libraries meanwhile: a store that the app's core
        // kept from before would give its next record a number that the log has already,
        // and the cache would skip the record. Each library opens again from the log as it is
        // now.
        self.local.close_all();
        let app_support = self.local.paths().app_support.clone();
        let deadline = Instant::now() + Duration::from_secs(20);
        let lock = loop {
            if let Some(lock) = LibraryLock::try_take(&app_support)? {
                break lock;
            }
            if Instant::now() > deadline {
                return Err(ApiError::other(text!("client-server-did-not-stop")));
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let server = Server::with_lock(
            self.local.clone(),
            Arc::new(ryn_store::SystemClock),
            lock,
            ryn_server::config::mac_name(),
        )?;
        server.start()?;
        *self.host.write() = Host::InProcess(server);
        Ok(())
    }

    /// Turns the setting "Readwyn server" off: the background server stops, and the app
    /// holds the libraries again.
    ///
    /// The app sends `StopServer` through the socket, unregisters the agent, takes the lock,
    /// and runs the server in the app again ([`Client::take_back_in_process`]). On
    /// `StopServer`, the background server saves `enabled: false` before it releases the
    /// lock, so the server in the app does not open the TCP port. If the app holds the
    /// libraries already, it also unregisters the agent: a background server that waits for
    /// the lock then stops.
    fn take_back_from_agent(&self) -> ApiResult<()> {
        let _taking_back = self.taking_back.lock();
        let wired = match &*self.host.read() {
            Host::Socket(wired) => wired.clone(),
            Host::InProcess(server) => {
                // The background server may wait for the libraries, for example after
                // login: it stops too.
                let _ = self.agent.unregister();
                return server.save_enabled(false);
            }
        };
        let _ = wired.stop_server();
        wired.pool().close();
        let _ = self.agent.unregister();
        self.take_back_in_process()?;
        if let Some(server) = self.in_process() {
            server.save_enabled(false)?;
        }
        Ok(())
    }

    /// Starts the background server of this Mac again if it runs another build than this
    /// app, for example the build before an update of the app: it stops, and the agent
    /// starts the binary of this build. The command host and the headless server
    /// stay. True if the server started again. If the new server does not start, the app
    /// holds the libraries, and the error tells why.
    pub fn restart_server_of_another_build(&self) -> ApiResult<bool> {
        let wired = match &*self.host.read() {
            Host::Socket(wired) => wired.clone(),
            Host::InProcess(_) => return Ok(false),
        };
        let Some(welcome) = wired.pool().welcome() else {
            return Ok(false);
        };
        if welcome.server_build == ryn_core::updates::build() || welcome.headless {
            return Ok(false);
        }
        let status = wired.server_status()?;
        if !status.background || status.command_host.is_some() {
            return Ok(false);
        }
        self.take_back_from_agent()?;
        self.hand_over_to_agent(|server| server.turn_on_again())?;
        Ok(true)
    }

    fn pending(&self) -> ApiResult<Pending> {
        self.pending
            .lock()
            .clone()
            .ok_or_else(|| ApiError::invalid(text!("client-connect-first")))
    }

    /// Runs a device call on the server of another Mac: it uploads a copy of the device,
    /// the server works on the copy, and the changed files come back to the device.
    /// `books` tells what the copy of a Kobo holds of a book without highlights. `f` gets
    /// the path of the copy on the server and the copy, which names the files that it
    /// leaves out (`DeviceCopy::leaves_out_key`).
    fn on_device_copy<T>(
        &self,
        wired: &Wired,
        mount: &Path,
        books: BookFiles,
        f: impl FnOnce(&Path, &DeviceCopy) -> ApiResult<T>,
    ) -> ApiResult<(T, DeviceCopy)> {
        // The mirror of an MTP device gets the state of the device first: the copy reads the
        // mirror (`ryn_core::Core::mtp_refresh`). After the write-back to the mirror, the
        // mirror goes to the device (`Core::mtp_write_back`): the server never sees the MTP
        // session.
        self.local.mtp_refresh(mount)?;
        let paths = self.local.paths();
        let copy = DeviceCopy::make_limited(
            mount,
            // Not UI text: the name of a folder.
            &paths.cache_root.join("Device copies"),
            &paths.app_support.join("kobo-backups"),
            books,
            self.copy_name_limit
                .load(std::sync::atomic::Ordering::Relaxed),
        )?;
        let server = wired.upload_folder_with_empty(copy.folder(), &copy.folder_empty_files())?;
        let copy = copy.uploaded_to(&server);
        let device = copy.server_path().map(Path::to_owned).unwrap_or(server);
        // The write-back after `f` needs the app folder: without it, the server must not
        // change its library.
        copy.check_app_folder()?;
        let result = f(&device, &copy).map_err(|error| {
            copy_gone_error(error, mount, || {
                ApiError::invalid(text!("client-device-copy-gone"))
            })
        })?;
        Ok((result, copy))
    }

    /// A device call that the background server of this Mac runs on the device at `mount`.
    /// For the mirror of an MTP device, this process holds the session: it refreshes the
    /// mirror before the call if `refresh` or if the last refresh failed, and writes the
    /// mirror back to the device after it if `writes`. Nothing for a volume.
    fn through_mirror<T>(
        &self,
        mount: &Path,
        refresh: bool,
        writes: bool,
        call: impl FnOnce() -> ApiResult<T>,
    ) -> ApiResult<T> {
        if refresh {
            self.local.mtp_refresh(mount)?;
        } else {
            self.local.device_sync().mtp_refresh_stale(mount)?;
        }
        let result = call();
        if writes {
            let written = self.local.mtp_write_back(mount);
            let value = result?;
            written?;
            return Ok(value);
        }
        result
    }

    /// Deletes the file of `book` from an MTP device at `mount`, before the server drops the
    /// record of its path (`DeviceSync::remove_from_mtp`). Nothing for a volume.
    fn remove_from_mtp(
        &self,
        wired: &Wired,
        library: &LibraryId,
        book: BookId,
        mount: &Path,
    ) -> ApiResult<()> {
        self.local.device_sync().remove_from_mtp(mount, |key| {
            let paths = wired.book_device_paths(library, book)?;
            Ok(paths
                .into_iter()
                .find(|(of, _, _)| of == key)
                .map(|(_, path, _)| path))
        })
    }

    fn first_device(&self) -> ApiResult<DeviceInfo> {
        self.local
            .detect_devices()?
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::new(ErrorKind::NotConnected, text!("client-no-device")))
    }

    /// Sends books to `device`, a device of this Mac, after the changes that wait
    /// ([`Client::after_queue`]).
    fn send_books_to(
        &self,
        library: &LibraryId,
        books: &[BookId],
        device: &DeviceInfo,
    ) -> ApiResult<SendReport> {
        let _write = ryn_device::facts::begin_write(&device.mount_point);
        let options = self.local.options_of_mount(&device.mount_point)?;
        let Some(wired) = self.remote_wired() else {
            // The server of this Mac reads the e-reader at its mount: the same mount.
            return self.on_host(|host| match host {
                Host::InProcess(server) => {
                    let core = server.core();
                    core.send_to_device_at(library, books, &device.mount_point, &options)
                }
                Host::Socket(wired) => self.through_mirror(&device.mount_point, true, true, || {
                    wired.send_to_device_at(library, books, &device.mount_point, &options)
                }),
            });
        };
        // The copy holds the file of each book of the send that is on the device in full:
        // the send updates the row of a book that the Kobo has added only if it reads the file.
        // One lookup for the paths of all the books: it reads each folder of the device once
        // (`Core::device_files_of`). The recorded paths of each book on this device stay apart: a
        // book with a path that the copy cannot hold is left out of the send.
        let mut paths = Vec::new();
        let mut recorded: Vec<(BookId, Vec<String>)> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for &book in books {
            if !seen.insert(book) {
                continue;
            }
            let of_book = wired.book_device_paths(library, book)?;
            let on_this_device = of_book
                .iter()
                .filter(|(key, _, _)| device.key.as_ref() == Some(key))
                .map(|(_, path, _)| path.clone())
                .collect();
            recorded.push((book, on_this_device));
            // Only the paths of this device: a folder fault of another e-reader of this Mac
            // does not stop a send to this one.
            paths.extend(
                of_book
                    .into_iter()
                    .filter(|(key, _, _)| device.key.as_ref() == Some(key)),
            );
        }
        // A folder of the device that does not read stops the send: a file that the lookup
        // cannot see is never a book that is not on the device, or the send would write it again.
        let sent = self
            .local
            .device_files_of_checked(&paths)?
            .into_iter()
            .filter(|file| file.mount == device.mount_point)
            .map(|file| file.path)
            .collect();
        let (report, mut copy) = self.on_device_copy(
            &wired,
            &device.mount_point,
            BookFiles::Named(sent),
            |server, copy| {
                // A book whose recorded path the copy cannot hold, or whose file on the
                // device the copy leaves out, stays as it is: the send on the copy would not
                // find the file and would write a second file of the book, or it would write
                // to a path that the write-back does not take (`crate::device`). A path that
                // the send makes for a book without a recorded path fits a copy
                // (`ryn_device::files::sanitize_component`).
                let (left_out, go) = copy.split_left_out(&recorded);
                let mut report = if go.is_empty() {
                    SendReport::default()
                } else {
                    wired.send_to_device_at(library, &go, server, &options)?
                };
                report.skipped.extend(
                    left_out
                        .into_iter()
                        .map(|book| (book, text!("client-device-name-too-long").to_owned())),
                );
                Ok(report)
            },
        )?;
        copy.write_back(&wired)?;
        self.local.mtp_write_back(&device.mount_point)?;
        Ok(report)
    }

    fn preview_with(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
        options: &DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        *self.preview_mount.lock() = Some(device.to_owned());
        let Some(wired) = self.remote_wired() else {
            return self.on_host(|host| match host {
                Host::InProcess(server) => server
                    .core()
                    .preview_sync_with(library, device, direction, options),
                Host::Socket(wired) => self.through_mirror(device, true, true, || {
                    wired.preview_sync_at(library, device, direction, options)
                }),
            });
        };
        // Readwyn → Device reads the book on the device to place a library highlight.
        let books = match direction {
            SyncDirection::ToDevice => BookFiles::Epubs,
            SyncDirection::FromDevice => BookFiles::Placeholders,
        };
        let (mut preview, copy) = self.on_device_copy(&wired, device, books, |server, _| {
            wired.preview_sync_at(library, server, direction, options)
        })?;
        // The rows give the device key of each book: no call for each book.
        copy.name_left_out(&mut preview.left_out_rows);
        let mut kept = self.device_copies.lock();
        kept.retain(|c| c.direction != direction && c.mount.as_path() == device);
        kept.push(PreviewCopy {
            preview: preview.id,
            direction,
            mount: device.to_owned(),
            copy,
        });
        Ok(preview)
    }
}

/// The error `error` of a call of the server of another Mac on the copy of the e-reader at
/// `mount` that this Mac uploaded. The server gives `fault-device-gone` if its copy is
/// gone: for example, a sync of a second copy of the app on this Mac replaced it (the server
/// keeps one copy for each Mac). If the e-reader is still on this Mac
/// (`ryn_device::files::device_fault`), the error is the one of `copy_gone`, never "The
/// e-reader was disconnected" (the module doc of `lib.rs`, "Faults of the computer").
fn copy_gone_error(
    error: ApiError,
    mount: &Path,
    copy_gone: impl FnOnce() -> ApiError,
) -> ApiError {
    use ryn_api::fault::Fault;
    if error.message != Fault::DeviceGone.message() {
        return error;
    }
    match ryn_device::files::device_fault(
        mount,
        Fault::DeviceGone,
        &ryn_core::devices::SYNCED_FILES,
    ) {
        Fault::DeviceGone => error,
        _ => copy_gone(),
    }
}

/// The error `error` of the apply of a sync on the server of another Mac, for the e-reader
/// at `mount`. A second copy of the app on this Mac can preview the same sync after this
/// one: the server then keeps only the newer preview and its copy of the e-reader. The
/// apply of the older preview gives `core-sync-out-of-date`, and the user opens the sync
/// again: never "The e-reader was disconnected" for an e-reader that is still there, and
/// never "This Mac did not preview this sync" ([`copy_gone_error`]).
fn applied_copy_error(error: ApiError, mount: Option<&Path>) -> ApiError {
    let out_of_date = || ApiError::invalid(text!("core-sync-out-of-date"));
    let not_previewed = text!("server-sync-not-previewed").to_owned();
    if error.message == ryn_api::system::of_this_device(not_previewed) {
        return out_of_date();
    }
    match mount {
        Some(mount) => copy_gone_error(error, mount, out_of_date),
        None => error,
    }
}

/// The way of one plain call through [`Client`]: the path of its entry.
macro_rules! client_path {
    (lib $client:ident $method:ident ($($arg:expr),*)) => {
        $client.lib(|b| b.$method($($arg),*))
    };
    (removes $client:ident $method:ident ($library:expr $(, $arg:expr)*)) => {
        $client.lib(|b| {
            let answer = b.$method($library $(, $arg)*)?;
            $client.remove_gone_audiobooks(b, $library);
            Ok(answer)
        })
    };
    // Before the call: the compaction holds the lock of the library. The version tells that
    // the server has the library.
    (frees $client:ident $method:ident ($library:expr)) => {
        $client.lib(|b| {
            b.version(Some($library))?;
            $client.remove_gone_audiobooks(b, $library);
            b.$method($library)
        })
    };
    (after_queue $client:ident $method:ident ($($arg:expr),*)) => {
        $client.change_after_queue(|b| b.$method($($arg),*))
    };
    (or_default $client:ident $method:ident ($($arg:expr),*)) => {
        match $client.lib(|b| b.$method($($arg),*)) {
            Err(error) if error.kind == ErrorKind::Network => Ok(Default::default()),
            other => other,
        }
    };
    // A call of the server of this Mac takes the libraries back if the process that held
    // them stopped (`Client::server_call`): the call can run twice, so each run gets its own
    // copy of the arguments.
    (host $client:ident $method:ident ($($arg:expr),*)) => {
        $client.server_call(|host| match host {
            Host::InProcess(server) => server.$method($(again(&$arg)),*),
            Host::Socket(wired) => wired.$method($(again(&$arg)),*),
        })
    };
}

/// A copy of an argument of a call that can run twice ([`Client::on_host`]).
fn again<T: Clone>(value: &T) -> T {
    value.clone()
}

/// The plain methods of one area (`ryn_api::area_calls!`).
macro_rules! client_calls {
    ($(
        $(#[$doc:meta])*
        $level:ident $path:ident $variant:ident
        fn $method:ident(
            &$self_:ident $(, $($arg:ident: $mode:ident $($ty:ty)?),+ $(,)?)?
        ) -> $answer:ty $(= $fake:expr)?;
    )*) => {$(
        fn $method(
            &$self_ $(, $($arg: ryn_api::call_arg!(signature $mode $($ty)?)),+)?
        ) -> $answer {
            client_path!(
                $path $self_ $method ($($(ryn_api::call_arg!(forward $mode $arg)),+)?)
            )
        }
    )*};
}

impl LibraryCalls for Client {
    ryn_api::area_calls!(LibraryCalls, client_calls);

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        let result = self.lib(|b| b.libraries());
        match result {
            Ok(libraries) => {
                self.offline.remember_libraries(&libraries);
                Ok(libraries)
            }
            Err(error) if error.kind == ErrorKind::Network => self.offline.libraries().ok_or(error),
            Err(error) => Err(error),
        }
    }

    fn default_calibre_library(&self) -> PathBuf {
        self.local.default_calibre_library()
    }

    fn import_calibre(&self, source: Option<PathBuf>) -> ApiResult<ImportReport> {
        self.after_queue()?;
        if self.remote_wired().is_some() {
            let source = source.unwrap_or_else(|| self.local.default_calibre_library());
            return self.lib(|b| b.import_calibre(Some(source.clone())));
        }
        self.lib(|b| b.import_calibre(source.clone()))
    }

    fn scan_calibre(&self, source: Option<PathBuf>) -> ApiResult<ryn_api::CalibreScan> {
        // The calibre library is a folder of the Mac where the user works: the local `Core`
        // scans it. The scan lists the books (`CalibreScan::list`), and `calibre_matches`
        // sends that list, not the folder, to the server of the library, which compares it
        // with the books of the library. `start_import` sends the whole folder first
        // (`Wired::start_import`), then starts the import on the server. The call returns when
        // the job starts, and the window asks for `jobs` to show the progress.
        self.local.scan_calibre(source)
    }

    fn start_import(
        &self,
        source: Option<PathBuf>,
        into: &ryn_api::ImportInto,
        skip: &[BookId],
    ) -> ApiResult<ryn_api::Job> {
        self.after_queue()?;
        if self.remote_wired().is_some() {
            let source = source.unwrap_or_else(|| self.local.default_calibre_library());
            return self.lib(|b| b.start_import(Some(source.clone()), into, skip));
        }
        self.lib(|b| b.start_import(source.clone(), into, skip))
    }

    fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        self.host_backend().libraries()
    }

    /// The jobs of the server that the app shows. An import from an e-reader of this computer
    /// is a job of the local `Core`, also if the libraries are in another process or on
    /// another computer: its ID then gets [`LOCAL_JOB`].
    fn jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        let mut jobs = match self.lib(|b| b.jobs()) {
            Err(error) if error.kind == ErrorKind::Network => Vec::new(),
            other => other?,
        };
        if self.libraries_are_elsewhere() {
            for device in jobs.iter_mut().filter_map(|j| j.device.as_mut()) {
                device.here = false;
            }
            let local = self.local_jobs()?.into_iter();
            jobs.extend(local.filter(|j| j.device.is_some()));
        }
        Ok(jobs)
    }

    /// If the background server holds the libraries, the local `Core` still lists the jobs that
    /// it gave to that server: only an import from an e-reader then runs in the app.
    fn app_jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        let in_app = self.in_process().is_some();
        let mut jobs = self.local_jobs()?;
        jobs.retain(|job| in_app || job.device.is_some());
        Ok(jobs)
    }

    fn stop_job(&self, job: ryn_api::JobId) -> ApiResult<()> {
        if job.0 & LOCAL_JOB != 0 {
            return self.local.stop_job(ryn_api::JobId(job.0 & !LOCAL_JOB));
        }
        self.lib(|b| b.stop_job(job))
    }
}

impl BookCalls for Client {
    ryn_api::area_calls!(BookCalls, client_calls);

    fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        match self.lib(|b| b.list_books(library, query)) {
            Ok(rows) => {
                if let Some(wired) = self.remote_wired() {
                    self.offline.remember_rows(library, query, &rows);
                    // A kept book that was read on another Mac since its copy took the
                    // details follows that reading.
                    let kept = self.offline.books(library);
                    for row in rows.iter().filter(|r| kept.binary_search(&r.id).is_ok()) {
                        let changed = self
                            .offline
                            .copy_detail(library, row.id)
                            .is_some_and(|copy| row_reading_changed(&copy.row, row));
                        if changed && let Ok(detail) = wired.book(library, row.id) {
                            self.offline.remember_detail(library, &detail);
                            self.follow_reading(&wired, library, &detail);
                        }
                    }
                }
                Ok(rows)
            }
            Err(error) if error.kind == ErrorKind::Network => {
                let rows = self.offline.rows(library, query).ok_or(error)?;
                if ryn_core::series::groups(query) {
                    return Ok(ryn_core::series::group_kept_rows(rows, query));
                }
                Ok(rows)
            }
            Err(error) => Err(error),
        }
    }

    fn preview_smart_shelf(
        &self,
        library: &LibraryId,
        rules: &ryn_api::SmartRules,
    ) -> ApiResult<ryn_api::SmartPreview> {
        self.lib(|b| b.preview_smart_shelf(library, rules))
    }

    fn series_page(&self, library: &LibraryId, series: &str) -> ApiResult<ryn_api::SeriesPage> {
        match self.lib(|b| b.series_page(library, series)) {
            // Without the other Mac, the page comes from the rows that this Mac keeps.
            Err(error) if error.kind == ErrorKind::Network => {
                let mut rows = self
                    .offline
                    .rows(library, &BookQuery::default())
                    .ok_or(error)?;
                rows.retain(|r| r.series.as_ref().is_some_and(|s| s.name == series));
                Ok(ryn_core::series::page(series, rows))
            }
            answer => answer,
        }
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        match self.lib(|b| b.book(library, book)) {
            Ok(detail) => {
                if let Some(wired) = self.remote_wired() {
                    let changed = self
                        .offline
                        .copy_detail(library, book)
                        .is_some_and(|kept| reading_changed(&kept, &detail));
                    self.offline.remember_detail(library, &detail);
                    if changed {
                        self.follow_reading(&wired, library, &detail);
                    }
                }
                Ok(detail)
            }
            Err(error) if error.kind == ErrorKind::Network => {
                self.offline.detail_with_queue(library, book).ok_or(error)
            }
            Err(error) => Err(error),
        }
    }

    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        self.lib(|b| b.add_books(library, files))
    }

    /// A poll of the toast of "Add books": a network error gives no progress, never an
    /// error.
    fn add_progress(&self, library: &LibraryId) -> ApiResult<Option<AddProgress>> {
        match self.lib(|b| b.add_progress(library)) {
            Err(error) if error.kind == ErrorKind::Network => Ok(None),
            other => other,
        }
    }

    fn add_reviewed(
        &self,
        library: &LibraryId,
        choices: &[ryn_api::health::AddChoice],
    ) -> ApiResult<AddReport> {
        self.lib(|b| b.add_reviewed(library, choices))
    }

    fn check_files(&self, files: &[PathBuf]) -> Vec<FileCheck> {
        self.local.check_files(files)
    }

    fn book_file(&self, library: &LibraryId, book: BookId) -> ApiResult<PathBuf> {
        match self.lib(|b| b.book_file(library, book)) {
            Err(error) if error.kind == ErrorKind::Network => {
                self.offline.book_file(library, book).ok_or(error)
            }
            other => other,
        }
    }
}

impl ReadingCalls for Client {
    ryn_api::area_calls!(ReadingCalls, client_calls);

    fn set_status(
        &self,
        library: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.change_once(
            // Without a time, as in `record_progress`.
            Queued::Status {
                library: library.clone(),
                book,
                status,
                at: None,
            },
            |b| b.set_status(library, book, status),
            || self.offline.queue_status(library, book, status),
        )
    }

    fn record_progress(&self, library: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        self.change_once(
            // An online change has no time: the server dates it. The queue gives the
            // change its time (`Offline::queue_progress`).
            Queued::Progress {
                library: library.clone(),
                book,
                percent,
                at: None,
            },
            |b| b.record_progress(library, book, percent),
            || self.offline.queue_progress(library, book, percent),
        )
    }

    fn set_books_status(
        &self,
        library: &LibraryId,
        books: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        // One queued status change for each book, as from the book screen.
        self.change(
            |b| b.set_books_status(library, books, status),
            || self.offline.queue_statuses(library, books, status),
        )
    }
}

impl DetailCalls for Client {
    ryn_api::area_calls!(DetailCalls, client_calls);

    fn edit_details(
        &self,
        library: &LibraryId,
        book: BookId,
        edit: &BookEdit,
    ) -> ApiResult<EditReport> {
        self.lib(|b| b.edit_details(library, book, edit))
    }

    fn cover_image(
        &self,
        library: &LibraryId,
        book: BookId,
        source: &CoverSource,
    ) -> ApiResult<CoverImage> {
        self.lib(|b| b.cover_image(library, book, source))
    }

    fn spine_image(
        &self,
        library: &LibraryId,
        book: BookId,
        source: &ryn_api::SpineSource,
    ) -> ApiResult<ryn_api::SpinePreview> {
        self.lib(|b| b.spine_image(library, book, source))
    }

    fn found_covers(&self, job: ryn_api::JobId) -> ApiResult<ryn_api::FoundCovers> {
        self.lib(|b| b.found_covers(job))
    }
}

impl SyncCalls for Client {
    ryn_api::area_calls!(SyncCalls, client_calls);

    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        self.local.detect_device()
    }

    fn send_to_device(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        self.after_queue()?;
        self.send_books_to(library, books, &self.first_device()?)
    }

    fn send_to_mounted_device(
        &self,
        library: &LibraryId,
        books: &[BookId],
        device: &Path,
    ) -> ApiResult<SendReport> {
        self.after_queue()?;
        let device = self
            .local
            .detect_devices()?
            .into_iter()
            .find(|found| found.mount_point == device)
            .ok_or_else(|| ryn_api::fault::Fault::DeviceGone.error())?;
        self.send_books_to(library, books, &device)
    }

    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        self.local.detect_devices()
    }

    fn preview_device_sync(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        // The preview compares the device with the library as it is after the changes
        // that wait.
        self.after_queue()?;
        let options = self.local.options_of_mount(device)?;
        self.preview_with(library, device, direction, &options)
    }

    fn apply_device_sync(
        &self,
        library: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        self.after_queue()?;
        let mount = self.preview_mount.lock().clone();
        let _write = mount.as_deref().map(ryn_device::facts::begin_write);
        let Some(wired) = self.remote_wired() else {
            return self.on_host(|host| match host {
                Host::InProcess(server) => {
                    server.core().apply_device_sync(library, preview, choices)
                }
                Host::Socket(wired) => match mount.as_deref() {
                    Some(mount) => self.through_mirror(mount, false, true, || {
                        wired.apply_device_sync(library, preview, choices)
                    }),
                    None => wired.apply_device_sync(library, preview, choices),
                },
            });
        };
        if let Some(mount) = mount.as_deref() {
            self.local.device_sync().mtp_refresh_stale(mount)?;
        }
        // The copy of this preview. The copies of the other previews stay if the server
        // refuses the apply: the server may still apply them.
        let mut copy = {
            let mut kept = self.device_copies.lock();
            let at = kept
                .iter()
                .position(|c| c.preview == preview)
                .ok_or_else(|| ApiError::invalid(text!("client-preview-out-of-date")))?;
            kept.swap_remove(at).copy
        };
        // The write-back needs the app folder: without it, the server must not apply the
        // sync to its library (`DeviceCopy::check_app_folder`).
        copy.check_app_folder()?;
        let mut report = wired
            .apply_device_sync(library, preview, choices)
            .map_err(|error| applied_copy_error(error, mount.as_deref()))?;
        // An apply changes the device: the copy of the other direction is out of date.
        self.device_copies.lock().clear();
        copy.write_back(&wired)?;
        if let Some(mount) = mount.as_deref() {
            self.local.mtp_write_back(mount)?;
        }
        report.backup = copy.backup();
        Ok(report)
    }

    fn device_books(&self, library: &LibraryId) -> ApiResult<DeviceContents> {
        self.restored()?;
        let Some(wired) = self.remote_wired() else {
            return match &*self.host.read() {
                Host::InProcess(server) => server.core().device_books(library),
                Host::Socket(wired) => {
                    let device =
                        self.local
                            .detect_devices()?
                            .into_iter()
                            .next()
                            .ok_or_else(|| {
                                ApiError::new(ErrorKind::NotConnected, text!("client-no-device"))
                            })?;
                    self.through_mirror(&device.mount_point, true, false, || {
                        wired.device_books_at(library, &device.mount_point)
                    })
                }
            };
        };
        let device = self
            .local
            .detect_devices()?
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::new(ErrorKind::NotConnected, text!("client-no-device")))?;
        // The server lists the books on the copy: a book whose file name the copy cannot hold
        // is there under a stand-in, and each book file has the size of its file in the copy
        // (`crate::device`).
        let (mut contents, copy) = self.on_device_copy(
            &wired,
            &device.mount_point,
            BookFiles::Listing,
            |server, _| wired.device_books_at(library, server),
        )?;
        copy.as_on_the_device(&mut contents.not_in_library);
        Ok(contents)
    }

    /// The local `Core` reads the e-reader, and the server of the library matches the books:
    /// no copy of the e-reader goes to it.
    fn device_import_books(
        &self,
        library: &LibraryId,
        device: &Path,
    ) -> ApiResult<ryn_api::DeviceImportBooks> {
        self.local
            .device_sync()
            .import_books(device, &|key, books| {
                self.lib(|b| b.device_book_matches(library, key, books))
            })
    }

    fn device_import_looks(
        &self,
        device: &Path,
        keys: &[String],
    ) -> ApiResult<Vec<ryn_api::DeviceImportLook>> {
        self.local.device_import_looks(device, keys)
    }

    /// The local `Core` copies and checks each file, and "Add books" of the server of the
    /// library takes the copy (`Wired::add_books` uploads it).
    fn import_device_books(
        &self,
        library: &LibraryId,
        device: &Path,
        keys: &[String],
    ) -> ApiResult<ryn_api::DeviceImportReport> {
        self.after_queue()?;
        self.local
            .device_sync()
            .import_as_job(library, device, keys, &|files| {
                self.lib(|b| b.add_books(library, files))
            })
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        self.local.device_options()
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        self.local.set_device_options(options)
    }

    fn sync_counts(&self, library: &LibraryId, device: &Path) -> ApiResult<SyncCounts> {
        self.restored()?;
        let options = self.local.options_of_mount(device)?;
        let Some(wired) = self.remote_wired() else {
            return match &*self.host.read() {
                Host::InProcess(server) => {
                    server.core().sync_counts_with(library, device, &options)
                }
                Host::Socket(wired) => self.through_mirror(device, true, false, || {
                    wired.sync_counts_at(library, device, &options)
                }),
            };
        };
        let (counts, _) =
            self.on_device_copy(&wired, device, BookFiles::Placeholders, |server, _| {
                wired.sync_counts_at(library, server, &options)
            })?;
        Ok(counts)
    }

    fn preview_device_sync_with(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
        options: &DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        self.after_queue()?;
        self.preview_with(library, device, direction, options)
    }

    fn eject_device(&self, device: &Path) -> ApiResult<()> {
        self.local.eject_device(device)
    }

    fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> {
        let mut known = self.lib(|b| b.known_devices())?;
        self.local.mark_connected(&mut known);
        Ok(known)
    }

    fn forget_device(&self, key: &str) -> ApiResult<()> {
        self.lib(|b| b.forget_device(key))?;
        self.local.forget_device_options(key)
    }

    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> {
        self.local.device_options_for(key)
    }

    fn set_device_options_for(&self, key: &str, options: DeviceOptions) -> ApiResult<()> {
        self.local.set_device_options_for(key, options)
    }

    fn on_device_connect(&self) -> ApiResult<OnDeviceConnect> {
        self.local.on_device_connect()
    }

    fn set_on_device_connect(&self, action: OnDeviceConnect) -> ApiResult<()> {
        self.local.set_on_device_connect(action)
    }

    fn device_files(&self, library: &LibraryId, book: BookId) -> ApiResult<Vec<DeviceFile>> {
        self.restored()?;
        let paths = match self.remote_wired() {
            Some(wired) => wired.book_device_paths(library, book)?,
            None => match &*self.host.read() {
                Host::InProcess(server) => server.core().book_device_paths(library, book)?,
                Host::Socket(wired) => wired.book_device_paths(library, book)?,
            },
        };
        Ok(self.local.device_files_of(&paths))
    }

    fn remove_from_device(
        &self,
        library: &LibraryId,
        book: BookId,
        device: &Path,
    ) -> ApiResult<()> {
        self.after_queue()?;
        let _write = ryn_device::facts::begin_write(device);
        let Some(wired) = self.remote_wired() else {
            return self.on_host(|host| match host {
                Host::InProcess(server) => server.core().remove_from_device(library, book, device),
                Host::Socket(wired) => {
                    self.remove_from_mtp(wired, library, book, device)?;
                    wired.remove_from_device(library, book, device)
                }
            });
        };
        self.remove_from_mtp(&wired, library, book, device)?;
        // The key of the e-reader at `device`: the recorded paths of the book name it.
        let key = self
            .local
            .detect_devices()?
            .into_iter()
            .find(|found| found.mount_point == device)
            .and_then(|found| found.key);
        let ((), mut copy) =
            self.on_device_copy(&wired, device, BookFiles::Placeholders, |server, copy| {
                // A file whose name the copy cannot hold is not in the copy: the removal
                // on the copy would not find it (`crate::device`). The left-out files that the
                // copy noted at a recorded path of the book on this device decide: the check
                // reads no folder of the device, so a folder that does not read never hides a
                // left-out file, and the server never drops the record of a file that stays.
                // A recorded path with no file there is no left-out file: the removal on the
                // copy removes its record.
                let paths = wired.book_device_paths(library, book)?;
                let left_out = key.as_ref().is_some_and(|key| {
                    paths
                        .iter()
                        .any(|(of, path, _)| of == key && copy.notes_left_out(path))
                });
                if left_out {
                    return Err(ApiError::invalid(text!("client-device-name-too-long")));
                }
                wired.remove_from_device(library, book, server)
            })?;
        copy.write_back(&wired)?;
        Ok(())
    }

    fn device_backups_folder(&self) -> ApiResult<PathBuf> {
        self.local.device_backups_folder()
    }

    /// The backups are on this Mac: the local core lists them and restores them.
    fn device_backups(&self) -> ApiResult<Vec<ryn_api::DeviceBackup>> {
        self.local.device_backups()
    }

    fn restore_device_backup(
        &self,
        device: &std::path::Path,
        backup: &str,
    ) -> ApiResult<ryn_api::RestoreReport> {
        self.local.restore_device_backup(device, backup)
    }
}

impl Client {
    /// Opens a book on the server that the app shows, else from its copy, for `open_reader`
    /// and `open_reader_privately`.
    fn open_reader_as(
        &self,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ReaderBook> {
        // Not UI text: the name of a thread. Linux keeps at most 15 bytes of a thread name.
        const OFFLINE_COPY_THREAD: &str = "ryn-keep-copy";
        // The page turns of an earlier offline reading go before a new reading session
        // starts. If they cannot go, the book opens from its copy: the server does not know
        // its place, its highlights, and its bookmarks yet. Without a copy, it opens on the
        // server, at the place of the last page turn that waits.
        let sent = self.queue_sent();
        let remote = self.remote_wired().is_some();
        if remote
            && !sent
            && self.offline.reading_waits(library, book)
            && let Ok(reader) = self.offline.open_reader(library, book)
        {
            return Ok(reader);
        }
        let result = self.lib(|b| {
            if private {
                b.open_reader_privately(library, book)
            } else {
                b.open_reader(library, book)
            }
        });
        // The copy of the book serves only a book of another Mac ([`goes_to_queue`]): on this
        // Mac the user reads the fault of the call.
        let from_copy = goes_to_queue(remote, &result);
        match result {
            Ok(mut reader) => {
                if !sent && let Some(place) = self.offline.queued_position(library, book) {
                    reader.position = Some(place);
                    reader.opened_from_device = None;
                }
                let reading = OpenReading {
                    comic: false,
                    private,
                };
                self.offline.opened_on_server(library, book, reading);
                // A copy of the open book, so the reading goes on if the other Mac
                // cannot be reached.
                if let Some(wired) = self.remote_wired() {
                    let offline = self.offline.clone();
                    let library = library.clone();
                    let position = reader.position.clone();
                    // The copy is optional: if its thread does not start, the book is
                    // open without a copy.
                    let _ = std::thread::Builder::new()
                        .name(OFFLINE_COPY_THREAD.into())
                        .spawn(move || {
                            if let (Ok(detail), Ok(file)) =
                                (wired.book(&library, book), wired.book_file(&library, book))
                                && offline.keep_book(&library, &detail, &file, true).is_ok()
                                // Asked after the details: the reading can end meanwhile.
                                && let Some(place) = wired
                                    .open_position(&library, book)
                                    .ok()
                                    .or(position.map(Some))
                            {
                                // The copy opens where the reading stopped on the server.
                                offline.remember_server_position(&library, book, place.as_ref());
                            }
                        });
                }
                Ok(reader)
            }
            Err(_) if from_copy => self.offline.open_reader(library, book),
            other => other,
        }
    }

    /// Opens a comic on the server that the app shows, for `open_comic` and
    /// `open_comic_privately`.
    fn open_comic_as(
        &self,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ryn_api::ComicBook> {
        // A comic reads from the server only: the offline copy of a book is an EPUB.
        // The page turns that wait go before a new reading session starts. If they cannot
        // go, the comic opens at the last one.
        let sent = self.queue_sent();
        let mut comic = self.lib(|b| {
            if private {
                b.open_comic_privately(library, book)
            } else {
                b.open_comic(library, book)
            }
        })?;
        if !sent && let Some(place) = self.offline.queued_position(library, book) {
            comic.position = Some(place);
        }
        let reading = OpenReading {
            comic: true,
            private,
        };
        self.offline.opened_on_server(library, book, reading);
        Ok(comic)
    }
}

impl ReaderCalls for Client {
    ryn_api::area_calls!(ReaderCalls, client_calls);

    fn add_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<ryn_api::Bookmark> {
        if self.offline.is_open(library, book) {
            return self.offline.queue_bookmark(library, book, position);
        }
        // The bookmark of a page is made here, so a send whose answer was lost and the change
        // that waits in the queue are one bookmark.
        if self.remote_wired().is_some()
            && let Some(bookmark) = self.offline.comic_bookmark(library, book, position)
        {
            self.change_once(
                Queued::Bookmark {
                    library: library.clone(),
                    book,
                    bookmark: bookmark.clone(),
                },
                |b| b.put_bookmark(library, book, &bookmark),
                || self.offline.queue_made_bookmark(library, book, &bookmark),
            )?;
            return Ok(bookmark);
        }
        self.change(
            |b| {
                self.sent(b.add_bookmark(library, book, position), |bookmark| {
                    Queued::Bookmark {
                        library: library.clone(),
                        book,
                        bookmark: bookmark.clone(),
                    }
                })
            },
            || self.offline.queue_bookmark(library, book, position),
        )
    }

    fn remove_bookmark(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        if self.offline.is_open(library, book) {
            return self.offline.queue_bookmark_removal(library, book, id);
        }
        self.change_once(
            Queued::BookmarkRemoved {
                library: library.clone(),
                book,
                id: id.to_owned(),
            },
            |b| b.remove_bookmark(library, book, id),
            || self.offline.queue_bookmark_removal(library, book, id),
        )
    }

    fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.open_reader_as(library, book, false)
    }

    fn open_reader_privately(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.open_reader_as(library, book, true)
    }

    fn reader_book(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        let remote = self.remote_wired().is_some();
        let result = self.lib(|b| b.reader_book(library, book));
        if goes_to_queue(remote, &result) {
            // No reading goes on without the server: no close of a reading joins the queue.
            return self.offline.open_copy(library, book);
        }
        result
    }

    fn reader_chapter(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        if self.offline.is_open(library, book) {
            return self.offline.reader_chapter(library, book, index);
        }
        match self.lib(|b| b.reader_chapter(library, book, index)) {
            Err(error) if error.kind == ErrorKind::Network => {
                // The other Mac went away while the book is open: read on from the copy.
                self.offline.open_reader(library, book).map_err(|_| error)?;
                self.offline.reader_chapter(library, book, index)
            }
            other => other,
        }
    }

    fn open_comic(&self, library: &LibraryId, book: BookId) -> ApiResult<ryn_api::ComicBook> {
        self.open_comic_as(library, book, false)
    }

    fn open_comic_privately(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<ryn_api::ComicBook> {
        self.open_comic_as(library, book, true)
    }

    fn comic_page(&self, library: &LibraryId, book: BookId, index: u32) -> ApiResult<PathBuf> {
        self.lib(|b| b.comic_page(library, book, index))
    }

    // A file from the desktop belongs to this Mac, also while the app shows another Mac.
    // Only the question which library has the file goes to the Mac in the window.
    fn open_file(
        &self,
        path: &Path,
        current: Option<&LibraryId>,
    ) -> ApiResult<ryn_api::FileOpening> {
        self.local.open_file_in(self, path, current)
    }

    fn file_chapter(&self, file: ryn_api::FileId, index: u32) -> ApiResult<RenderChapter> {
        self.local.file_chapter(file, index)
    }

    fn file_page(&self, file: ryn_api::FileId, index: u32) -> ApiResult<PathBuf> {
        self.local.file_page(file, index)
    }

    fn search_file(&self, file: ryn_api::FileId, query: &str) -> ApiResult<BookSearch> {
        self.local.search_file(file, query)
    }

    fn file_contexts(
        &self,
        file: ryn_api::FileId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        self.local.file_contexts(file, matches)
    }

    fn close_file(&self, file: ryn_api::FileId) -> ApiResult<()> {
        self.local.close_file(file)
    }

    fn close_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        let was_offline = self.offline.close_reader(library, book);
        self.offline.forget_reader_copy(library, book);
        self.offline.reader_closed(library, book);
        if was_offline {
            // The server ends the reading when the queue goes; it tries to go now.
            let _ = self.offline.queue_close(library, book);
            let _ = self.queue_sent();
            return Ok(());
        }
        let mut queued = false;
        let result = self.change_once(
            Queued::Close {
                library: library.clone(),
                book,
            },
            |b| b.close_reader(library, book),
            || {
                queued = true;
                self.offline.queue_close(library, book)
            },
        );
        // Details that came while the book was open did not move the place of its copy.
        if result.is_ok()
            && !queued
            && let Some(wired) = self.remote_wired()
            && let Some(copy) = self.offline.copy_detail(library, book)
        {
            self.follow_reading(&wired, library, &copy);
        }
        match result {
            // The server of this Mac has no queue.
            Err(error) if error.kind == ErrorKind::Network => Ok(()),
            other => other,
        }
    }

    fn set_reading_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        if self.offline.is_open(library, book) {
            return self.offline.queue_position(library, book, position);
        }
        let mut queued = false;
        let result = self.change_once(
            // An online change has no time: the server dates it. The queue gives the
            // change its time (`Offline::queue_position`).
            Queued::Position {
                library: library.clone(),
                book,
                position: position.clone(),
                at: None,
            },
            |b| b.set_reading_position(library, book, position),
            || {
                queued = true;
                self.offline.queue_position(library, book, position)
            },
        );
        if !queued {
            self.offline.remember_position(library, book, position);
        }
        result
    }

    fn reading_time_left(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<ryn_api::TimeLeft> {
        // A book read from its copy on this Mac has no reading speed here.
        if self.offline.is_open(library, book) {
            return Ok(ryn_api::TimeLeft::default());
        }
        match self.lib(|b| b.reading_time_left(library, book, position)) {
            Err(error) if error.kind == ErrorKind::Network => Ok(ryn_api::TimeLeft::default()),
            other => other,
        }
    }

    fn search_book(&self, library: &LibraryId, book: BookId, query: &str) -> ApiResult<BookSearch> {
        if self.offline.is_open(library, book) {
            return self.offline.search_book(library, book, query);
        }
        self.lib(|b| b.search_book(library, book, query))
    }

    fn match_contexts(
        &self,
        library: &LibraryId,
        book: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        if self.offline.is_open(library, book) {
            return self.offline.match_contexts(library, book, matches);
        }
        self.lib(|b| b.match_contexts(library, book, matches))
    }
}

impl NotebookCalls for Client {
    ryn_api::area_calls!(NotebookCalls, client_calls);

    fn create_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        highlight: &NewHighlight,
    ) -> ApiResult<Annotation> {
        if self.offline.is_open(library, book) {
            return self.offline.queue_highlight(library, book, highlight);
        }
        self.change(
            |b| {
                let made = b.create_highlight(library, book, highlight)?;
                self.offline.keep_sent_highlight(library, book, &made);
                Ok(made)
            },
            || self.offline.queue_highlight(library, book, highlight),
        )
    }

    fn update_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        if self.offline.is_open(library, book) {
            return self.offline.queue_update(library, book, id, change);
        }
        self.change_once(
            Queued::Update {
                library: library.clone(),
                book,
                id: id.to_owned(),
                change: change.clone(),
            },
            |b| b.update_highlight(library, book, id, change),
            || self.offline.queue_update(library, book, id, change),
        )
    }

    fn delete_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        if self.offline.is_open(library, book) {
            return self.offline.queue_delete(library, book, id);
        }
        self.change_once(
            Queued::Delete {
                library: library.clone(),
                book,
                id: id.to_owned(),
            },
            |b| b.delete_highlight(library, book, id),
            || self.offline.queue_delete(library, book, id),
        )
    }

    /// A delete made while the book reads offline waits in the queue: its Undo is not
    /// offered then.
    fn restore_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        annotation: &Annotation,
    ) -> ApiResult<()> {
        if self.offline.is_open(library, book) {
            return Err(ApiError::other(text!("client-highlight-cannot-come-back")));
        }
        self.change_after_queue(|b| {
            b.restore_highlight(library, book, annotation)?;
            self.offline.keep_sent_highlight(library, book, annotation);
            Ok(())
        })
    }

    fn export_highlights(
        &self,
        library: &LibraryId,
        book: BookId,
        format: ryn_api::ExportFormat,
    ) -> ApiResult<ryn_api::HighlightExport> {
        Ok(ryn_api::export_highlights(
            &self.book(library, book)?,
            format,
        ))
    }

    fn save_word(&self, term: &str, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.change_once(
            Queued::Word {
                term: term.to_owned(),
                library: library.clone(),
                book,
            },
            |b| b.save_word(term, library, book),
            || self.offline.queue_word(term, library, book),
        )
    }

    fn my_words(&self, book: Option<&WordBook>) -> ApiResult<MyWords> {
        let words = self.lib(|b| b.my_words(book))?;
        Ok(if self.remote_wired().is_some() {
            self.local.regroup_words(words)
        } else {
            words
        })
    }

    fn search_words(&self, book: Option<&WordBook>, query: &str) -> ApiResult<MyWords> {
        Ok(self.my_words(book)?.matching(query))
    }
}

impl DictionaryCalls for Client {
    ryn_api::area_calls!(DictionaryCalls, client_calls);

    fn look_up(&self, paragraph: &str, position: u32) -> ApiResult<Option<Lookup>> {
        self.look_up_in_source(paragraph, position, None)
    }

    fn look_up_in(
        &self,
        paragraph: &str,
        position: u32,
        source: &str,
    ) -> ApiResult<Option<Lookup>> {
        self.look_up_in_source(paragraph, position, Some(source))
    }

    // The dictionaries belong to this Mac (the module doc).
    fn dictionaries(&self) -> ApiResult<Vec<ryn_api::DictionaryInfo>> {
        self.local.dictionaries()
    }

    fn set_dictionary_order(&self, names: &[String]) -> ApiResult<()> {
        self.local.set_dictionary_order(names)
    }

    fn download_dictionary(&self, name: &str) -> ApiResult<()> {
        self.local.download_dictionary(name)
    }

    fn stop_dictionary_download(&self, name: &str) -> ApiResult<()> {
        self.local.stop_dictionary_download(name)
    }

    fn remove_dictionary(&self, name: &str) -> ApiResult<()> {
        self.local.remove_dictionary(name)
    }

    fn speak(&self, text: &str, book: Option<&WordBook>) -> ApiResult<()> {
        if book.is_some() {
            self.restored()?;
        }
        let tag = match (book, self.remote_wired()) {
            (None, _) => None,
            (Some(book), Some(wired)) => wired.speech_tag(book).ok().flatten(),
            (Some(book), None) => match &*self.host.read() {
                Host::InProcess(server) => server.core().book_speech_tag(book),
                Host::Socket(wired) => wired.speech_tag(book).ok().flatten(),
            },
        };
        self.local.speak_tag(text, tag.as_deref());
        Ok(())
    }

    fn stop_speaking(&self) -> ApiResult<()> {
        self.local.stop_speaking()
    }

    fn voices(&self, language: &str) -> ApiResult<Vec<String>> {
        self.local.voices(language)
    }

    fn speak_settings(&self, languages: &[String]) -> ApiResult<SpeakSettings> {
        self.local.speak_settings(languages)
    }

    fn add_speak_language(&self, language: &str) -> ApiResult<()> {
        self.local.add_speak_language(language)
    }

    fn set_language_voice(&self, language: &str, voice: Option<&str>) -> ApiResult<()> {
        self.local.set_language_voice(language, voice)
    }

    fn download_voice_pack(&self, pack: &str) -> ApiResult<()> {
        self.local.download_voice_pack(pack)
    }

    fn stop_voice_pack_download(&self, pack: &str) -> ApiResult<()> {
        self.local.stop_voice_pack_download(pack)
    }

    fn remove_voice_pack(&self, pack: &str) -> ApiResult<()> {
        self.local.remove_voice_pack(pack)
    }

    fn play_voice_sample(&self, voice: &str) -> ApiResult<()> {
        self.local.play_voice_sample(voice)
    }

    fn ready_voices(&self, language: &str) -> ApiResult<Vec<VoiceOption>> {
        self.local.ready_voices(language)
    }

    fn listen(&self, request: &ListenRequest) -> ApiResult<ListenStart> {
        match &request.source {
            ListenSource::Book { library, book } => {
                self.restored()?;
                let fetch = self.book_fetch(library, *book);
                let voice = self.lib(|b| b.book_voice(library, *book)).ok();
                let file = self.narration_file(library, *book);
                self.local
                    .listen_with(request, fetch, voice, file.as_deref())
            }
            ListenSource::File(_) => self.local.listen(request),
        }
    }

    fn listen_state(&self) -> ApiResult<ListenState> {
        self.local.listen_state()
    }

    fn listen_control(&self, control: &ListenControl) -> ApiResult<()> {
        self.local.listen_control(control)
    }

    fn audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<AudiobookState> {
        self.restored()?;
        let (language, voice) = self.book_language_and_voice(library, book);
        // The state of an audiobook of this computer shows also while the other Mac cannot
        // be reached.
        let (language, voice) = (language.ok().flatten(), voice.ok());
        let listening = self.local.listening();
        Ok(listening.audiobook_state_with(
            &*self.local,
            library,
            book,
            language.as_deref(),
            voice.as_ref(),
        ))
    }

    fn create_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.restored()?;
        // An error of the read stops here: the voice of another language would remove the
        // audio of a stopped audiobook (`Core::create_audiobook_with`).
        let (language, voice) = self.book_language_and_voice(library, book);
        let (language, voice) = (language?, voice?);
        let fetch = self.book_fetch(library, book);
        self.local
            .create_audiobook_with(library, book, fetch, language.as_deref(), Some(&voice))
    }

    fn stop_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.local.stop_audiobook(library, book)
    }

    fn remove_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.local.remove_audiobook(library, book)
    }
}

impl Client {
    /// The EPUB file of a book that the reader reads, if it is on this computer: the narration of
    /// the book plays from it. The server of this Mac gives its path. For a book of another
    /// Mac, only a copy that reads offline is on this computer: the app does not download a book
    /// to listen.
    fn narration_file(&self, library: &LibraryId, book: BookId) -> Option<PathBuf> {
        if self.remote_wired().is_some() {
            return self.offline.book_file(library, book);
        }
        let detail = self.lib(|b| b.book(library, book)).ok()?;
        detail.reading_epub().map(|file| file.path.clone())
    }

    /// The chapters of a book of the libraries that the app shows, for listening on this
    /// computer: from the server of the library, or from the copy of a book that reads
    /// offline. `None` after the last chapter.
    fn book_fetch(&self, library: &LibraryId, book: BookId) -> ryn_core::listening::Fetch {
        let backend = self.libraries_backend();
        let offline = self.offline.clone();
        let library = library.clone();
        Arc::new(move |index| {
            let chapter = if offline.is_open(&library, book) {
                offline.reader_chapter(&library, book, index)
            } else {
                backend.reader_chapter(&library, book, index)
            };
            match chapter {
                Ok(chapter) => Ok(Some(chapter)),
                Err(e) if e.kind == ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e),
            }
        })
    }

    /// The first language (`None` for a book without a language) and the voice of a book of
    /// the libraries that the app shows.
    fn book_language_and_voice(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> (ApiResult<Option<String>>, ApiResult<BookVoice>) {
        let language = self
            .lib(|b| b.book(library, book))
            .map(|d| d.row.languages.into_iter().next());
        (language, self.lib(|b| b.book_voice(library, book)))
    }
}

impl ServerCalls for Client {
    ryn_api::area_calls!(ServerCalls, client_calls);

    fn connection(&self) -> ApiResult<Connection> {
        self.restored()?;
        Ok(self.state.lock().clone())
    }

    fn server_status(&self) -> ApiResult<ServerStatus> {
        let mut status = match &*self.host.read() {
            Host::InProcess(server) => server.status(),
            Host::Socket(wired) => wired.server_status()?,
        };
        if let Some(server) = self.in_process() {
            status.enabled = server.config().enabled;
        }
        Ok(status)
    }

    fn set_server_enabled(&self, on: bool) -> ApiResult<()> {
        // A client with a host finder is a command of `readwyn-cli`: it never holds the
        // libraries itself, so it never takes them back from the background server.
        if self.host_finder.lock().is_some() {
            return Err(ApiError::invalid(text!("client-server-switch-in-the-app")));
        }
        if !on {
            return self.take_back_from_agent();
        }
        // Readwyn server is off while the app shows the libraries of another Mac.
        self.restored()?;
        if self.remote_wired().is_some() {
            return Err(ApiError::invalid(text!(
                "client-choose-this-mac-for-server"
            )));
        }
        self.hand_over_to_agent(|server| server.save_enabled(true))
    }

    /// The process that holds the server of this Mac resets its settings and its key, also
    /// while the app shows another device: the reset never goes to another device. The app
    /// resets `access.json` itself: the background server shares its container.
    fn reset_damaged_file(&self, file: ryn_api::DamagedFile) -> ApiResult<()> {
        match file {
            ryn_api::DamagedFile::FolderAccess => self.local.reset_damaged_file(file),
            ryn_api::DamagedFile::ServerSettings | ryn_api::DamagedFile::ServerKey => self
                .server_call(|host| match host {
                    Host::InProcess(server) => server.reset_damaged_file(file),
                    Host::Socket(wired) => wired.reset_damaged_file(file),
                }),
        }
    }

    fn connected_macs(&self) -> ApiResult<ConnectedMacs> {
        self.server_call(|host| match host {
            Host::InProcess(server) => Ok(server.connected_macs()),
            Host::Socket(wired) => wired.connected_macs(),
        })
    }

    fn answer_request(
        &self,
        id: &str,
        at: ryn_api::Timestamp,
        allow: bool,
        level: Level,
    ) -> ApiResult<()> {
        self.server_call(|host| match host {
            Host::InProcess(server) => server.answer_request_shown(id, at, allow, level),
            Host::Socket(wired) => wired.answer_request(id, at, allow, level),
        })
    }

    fn reader_apps(&self) -> ApiResult<ryn_api::ReaderApps> {
        self.server_call(|host| match host {
            Host::InProcess(server) => Ok(server.reader_apps()),
            Host::Socket(wired) => wired.reader_apps(),
        })
    }

    fn connect_to(&self, address: &str) -> ApiResult<Connection> {
        self.restored()?;
        let address = address.trim().to_owned();
        let endpoint = Endpoint::tcp(&address)?;
        let waiting = self.pending_of(&address);
        *self.pending.lock() = None;
        // The server proves its key before this Mac sends a frame. A server ID with a
        // pinned key must show that key: the pin of a pairing, or the key of the server
        // that took the request that waits at this address.
        let pins = |id: &str| {
            self.pinned_of(id).or_else(|| {
                waiting
                    .as_ref()
                    .and_then(|(_, asked)| asked.as_ref())
                    .filter(|asked| asked.server_id == id)
                    .map(|asked| asked.pinned.clone())
            })
        };
        let check = pin_check(&pins);
        let status = Link::status(&endpoint, &self.identity, &check);
        drop(check);
        let greeting = match status {
            Ok(greeting) => greeting,
            Err(failure) => return Ok(self.failed(&address, endpoint, failure)),
        };
        // A store of secrets that does not read (another program holds it) is no Mac
        // without a key: the step stops with the message of the fault.
        self.secrets
            .get(&secret_name(&greeting.server_id))
            .map_err(ApiError::other)?;
        let key = self.key_of(&greeting.server_id);
        // The owner can have allowed the request while no check of this Mac ran: the key of
        // the request is then the key for the server.
        let allowed = waiting
            .clone()
            .filter(|_| greeting.status == MacStatus::Paired)
            .and_then(|(mac, asked)| paired_as_asked(Some(mac), asked))
            .filter(|paired| paired.server_id == greeting.server_id);
        if greeting.status == MacStatus::Waiting
            && let Some((key, asked)) = waiting
        {
            *self.pending.lock() = Some(Pending {
                address: address.clone(),
                endpoint: endpoint.clone(),
                key: Some(key),
                asked,
            });
        }
        let failure = match Link::open(&endpoint, &self.identity, key.as_ref()) {
            Ok(link) => return self.connected(&address, endpoint, link, key),
            Err(failure) => failure,
        };
        // No key yet, or the key of a pairing that the owner removed before the request.
        if !matches!(failure, Failure::Unreachable(_))
            && let Some(paired) = allowed
            && let Ok(link) = Link::open(&endpoint, &self.identity, Some(&paired))
        {
            return self.connected_as_asked(&address, endpoint, link, paired);
        }
        Ok(self.failed(&address, endpoint, failure))
    }

    fn pair_with_code(&self, code: &str) -> ApiResult<Connection> {
        self.restored()?;
        let pending = self.pending()?;
        let key = HybridKey::generate();
        // A server ID that has a pinned key pairs again only if it proves that key.
        let pins = |id: &str| self.pinned_of(id);
        match Link::pair_with_code(&pending.endpoint, &self.identity, &key, code, &pins) {
            Ok((link, pinned)) => {
                let paired = PairedKey {
                    server_id: link.welcome.server_id.clone(),
                    mac: key,
                    pinned,
                };
                self.store_key(&paired)?;
                self.connected(&pending.address, pending.endpoint, link, Some(paired))
            }
            Err(failure) => Ok(self.failed(&pending.address, pending.endpoint, failure)),
        }
    }

    fn ask_to_pair(&self) -> ApiResult<Connection> {
        self.restored()?;
        let pending = self.pending()?;
        let key = HybridKey::generate();
        // The key goes to the Keychain before the request: if the app quits on the way,
        // the request that the server keeps still has its key here.
        let name = pending_secret_name(&pending.address);
        self.secrets
            .set(&name, &PendingItem::text(&key, None))
            .map_err(ApiError::other)?;
        let pins = |id: &str| self.pinned_of(id);
        let (failure, asked) = Link::ask_to_pair(&pending.endpoint, &self.identity, &key, &pins);
        if let Some(asked) = &asked {
            self.secrets
                .set(&name, &PendingItem::text(&key, Some(asked)))
                .map_err(ApiError::other)?;
        }
        if let Some(pending) = self.pending.lock().as_mut() {
            pending.key = Some(key);
            pending.asked = asked;
        }
        let connection = self.failed(&pending.address, pending.endpoint, failure);
        // The request still waits if the app quits.
        self.save_connection()?;
        Ok(connection)
    }

    fn use_this_mac(&self) -> ApiResult<Connection> {
        // The choice of this Mac replaces the choice of `connection.json`: it does not need
        // the file to read. `connection.json` keeps the choice first. If the file cannot keep
        // it, the call gives the message of the fault and changes nothing: the app goes on
        // with the server that the file names. Once the file keeps this Mac, an error of its
        // read at the start is over. A file that does not parse (a newer version wrote it,
        // or it is damaged) stays beside the new one as `connection.json.unread-<time>`
        // (`ryn_core::config::set_aside`): the choice of the user replaces it, but its
        // bytes are not lost, and no later copy writes over them.
        let mut unrestored = self.unrestored.lock();
        let connection = Connection::this_mac(self.identity.mac_name.clone());
        let path = self.connection_file();
        if let Ok(bytes) = fs::read(&path)
            && parse_connection(&bytes).is_err()
        {
            ryn_core::config::set_aside(&path, &bytes, "unread", ryn_api::Timestamp::now())?;
        }
        // The choice of the user goes into the file, also over a target of a newer
        // version that this version read as this Mac.
        let set = ["/target".to_owned()];
        self.write_connection_set(
            &ConnectionFile {
                target: Target::ThisMac,
                server_id: None,
                server_name: None,
                level: connection.level,
                waiting: None,
            },
            &set,
        )?;
        self.leave_remote();
        *self.pending.lock() = None;
        let connection = self.set_state(connection);
        *unrestored = None;
        Ok(connection)
    }

    fn forget_server(&self, server_id: &str) -> ApiResult<Connection> {
        self.restored()?;
        let state = self.state.lock().clone();
        // Only the pin that refused the device at the address of the connection: a
        // click cannot forget a good pin, or the pin of another server.
        let refused =
            state.state == LinkState::Denied && state.refused_pin.as_deref() == Some(server_id);
        let address = match (&state.target, refused) {
            (Target::AnotherMac { address }, true) => address.clone(),
            _ => {
                return Err(ApiError::invalid(text!("client-forget-only-another-key")));
            }
        };
        let endpoint = Endpoint::tcp(&address)?;
        self.secrets
            .delete(&secret_name(server_id))
            .map_err(ApiError::other)?;
        // As for a Mac without its key: the code entry, or a request to pair.
        *self.pending.lock() = Some(Pending {
            address: address.clone(),
            endpoint,
            key: None,
            asked: None,
        });
        Ok(self.set_state(self.remote_connection(
            &address,
            LinkState::NeedsPairing,
            &state.name,
            None,
            None,
        )))
    }

    fn check_connection(&self) -> ApiResult<Connection> {
        self.restored()?;
        let host_down = match &*self.host.read() {
            Host::Socket(wired) => wired
                .pool()
                .call::<()>(ryn_protocol::wire::Call::Ping)
                .is_err(),
            Host::InProcess(_) => false,
        };
        if host_down {
            self.recover_host();
        }
        let state = self.state.lock().clone();
        match state.state {
            LinkState::Waiting => {
                let pending = self.pending()?;
                // The server that took the request must show the key that it showed then.
                let pins = |id: &str| self.pinned_of(id);
                let check: ProofCheck<'_> = match &pending.asked {
                    Some(asked) => Box::new(only(
                        &asked.server_id,
                        &asked.pinned,
                        text!("client-not-the-asked", name = asked.pinned.name.as_str()),
                    )),
                    None => Box::new(pin_check(&pins)),
                };
                let check: KeyCheck = &*check;
                let status = Link::status(&pending.endpoint, &self.identity, check);
                // The state, if the user ended the wait while the check ran (Cancel, or another
                // server): an answer that comes after that changes nothing.
                let ended = || Some(self.state.lock().clone()).filter(|now| *now != state);
                if let Some(now) = ended() {
                    return Ok(now);
                }
                match status {
                    Ok(greeting) if greeting.status == MacStatus::Paired => {
                        let paired = paired_as_asked(pending.key.clone(), pending.asked.clone());
                        let link = Link::open(&pending.endpoint, &self.identity, paired.as_ref());
                        if let Some(now) = ended() {
                            return Ok(now);
                        }
                        match (link, paired) {
                            (Ok(link), Some(paired)) => self.connected_as_asked(
                                &pending.address,
                                pending.endpoint,
                                link,
                                paired,
                            ),
                            (Ok(link), None) => {
                                self.connected(&pending.address, pending.endpoint, link, None)
                            }
                            (Err(Failure::Unreachable(_)), _) => Ok(state),
                            (Err(failure), _) => {
                                Ok(self.failed(&pending.address, pending.endpoint, failure))
                            }
                        }
                    }
                    Ok(greeting) if greeting.status == MacStatus::Denied => {
                        Ok(self.set_state(self.remote_connection(
                            &pending.address,
                            LinkState::Denied,
                            &greeting.server_name,
                            None,
                            Some(text!(
                                "client-did-not-allow-this-mac",
                                name = greeting.server_name.as_str()
                            )),
                        )))
                    }
                    // The server keeps the request while the network is away: the wait goes
                    // on, and the next check sees the answer of the owner.
                    Ok(_) | Err(Failure::Unreachable(_)) => Ok(state),
                    Err(failure) => Ok(self.failed(&pending.address, pending.endpoint, failure)),
                }
            }
            _ => {
                // The level may have changed on the other Mac, or the owner answered the
                // access request.
                if self.refresh_standing() {
                    let _ = self.flush_offline();
                }
                Ok(self.state.lock().clone())
            }
        }
    }

    fn ask_for_level(&self, level: Level) -> ApiResult<Connection> {
        self.restored()?;
        let Some(wired) = self.remote_wired() else {
            return Err(ApiError::invalid(text!("client-no-access-request-here")));
        };
        let result = wired.ask_for_level(level);
        self.note(&wired, &result);
        result?;
        self.change_state_of(&wired, |state| {
            state.asked_for = Some(level);
            state.message = None;
        });
        self.connection()
    }

    fn answer_access_request(
        &self,
        id: &str,
        allow: bool,
        level: Level,
        at: ryn_api::Timestamp,
    ) -> ApiResult<()> {
        self.server_call(|host| match host {
            Host::InProcess(server) => server.answer_access_request_shown(id, allow, level, at),
            Host::Socket(wired) => wired.answer_access_request(id, allow, level, at),
        })
    }

    fn pending_changes(&self) -> ApiResult<PendingChanges> {
        self.restored()?;
        self.offline.read_pending()
    }

    fn take_refused_books(&self) -> ApiResult<Vec<ryn_api::RefusedBook>> {
        Ok(std::mem::take(&mut *self.refused.lock()))
    }
}

impl OfflineCalls for Client {
    ryn_api::area_calls!(OfflineCalls, client_calls);

    fn set_available_offline(&self, library: &LibraryId, book: BookId, on: bool) -> ApiResult<()> {
        self.restored()?;
        let Some(wired) = self.remote_wired() else {
            return Err(ApiError::invalid(text!("client-books-always-available")));
        };
        if !on {
            return self.offline.forget_book(library, book);
        }
        // A Guest Mac keeps nothing.
        let connection = self.connection()?;
        if !connection.effective_level().can_save() {
            return Err(ApiError::new(
                ErrorKind::Forbidden,
                text!("client-guest-needs-read", name = connection.name.as_str()),
            ));
        }
        let detail = self.book(library, book)?;
        let file = wired.book_file(library, book)?;
        self.offline.keep_book(library, &detail, &file, false)?;
        // The copy opens where the reader of the server opens the book now, so a page turn
        // offline goes on from there (`Client::follow_reading`). Without the position, it
        // opens at the start.
        self.follow_reading(&wired, library, &detail);
        Ok(())
    }

    fn offline_books(&self, library: &LibraryId) -> ApiResult<Vec<BookId>> {
        self.restored()?;
        Ok(self.offline.books(library))
    }

    fn offline_storage(&self) -> ApiResult<OfflineBooks> {
        self.restored()?;
        Ok(self.offline.kept_storage())
    }

    fn remove_offline_books(&self) -> ApiResult<()> {
        self.restored()?;
        self.offline.forget_all_kept()
    }

    fn send_queued(&self, mark: &str, change: &Queued) -> ApiResult<()> {
        self.lib(|b| b.send_queued(mark, change))
    }
}

impl StatsCalls for Client {
    ryn_api::area_calls!(StatsCalls, client_calls);

    // The days start at midnight in the time zone of this Mac, also for the libraries of
    // another Mac.

    fn reading_stats(&self, query: &ryn_api::StatsQuery) -> ApiResult<ryn_api::ReadingStats> {
        let query = self.stats_query(query);
        self.lib(|b| b.reading_stats(&query))
    }

    fn year_review(
        &self,
        query: &ryn_api::StatsQuery,
        year: i32,
    ) -> ApiResult<ryn_api::YearReview> {
        let query = self.stats_query(query);
        self.lib(|b| b.year_review(&query, year))
    }

    fn year_review_card(
        &self,
        library: &ryn_api::LibraryId,
    ) -> ApiResult<Option<ryn_api::ReviewTeaser>> {
        self.restored()?;
        let in_process = matches!(&*self.host.read(), Host::InProcess(_));
        if self.remote_wired().is_none() && in_process {
            return self.local.year_review_card(library);
        }
        // The season and the closed cards belong to this Mac; the figures to the server
        // that holds the libraries: another Mac, or the background server of this Mac. The
        // app's own core opens no library that another process holds.
        let Some((year, closed)) = self.local.review_season(library)? else {
            return Ok(None);
        };
        let query = self.stats_query(&ryn_api::StatsQuery {
            scope: ryn_api::StatsScope::Library(library.clone()),
            range: ryn_api::StatsRange::Year,
            day: Some(ryn_api::Day::new(year, 1, 1)),
            zone: None,
            years_of: None,
        });
        // The card takes the figures of the summary card of the story of the year, so the
        // two never disagree (`ryn_api::stats::teaser_of`).
        match self.lib(|b| b.year_review(&query, year)) {
            Ok(story) => Ok(ryn_api::stats::teaser_of(&story, closed)),
            Err(error) if matches!(error.kind, ErrorKind::Network | ErrorKind::Forbidden) => {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    fn close_year_review_card(&self, library: &ryn_api::LibraryId, year: i32) -> ApiResult<()> {
        self.local.close_year_review_card(library, year)
    }
}

impl Library3dCalls for Client {
    ryn_api::area_calls!(Library3dCalls, client_calls);

    fn library_3d_settings(&self) -> ApiResult<ryn_api::Library3dSettings> {
        self.local.library_3d_settings()
    }

    fn set_library_3d_settings(&self, settings: &ryn_api::Library3dSettings) -> ApiResult<()> {
        self.local.set_library_3d_settings(settings)
    }

    fn library_3d_materials(&self, tier: Option<&str>) -> ApiResult<ryn_api::Library3dMaterials> {
        self.local.library_3d_materials(tier)
    }

    fn download_library_3d_materials(&self, tier: &str) -> ApiResult<()> {
        self.local.download_library_3d_materials(tier)
    }

    fn stop_library_3d_materials_download(&self) -> ApiResult<()> {
        self.local.stop_library_3d_materials_download()
    }

    fn remove_library_3d_materials(&self) -> ApiResult<()> {
        self.local.remove_library_3d_materials()
    }

    fn library_3d_books(&self, library: &LibraryId) -> ApiResult<Vec<ryn_api::Library3dBook>> {
        self.lib(|b| b.library_3d_books(library))
    }
}

impl HealthCalls for Client {
    ryn_api::area_calls!(HealthCalls, client_calls);

    fn library_health(&self, library: &LibraryId) -> ApiResult<ryn_api::health::LibraryHealth> {
        self.lib(|b| b.library_health(library))
    }

    fn health_findings(
        &self,
        library: &LibraryId,
        check: ryn_api::health::Check,
    ) -> ApiResult<ryn_api::health::Findings> {
        self.lib(|b| b.health_findings(library, check))
    }

    fn found_details(&self, job: ryn_api::JobId) -> ApiResult<ryn_api::health::FoundDetails> {
        self.lib(|b| b.found_details(job))
    }
}

impl AppCalls for Client {
    ryn_api::area_calls!(AppCalls, client_calls);

    fn sandboxed(&self) -> bool {
        self.local.sandboxed()
    }

    fn remember_folder(&self, folder: &Path, with: ryn_api::FolderUse) -> ApiResult<()> {
        // The bookmark is in the container that the background server shares.
        self.local.remember_folder(folder, with)
    }

    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        self.local.reader_settings()
    }

    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        self.local.set_reader_settings(settings)
    }

    fn reader_fonts(&self) -> ApiResult<Vec<AddedFont>> {
        self.local.reader_fonts()
    }

    fn add_reader_font(&self, file: &Path) -> ApiResult<AddedFont> {
        self.local.add_reader_font(file)
    }

    fn remove_reader_font(&self, id: u64) -> ApiResult<()> {
        self.local.remove_reader_font(id)
    }

    fn appearance(&self) -> ApiResult<Appearance> {
        self.local.appearance()
    }

    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        self.local.set_appearance(appearance)
    }

    // The icon of the app belongs to this computer.
    fn accent_icon(&self, accent: Accent, program: &Path) -> ApiResult<Option<PathBuf>> {
        self.local.accent_icon(accent, program)
    }

    fn download_accent_icon(&self, accent: Accent, program: &Path) -> ApiResult<PathBuf> {
        self.local.download_accent_icon(accent, program)
    }

    fn update_notices(&self) -> ApiResult<Vec<ryn_api::UpdateNotice>> {
        // The check belongs to this computer; the server of another device tells its
        // version and its system in the handshake. The server of this computer is the
        // app itself.
        let server = self.remote.read().as_ref().and_then(|remote| {
            let welcome = remote.wired.pool().welcome()?;
            Some(ryn_core::updates::ServerVersion {
                name: remote.server_name.clone(),
                version: welcome.server_version,
                platform: welcome.server_platform,
            })
        });
        Ok(self.local.update_notices_with(server.as_ref()))
    }

    fn dismiss_update(&self, kind: ryn_api::UpdateKind, version: &str) -> ApiResult<()> {
        self.local.dismiss_update(kind, version)
    }

    // The reports belong to the app and the background server of this computer. The calls
    // `crash_report` and `dismiss_crash_report` never go over the wire: a Mac that shows the
    // libraries of another Mac shows its own reports.
    fn crash_report(&self) -> ApiResult<Option<ryn_api::CrashReport>> {
        self.local.crash_report()
    }

    fn dismiss_crash_report(&self, report: &ryn_api::CrashReport) -> ApiResult<()> {
        self.local.dismiss_crash_report(report)
    }

    fn command_line(&self) -> ApiResult<Option<ryn_api::CommandLine>> {
        self.local.command_line()
    }

    fn install_command_line(&self) -> ApiResult<ryn_api::CommandLine> {
        self.local.install_command_line()
    }

    // The bookmarks are in the container that the background server and the command-line
    // program share.
    fn command_line_folders(&self) -> ApiResult<Vec<PathBuf>> {
        self.local.command_line_folders()
    }

    fn allow_command_line_folder(&self, folder: &Path) -> ApiResult<Vec<PathBuf>> {
        self.local.allow_command_line_folder(folder)
    }

    fn remove_command_line_folder(&self, folder: &Path) -> ApiResult<Vec<PathBuf>> {
        self.local.remove_command_line_folder(folder)
    }

    // The language and the fonts of the scripts belong to this computer.
    fn language_setting(&self) -> ApiResult<ryn_api::LanguageSetting> {
        self.local.language_setting()
    }

    fn set_language(&self, language: Option<&str>) -> ApiResult<()> {
        self.local.set_language(language)
    }

    fn close_language_offer(&self, language: &str) -> ApiResult<()> {
        self.local.close_language_offer(language)
    }

    fn script_fonts(&self) -> ApiResult<Vec<ryn_api::ScriptFont>> {
        self.local.script_fonts()
    }

    fn download_script_font(&self, script: ryn_api::Script) -> ApiResult<()> {
        self.local.download_script_font(script)
    }

    fn stop_script_font_download(&self, script: ryn_api::Script) -> ApiResult<()> {
        self.local.stop_script_font_download(script)
    }

    fn remove_script_font(&self, script: ryn_api::Script) -> ApiResult<()> {
        self.local.remove_script_font(script)
    }

    fn set_script_font_use(
        &self,
        script: ryn_api::Script,
        used: ryn_api::ScriptFontUse,
    ) -> ApiResult<()> {
        self.local.set_script_font_use(script, used)
    }

    fn script_font_faces(&self, script: ryn_api::Script) -> ApiResult<Vec<Vec<u8>>> {
        self.local.script_font_faces(script)
    }
}

impl Client {
    fn look_up_in_source(
        &self,
        paragraph: &str,
        position: u32,
        source: Option<&str>,
    ) -> ApiResult<Option<Lookup>> {
        let Some(mut lookup) = self
            .local
            .look_up_plain(paragraph, position as usize, source)?
        else {
            return Ok(None);
        };
        let terms: Vec<String> = lookup.readings.iter().map(|r| r.text.clone()).collect();
        let saved = match (self.remote_wired(), &*self.host.read()) {
            (Some(wired), _) => wired.words_saved(&terms),
            (None, Host::InProcess(server)) => server.core().words_saved(&terms),
            (None, Host::Socket(wired)) => wired.words_saved(&terms),
        }
        .unwrap_or_else(|_| vec![false; terms.len()]);
        for (reading, saved) in lookup.readings.iter_mut().zip(saved) {
            reading.saved = saved;
        }
        Ok(Some(lookup))
    }
}

impl Client {
    fn stats_query(&self, query: &ryn_api::StatsQuery) -> ryn_api::StatsQuery {
        let mut query = query.clone();
        if query.zone.is_none() {
            query.zone = ryn_core::stats::zone::local_zone_name();
        }
        query
    }
}

/// The backend of `host`: the core of the server in this process, or the socket.
fn backend_of(host: &Host) -> Arc<dyn Backend> {
    match host {
        Host::InProcess(server) => server.core().clone(),
        Host::Socket(wired) => wired.clone(),
    }
}

/// Whether a change of the reading data whose call failed goes to the offline queue
/// ([`Client::change`]), and whether a book that did not open opens from its offline copy
/// (`open_reader`): only after a network error of the other Mac that the app shows
/// (`remote`).
/// On this Mac the queue has no server. A network error there is the answer of the process
/// that held the libraries and stopped: the user reads its message (`fault-network-lost`),
/// not that another computer cannot be reached.
fn goes_to_queue<T>(remote: bool, result: &ApiResult<T>) -> bool {
    remote && matches!(result, Err(e) if e.kind == ErrorKind::Network)
}

/// Whether a call on the server of this Mac that failed runs once more after the app took
/// the libraries back ([`Client::recover_host`]). Only a call that did not run in the
/// stopped process runs again:
/// - A call whose answer was lost (`fault-network-lost`, which the pool gives for a call
///   that went out) may have run there, and a second run would save its change twice: the
///   user gets the message of the fault instead.
/// - A call that went through a socket (`socket`) and got the mark
///   [`ErrorMark::LibrariesClosed`] ran in the other process until it found the libraries
///   closed: it may have done a part of its work. A call that the other process refused
///   before it ran has the mark [`ErrorMark::NotRun`], and runs again.
/// - In this process, `ryn_core::libraries_closed` refuses a call at its access to the
///   libraries that the switch "Readwyn server" gave up: it runs again.
///
/// The marks do not depend on the language: the other process can answer in another one.
/// The message of `fault-network-lost` comes from the pool of this process.
fn runs_again<T>(result: &ApiResult<T>, socket: bool) -> bool {
    matches!(result, Err(e) if e.kind == ErrorKind::Network
        && e.message != ryn_api::fault::Fault::NetworkLost.message()
        && !(socket && e.mark == Some(ErrorMark::LibrariesClosed)))
}

#[cfg(test)]
#[path = "client_remote_cache_stays_in_its_folder_tests.rs"]
mod client_remote_cache_stays_in_its_folder_tests;

#[cfg(test)]
#[path = "client_restored_server_id_stays_in_the_cache_tests.rs"]
mod client_restored_server_id_stays_in_the_cache_tests;

#[cfg(test)]
#[path = "client_unreachable_keeps_the_network_fault_tests.rs"]
mod client_unreachable_keeps_the_network_fault_tests;

#[cfg(test)]
#[path = "client_flush_fault_shows_in_the_connection_tests.rs"]
mod client_flush_fault_shows_in_the_connection_tests;

#[cfg(test)]
#[path = "client_unread_connection_file_tests.rs"]
mod client_unread_connection_file_tests;

#[cfg(test)]
#[path = "client_device_copy_gone_tests.rs"]
mod client_device_copy_gone_tests;

#[cfg(all(test, unix))]
#[path = "client_connection_file_keeps_the_choice_tests.rs"]
mod client_connection_file_keeps_the_choice_tests;

#[cfg(test)]
#[path = "client_lost_answer_runs_once_tests.rs"]
mod client_lost_answer_runs_once_tests;
