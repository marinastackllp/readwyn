use ryn_text::text;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use parking_lot::{Mutex, MutexGuard, RwLock};
use ryn_api::calls::*;
use ryn_api::fault::is_file_fault;
use ryn_api::server::ChosenServer;
use ryn_api::*;
use ryn_core::{Core, SecretStore};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Greeting, MacStatus, Standing};
use ryn_server::{LibraryLock, Server};
use serde::{Deserialize, Serialize};

use crate::chosen_server::{self, Kept, Place, Unread};
use crate::conn::{
    Asked, Endpoint, Failure, Identity, KeyCheck, Link, PairedKey, Pinned, Pool, only, pin_check,
};
use crate::device::{BookFiles, DeviceCopy};
use crate::list_file::ListFile;
use crate::offline::{Offline, OpenReading, Queued, highlight_change, row_reading_changed};
use crate::refused_notes::RefusedNotes;
use crate::saved_fields::{self, SavedField};
use crate::waiting_notes::WaitingNotes;
use crate::wired::Wired;

pub trait Agent: Send + Sync {
    fn register(&self) -> ApiResult<()>;
    fn unregister(&self) -> ApiResult<()>;
    fn is_loaded(&self) -> bool {
        false
    }
    fn time_to_start_or_stop(&self) -> Duration {
        Duration::from_secs(20)
    }
}

pub struct NoAgent;

impl Agent for NoAgent {
    fn register(&self) -> ApiResult<()> {
        Err(ApiError::other(text!("client-server-needs-app")))
    }

    fn unregister(&self) -> ApiResult<()> {
        Ok(())
    }
}

pub enum Host {
    InProcess(Arc<Server>),
    Socket(Arc<Wired>),
}

type ProofCheck<'a> =
    Box<dyn Fn(&ryn_protocol::wire::ServerProof, bool) -> Result<(), Failure> + 'a>;

struct Remote {
    wired: Arc<Wired>,
    server_id: String,
    server_name: String,
}

struct PreviewCopy {
    preview: u64,
    direction: SyncDirection,
    mount: PathBuf,
    copy: DeviceCopy,
}

#[derive(Clone)]
struct Pending {
    address: String,
    endpoint: Endpoint,
    key: Option<HybridKey>,
    asked: Option<Asked>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct ConnectionFile {
    target: Target,
    server_id: Option<String>,
    server_name: Option<String>,
    level: Option<Level>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    waiting: Option<String>,
}

/// No core gives an ID as large as this bit.
const LOCAL_JOB: u64 = 1 << 62;

pub struct Client {
    local: Arc<Core>,
    identity: Identity,
    secrets: Arc<dyn SecretStore>,
    agent: Arc<dyn Agent>,
    host: RwLock<Host>,
    /// Held while the libraries move. Without it, a second thread waits 20 s for a lock that its
    /// own process holds.
    taking_back: Mutex<()>,
    remote: RwLock<Option<Remote>>,
    pending: Mutex<Option<Pending>>,
    state: Mutex<Connection>,
    /// The number of the newest choice of a connection. A call holds the lock while it stores its
    /// result, and stores nothing after a newer choice. Take it before the locks above.
    choice: Mutex<u64>,
    /// Take it before `choice`.
    asking: Mutex<()>,
    pub(crate) offline: Arc<Offline>,
    settling: Arc<AtomicBool>,
    /// Each thread that writes an offline copy holds one.
    copy_threads: Arc<()>,
    device_copies: Mutex<Vec<PreviewCopy>>,
    preview_mount: Mutex<Option<PathBuf>>,
    unrestored: Mutex<Option<ApiError>>,
    /// Not in `unrestored`: a read of the key can hold that lock while the user types a password.
    unread: RwLock<Option<Arc<Unread>>>,
    copy_name_limit: std::sync::atomic::AtomicUsize,
    host_finder: Mutex<Option<HostFinder>>,
    pub(crate) waiting_notes: WaitingNotes,
    typed_details: ListFile,
    pub(crate) refused_notes: RefusedNotes,
}

pub type HostFinder = Box<dyn Fn() -> ApiResult<Arc<Wired>> + Send + Sync>;

fn secret_name(server_id: &str) -> String {
    // Not UI text: a key of the keychain.
    format!("server-key:{server_id}")
}

#[derive(Serialize, Deserialize)]
struct KeyItem {
    mac: serde_json::Value,
    server: Pinned,
}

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

fn paired_key(server_id: &str, text: &str) -> Option<PairedKey> {
    let item: KeyItem = serde_json::from_str(text).ok()?;
    Some(PairedKey {
        server_id: server_id.to_owned(),
        mac: key_of_value(&item.mac)?,
        pinned: item.server,
    })
}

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

fn flush_message(message: Option<String>, result: &ApiResult<()>) -> Option<String> {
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

fn parse_connection(bytes: &[u8]) -> serde_json::Result<ConnectionFile> {
    serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(bytes))
}

/// On Windows, a rename over a file that another program holds gives "access denied". Only an open
/// gives the sharing violation.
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

fn keep_shown_fields(stored: &mut Annotation, shown: &Annotation, waiting: &Queued) {
    if let Queued::Update { id, change, .. } = waiting
        && *id == stored.id
    {
        let fields = HighlightChange {
            note: change.note.as_ref().map(|_| shown.note.clone()),
            color: change.color.map(|_| shown.color),
            replaces: vec![stored.note.clone()],
            ..HighlightChange::default()
        };
        ryn_api::queue::apply_change(stored, &fields);
    }
}

fn settle(offline: &Offline, wired: &Wired, copies: &[(LibraryId, BookId)]) {
    for (library, book) in copies {
        let seen = offline.changes_of(library, *book);
        match wired.book(library, *book) {
            // A guest gets no notes, so no read can settle a copy now.
            Ok(detail) if detail.guest_sees.is_some() => return,
            Ok(detail) => take_detail(offline, wired, library, (&detail, seen)),
            Err(error) if error.kind == ErrorKind::Network => return,
            Err(_) => {}
        }
    }
}

fn take_detail(
    offline: &Offline,
    wired: &Wired,
    library: &LibraryId,
    (detail, seen): (&BookDetail, u64),
) {
    offline.remember_detail(library, (detail, seen));
    // `open_position` refuses a guest.
    if detail.guest_sees.is_none() && offline.needs_place(library, detail.row.id) {
        follow_reading(offline, wired, library, detail);
    }
}

fn keep_for_reader(
    offline: &Offline,
    wired: &Wired,
    (library, book): (&LibraryId, BookId),
    position: Option<ReadingPosition>,
) {
    let seen = offline.changes_of(library, book);
    let Ok(detail) = wired.book(library, book) else {
        return;
    };
    offline.remember_detail(library, (&detail, seen));
    let kept = reading_file(wired, library, &detail)
        .and_then(|file| offline.keep_book(library, (&detail, seen), &file, true));
    // After the details: the reading can end meanwhile.
    if kept.is_ok()
        && !follow_reading(offline, wired, library, &detail)
        && let Some(place) = position
    {
        offline.remember_first_position(library, book, &place);
    }
}

/// `true`: the library answered.
fn follow_reading(
    offline: &Offline,
    wired: &Wired,
    library: &LibraryId,
    detail: &BookDetail,
) -> bool {
    let book = detail.row.id;
    if !detail.is_comic()
        && let Some(seen) = offline.place_changes_of(library, book)
        && let Ok(position) = wired.open_position(library, book)
    {
        offline.remember_server_position(library, book, (position.as_ref(), seen));
        return true;
    }
    false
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
        offline.sweep_all();
        let waiting_notes = WaitingNotes::new(&local.paths().app_support);
        let typed_details = ListFile(local.paths().app_support.join("typed-details.json"));
        let refused_notes = RefusedNotes::new(&local.paths().app_support);
        // Not UI text: the name of a folder.
        crate::files::sweep_caches(&local.paths().cache_root.join("Remote"));
        let client = Client {
            state: Mutex::new(Connection::this_mac(identity.mac_name.clone())),
            choice: Mutex::new(0),
            local,
            identity,
            secrets,
            agent,
            host: RwLock::new(host),
            taking_back: Mutex::new(()),
            remote: RwLock::new(None),
            pending: Mutex::new(None),
            asking: Mutex::new(()),
            offline,
            settling: Arc::default(),
            copy_threads: Arc::default(),
            device_copies: Mutex::new(Vec::new()),
            preview_mount: Mutex::new(None),
            unrestored: Mutex::new(None),
            unread: RwLock::new(None),
            copy_name_limit: std::sync::atomic::AtomicUsize::new(ryn_device::files::MAX_NAME_BYTES),
            host_finder: Mutex::new(None),
            waiting_notes,
            typed_details,
            refused_notes,
        };
        if let Err(error) = client.restore() {
            *client.unread.write() = Some(Arc::new(Unread {
                error: error.clone(),
                place: OnceLock::new(),
            }));
            *client.unrestored.lock() = Some(error);
        }
        client
    }

    pub fn set_copy_name_limit(&self, bytes: usize) {
        self.copy_name_limit
            .store(bytes, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn set_host_finder(&self, finder: HostFinder) {
        *self.host_finder.lock() = Some(finder);
    }

    fn connection_file(&self) -> PathBuf {
        self.local.paths().app_support.join("connection.json")
    }

    /// The connection opens at the first call: the app does not wait for another Mac at its start.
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
        let stored = self.kept_secret(&secret_name(server_id))?;
        let Some(key) = stored.and_then(|text| paired_key(server_id, &text)) else {
            self.restore_unpaired(address, endpoint, &name);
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
            guest_sees: Default::default(),
            computer: Some(self.computer_with(server_id)),
        };
        Ok(())
    }

    fn restore_unpaired(&self, address: &str, endpoint: Endpoint, name: &str) {
        *self.pending.lock() = Some(Pending {
            address: address.to_owned(),
            endpoint,
            key: None,
            asked: None,
        });
        self.set_state(self.remote_connection(address, LinkState::NeedsPairing, name, None, None));
    }

    fn restore_waiting(&self, address: &str, file: &ConnectionFile) -> ApiResult<()> {
        let stored = self.kept_secret(&pending_secret_name(address))?;
        let Ok(endpoint) = Endpoint::tcp(address) else {
            return Ok(());
        };
        let name = file
            .server_name
            .clone()
            .unwrap_or_else(|| address.to_owned());
        let Some((key, asked)) = stored.and_then(|text| PendingItem::parse(&text)) else {
            self.restore_unpaired(address, endpoint, &name);
            return Ok(());
        };
        let number = asked.as_ref().map(|a| a.number.clone());
        *self.pending.lock() = Some(Pending {
            address: address.to_owned(),
            endpoint,
            key: Some(key),
            asked,
        });
        self.set_state(Connection {
            pairing_number: number,
            ..self.remote_connection(address, LinkState::Waiting, &name, None, None)
        });
        Ok(())
    }

    /// Only a try of the user reads a locked store of secrets again ([`Client::restored_now`]):
    /// each read can ask for the password, and the window calls the client every few seconds.
    pub(crate) fn restored(&self) -> ApiResult<()> {
        let unrestored = self.unrestored.lock();
        match unrestored.as_ref() {
            Some(error) if error.message == text!("core-secret-store-failed") => {
                return Err(error.clone());
            }
            _ => self.restore_again(unrestored)?,
        }
        chosen_server::is_known()
    }

    fn restored_now(&self) -> ApiResult<()> {
        self.restore_again(self.unrestored.lock())
    }

    fn restore_again(&self, mut unrestored: MutexGuard<'_, Option<ApiError>>) -> ApiResult<()> {
        if unrestored.is_none() {
            return Ok(());
        }
        let result = self.restore();
        *unrestored = result.as_ref().err().cloned();
        if result.is_ok() {
            let place = self.place_now();
            if let Some(unread) = self.unread.write().take() {
                let _ = unread.place.set(place);
            }
        }
        result
    }

    /// A key that this computer cannot decrypt, or that macOS refuses, is no key: the user pairs again.
    fn kept_secret(&self, name: &str) -> ApiResult<Option<String>> {
        match self.secrets.get_kept(name) {
            Err(message) if ryn_core::never_reads(&message) || ryn_core::refused_item(&message) => {
                Ok(None)
            }
            Err(message) if is_file_fault(&message) => Err(ApiError::new(ErrorKind::Io, message)),
            stored => stored.map_err(ApiError::other),
        }
    }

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

    fn write_connection(&self, file: &ConnectionFile) -> ApiResult<()> {
        self.write_connection_set(file, &[])
    }

    /// `set` has the JSON pointers of the values that the user set: they replace also a value of a
    /// newer version.
    fn write_connection_set(&self, file: &ConnectionFile, set: &[String]) -> ApiResult<()> {
        let path = self.connection_file();
        let json = ryn_core::kept_json::bytes_over(
            &path,
            file,
            ryn_core::kept_json::Lists::default(),
            set,
        )
        .expect("a `ConnectionFile` has only strings and enums");
        ryn_api::fs_temp::replace(&path, &json).map_err(|e| save_error(&path, &e))
    }

    fn remote_cache(&self, server_id: &str) -> PathBuf {
        self.local
            .paths()
            .cache_root
            // Not UI text: the name of a folder.
            .join("Remote")
            .join(ryn_api::id_folder_name(server_id))
            .join("files")
    }

    fn key_of(&self, server_id: &str) -> Option<PairedKey> {
        let text = self.secrets.get(&secret_name(server_id)).ok().flatten()?;
        paired_key(server_id, &text)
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

    fn pending_of(&self, address: &str) -> Option<(HybridKey, Option<Asked>)> {
        let text = self
            .secrets
            .get(&pending_secret_name(address))
            .ok()
            .flatten()?;
        PendingItem::parse(&text)
    }

    #[doc(hidden)]
    pub fn copy_threads(&self) -> usize {
        Arc::strong_count(&self.copy_threads) - 1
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

    fn libraries_are_elsewhere(&self) -> bool {
        self.remote_wired().is_some() || self.in_process().is_none()
    }

    pub(crate) fn remote_wired(&self) -> Option<Arc<Wired>> {
        if let Some(kept) = chosen_server::kept() {
            return kept.wired;
        }
        self.remote.read().as_ref().map(|r| r.wired.clone())
    }

    pub(crate) fn computer_of(&self, wired: &Arc<Wired>) -> Option<(String, String)> {
        let remote = self.remote.read();
        let shown = remote.as_ref().filter(|r| Arc::ptr_eq(&r.wired, wired))?;
        Some((shown.server_id.clone(), shown.server_name.clone()))
    }

    pub(crate) fn wired_of(&self, server_id: &str) -> Option<Arc<Wired>> {
        let remote = self.remote.read();
        let shown = remote.as_ref().filter(|r| r.server_id == server_id)?;
        Some(shown.wired.clone())
    }

    pub(crate) fn is_connected_to(&self, server_id: &str) -> bool {
        let remote = self.remote.read();
        let shown = remote.as_ref().is_some_and(|r| r.server_id == server_id);
        shown && self.state.lock().state == LinkState::Connected
    }

    pub(crate) fn place(&self) -> Place {
        chosen_server::kept().unwrap_or_else(|| self.place_now())
    }

    pub(crate) fn computer(&self) -> Computer {
        self.place().computer
    }

    /// This computer can connect to its own server, which has the ID of this computer.
    fn computer_with(&self, server_id: &str) -> Computer {
        if server_id == self.identity.mac_id {
            Computer::default()
        } else {
            Computer::with_server(server_id)
        }
    }

    /// For a call that uses an offline folder after an answer: a switch between the two would give the
    /// folder of another server.
    pub(crate) fn in_one_place<T>(&self, work: impl FnOnce() -> ApiResult<T>) -> ApiResult<T> {
        self.restored()?;
        chosen_server::with_place(self.place(), work)
    }

    fn place_now(&self) -> Place {
        let remote = self.remote.read();
        remote.as_ref().map_or_else(Place::default, |remote| Place {
            wired: Some(remote.wired.clone()),
            offline: Some(self.offline.folder_of(&remote.server_id)),
            computer: self.computer_with(&remote.server_id),
        })
    }

    fn local_jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        let mut jobs = self.local.jobs()?;
        for job in &mut jobs {
            job.id.0 |= LOCAL_JOB;
        }
        Ok(jobs)
    }

    fn libraries_backend(&self) -> Arc<dyn Backend> {
        match self.remote_wired() {
            Some(wired) => wired,
            None => self.host_backend(),
        }
    }

    fn lib<T>(&self, f: impl Fn(&dyn Backend) -> ApiResult<T>) -> ApiResult<T> {
        self.restored()?;
        self.lib_at(self.remote_wired(), f)
    }

    /// `None`: the libraries of this computer.
    pub(crate) fn lib_at<T>(
        &self,
        remote: Option<Arc<Wired>>,
        f: impl Fn(&dyn Backend) -> ApiResult<T>,
    ) -> ApiResult<T> {
        // Read the kind of the host and the backend in one lock: a switch can come between two
        // reads.
        let (remote, socket, backend) = match remote {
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
            return f(holder.as_ref());
        }
        result
    }

    fn remove_gone_audiobooks(&self, b: &dyn Backend, library: &LibraryId) {
        let listening = self.local.listening();
        listening.remove_gone_audiobooks(&*self.local, b, library);
    }

    fn on_host<T>(&self, f: impl Fn(&Host) -> ApiResult<T>) -> ApiResult<T> {
        self.on_host_with(false, f)
    }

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

    pub fn recover_host(&self) -> bool {
        self.recovered_host().is_some()
    }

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
            if !crate::start::stop_command_host_of(&wired) {
                *self.host.write() = Host::Socket(wired.clone());
                return Some(wired as Arc<dyn Backend>);
            }
        }
        self.take_back_in_process().ok()?;
        Some(self.host_backend())
    }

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

    /// No switch may run during the call: the server that gives up the libraries changes nothing,
    /// and the next one reads its files only once.
    fn server_call<T>(&self, call: impl Fn(&Host) -> ApiResult<T>) -> ApiResult<T> {
        self.on_host_with(true, call)
    }

    /// Holds the lock of `remote` until the state changed, so that the user cannot choose another
    /// server in between.
    pub(crate) fn change_state_of<T>(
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

    pub(crate) fn note<T>(&self, wired: &Arc<Wired>, result: &ApiResult<T>) {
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

    fn unreachable(&self, wired: &Arc<Wired>, error: &str) {
        self.change_state_of(wired, |state| {
            state.state = LinkState::Unreachable;
            state.message = Some(unreachable_message(error, &state.name));
        });
    }

    /// A device or a reading service that is not connected gives the same error kind as a Mac that
    /// is no longer let in. A new handshake tells them apart.
    fn check_admission(&self, wired: &Arc<Wired>) {
        let choice = *self.choice.lock();
        match wired.pool().open() {
            Ok(_) => {}
            Err(Failure::Unreachable(message)) => self.unreachable(wired, &message),
            Err(failure) => {
                let shown = self.change_state_of(wired, |state| state.target.clone());
                if let Some(Target::AnotherMac { address }) = shown {
                    let endpoint = wired.pool().endpoint().clone();
                    self.failed(choice, &address, endpoint, failure);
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

    fn new_choice(&self) -> MutexGuard<'_, u64> {
        let mut choice = self.choice.lock();
        *choice += 1;
        choice
    }

    fn choose_pending(&self) -> ApiResult<(u64, Pending)> {
        let mut choice = self.choice.lock();
        let pending = self.pending()?;
        *choice += 1;
        Ok((*choice, pending))
    }

    fn still_chosen(&self, choice: u64) -> Option<MutexGuard<'_, u64>> {
        Some(self.choice.lock()).filter(|newest| **newest == choice)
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
            guest_sees: Default::default(),
            computer: None,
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

    /// Write the file first: if it cannot keep the choice, nothing changes and no queued change
    /// goes.
    fn connected(
        &self,
        choice: u64,
        address: &str,
        endpoint: Endpoint,
        link: Link,
        key: Option<PairedKey>,
    ) -> ApiResult<Connection> {
        let Some(chosen) = self.still_chosen(choice) else {
            return self.connection();
        };
        let welcome = link.welcome.clone();
        let connection = Connection {
            computer: Some(self.computer_with(&welcome.server_id)),
            ..self.remote_connection(
                address,
                LinkState::Connected,
                &welcome.server_name,
                Some(welcome.level),
                None,
            )
        };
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
        drop(chosen);
        self.refresh_standing();
        let _ = self.flush_offline();
        self.try_refused_notes();
        Ok(self.connection().unwrap_or(connection))
    }

    /// The key of the request goes last: until `connection.json` keeps the choice, the file names
    /// the request.
    fn connected_as_asked(
        &self,
        choice: u64,
        address: &str,
        endpoint: Endpoint,
        link: Link,
        paired: PairedKey,
    ) -> ApiResult<Connection> {
        self.store_key(&paired)?;
        let connection = self.connected(choice, address, endpoint, link, Some(paired))?;
        if self.still_chosen(choice).is_some() {
            let _ = self.secrets.delete(&pending_secret_name(address));
        }
        Ok(connection)
    }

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
            state.guest_sees = standing.guest_sees;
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
        if changed == Some(true) {
            let _choice = self.choice.lock();
            let _ = self.save_connection();
        }
    }

    fn failed(
        &self,
        choice: u64,
        address: &str,
        endpoint: Endpoint,
        failure: Failure,
    ) -> Connection {
        match self.still_chosen(choice) {
            Some(_chosen) => self.store_failure(address, endpoint, failure),
            None => self.state.lock().clone(),
        }
    }

    fn store_failure(&self, address: &str, endpoint: Endpoint, failure: Failure) -> Connection {
        self.leave_remote();
        match failure {
            stopped @ Failure::ServerStopped { .. } => {
                let message = stopped.into_error().message;
                self.store_failure(address, endpoint, Failure::Unreachable(message))
            }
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
                server_id,
                server_name,
                headless,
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
                    MacStatus::Other => LinkState::Unreachable,
                };
                let waits = asked.filter(|_| state == LinkState::Waiting);
                self.set_state(Connection {
                    pairing_number: waits.map(|a| a.number),
                    headless,
                    sent_nothing,
                    refused_pin,
                    computer: Some(self.computer_with(&server_id)),
                    ..self.remote_connection(address, state, &server_name, None, Some(message))
                })
            }
        }
    }

    fn not_waiting(&self, pending: &Pending, greeting: Greeting) -> Connection {
        let request_gone = matches!(greeting.status, MacStatus::Unknown | MacStatus::Removed);
        let failure = Failure::not_admitted(greeting);
        let connection = self.store_failure(&pending.address, pending.endpoint.clone(), failure);
        if request_gone && self.save_connection().is_ok() {
            let _ = self.secrets.delete(&pending_secret_name(&pending.address));
        }
        connection
    }

    fn flush_offline(&self) -> ApiResult<()> {
        let place = self.place();
        let Some(wired) = place.wired.clone() else {
            return Ok(());
        };
        let result = chosen_server::with_place(place, || {
            let sent = if self.change_state_of(&wired, |_| ()).is_some() {
                self.offline.flush(wired.as_ref())
            } else {
                self.offline.send_queue(wired.as_ref())
            };
            if let Err(error) = self.keep_refused_notes(&wired) {
                log::warn!("the refused notes wait: {}", error.message);
            }
            sent
        });
        self.note(&wired, &result);
        self.change_state_of(&wired, |state| {
            state.message = flush_message(state.message.take(), &result);
        });
        result
    }

    fn try_refused_notes(&self) {
        if let Err(error) = self.send_refused_notes() {
            log::warn!("the refused notes do not go again: {}", error.message);
        }
    }

    pub(crate) fn queue_sent(&self) -> ApiResult<()> {
        if self.offline.has_queued() || self.offline.wants_reopen() {
            self.flush_offline()
        } else {
            Ok(())
        }
    }

    fn change<T>(
        &self,
        online: impl Fn(&dyn Backend) -> ApiResult<T>,
        queue: impl FnOnce() -> ApiResult<T>,
    ) -> ApiResult<T> {
        self.in_one_place(|| {
            if self.queue_sent().is_err() {
                return queue();
            }
            let remote = self.remote_wired().is_some();
            let result = self.lib(online);
            if goes_to_queue(remote, &result) {
                return queue();
            }
            result
        })
    }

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
            |b| {
                let sent = b.send_queued(&mark, &change).map(drop);
                self.sent(sent, |()| change.clone())
            },
            || self.offline.queue_lost(&change, &mark, queue),
        )
    }

    pub(crate) fn read_book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        self.in_one_place(|| {
            let seen = self.offline.changes_of(library, book);
            match self.lib(|b| b.book(library, book)) {
                Ok(detail) => {
                    let review = detail.review.as_deref();
                    let of = (&self.computer(), library);
                    self.waiting_notes.end_without_reply(of, book, review);
                    if let Some(wired) = self.remote_wired() {
                        take_detail(&self.offline, &wired, library, (&detail, seen));
                    }
                    Ok(detail)
                }
                Err(error) if error.kind == ErrorKind::Network => {
                    self.offline.detail_with_queue(library, book).ok_or(error)
                }
                Err(error) => Err(error),
            }
        })
    }

    /// In a thread: a slow connection must not hold the list of the books at the start.
    fn settle_copies(&self) {
        // Not UI text: the name of a thread.
        const SETTLE_THREAD: &str = "ryn-settle-copies";
        let place = self.place();
        let Some(wired) = place.wired.clone() else {
            return;
        };
        let copies = self.offline.unsettled_copies();
        if copies.is_empty() || self.settling.swap(true, Ordering::SeqCst) {
            return;
        }
        let offline = self.offline.clone();
        let settling = self.settling.clone();
        let thread = self.copy_threads.clone();
        let started = std::thread::Builder::new()
            .name(SETTLE_THREAD.into())
            .spawn(move || {
                // Also after a switch, the answers go to the folder of their server.
                chosen_server::with_place(place, || settle(&offline, &wired, &copies));
                settling.store(false, Ordering::SeqCst);
                drop(thread);
            });
        if started.is_err() {
            self.settling.store(false, Ordering::SeqCst);
        }
    }

    fn sent<T>(&self, result: ApiResult<T>, change: impl FnOnce(&T) -> Queued) -> ApiResult<T> {
        let value = result?;
        let change = change(&value);
        self.offline.keep_sent(&change, &ChangedNote::default());
        if let Some(saved) = saved_fields::send_queued(&change) {
            let (library, book) = change.book();
            self.offline.keep_saved(library, book, saved);
        }
        Ok(value)
    }

    fn after_queue(&self) -> ApiResult<()> {
        self.restored()?;
        self.queue_sent()
    }

    fn change_after_queue<T>(&self, online: impl Fn(&dyn Backend) -> ApiResult<T>) -> ApiResult<T> {
        self.in_one_place(|| {
            self.after_queue()?;
            self.lib(online)
        })
    }

    fn hand_over_to_agent(
        &self,
        save_on: impl FnOnce(&Arc<Server>) -> ApiResult<()>,
    ) -> ApiResult<()> {
        let _switching = self.taking_back.lock();
        let server = match &*self.host.read() {
            Host::InProcess(server) => server.clone(),
            Host::Socket(_) => return Ok(()),
        };
        save_on(&server)?;
        server.release();
        self.local.close_all();
        // Save the setting first: the server in the app reads it at its start.
        if let Err(error) = self.agent.register() {
            server.save_enabled(false)?;
            self.take_back_in_process()?;
            return Err(error);
        }
        let socket = ryn_server::socket_path(&self.local.paths().app_support);
        let deadline = Instant::now() + self.agent.time_to_start_or_stop();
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
                return Err(ApiError::other(text!("client-server-did-not-start"))
                    .marked(ErrorMark::SaysWhatFailed));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    fn take_back_in_process(&self) -> ApiResult<()> {
        // The background server wrote the log meanwhile. A store from before would reuse a record
        // number, and the cache would skip the record.
        self.local.close_all();
        let app_support = self.local.paths().app_support.clone();
        let deadline = Instant::now() + self.agent.time_to_start_or_stop();
        let lock = loop {
            if let Some(lock) = LibraryLock::try_take(&app_support)? {
                break lock;
            }
            if Instant::now() > deadline {
                return Err(ApiError::other(text!("client-server-did-not-stop"))
                    .marked(ErrorMark::SaysWhatFailed));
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

    fn take_back_from_agent(&self) -> ApiResult<()> {
        let _taking_back = self.taking_back.lock();
        let wired = match &*self.host.read() {
            Host::Socket(wired) => wired.clone(),
            Host::InProcess(server) => {
                // The background server may still wait for the libraries, for example after login.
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

    fn request_waits(&self) -> bool {
        let waiting = self.state.lock().state == LinkState::Waiting;
        waiting
            && self
                .pending
                .lock()
                .as_ref()
                .is_some_and(|p| p.asked.is_some())
    }

    fn on_device_copy<T>(
        &self,
        wired: &Wired,
        mount: &Path,
        books: BookFiles,
        f: impl FnOnce(&Path, &DeviceCopy) -> ApiResult<T>,
    ) -> ApiResult<(T, DeviceCopy)> {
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
        // The write-back needs the app folder: without it, the server must not change its library.
        copy.check_app_folder()?;
        let result = f(&device, &copy).map_err(|error| {
            copy_gone_error(error, mount, || {
                ApiError::invalid(text!("client-device-copy-gone"))
            })
        })?;
        Ok((result, copy))
    }

    fn through_mirror<T>(
        &self,
        mount: &Path,
        refresh: bool,
        writes: bool,
        call: impl FnOnce() -> ApiResult<T>,
    ) -> ApiResult<T> {
        let _turn = writes.then(|| self.local.device_sync().mtp_write_turn(mount));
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

    fn send_books_to(
        &self,
        library: &LibraryId,
        books: &[BookId],
        device: &DeviceInfo,
        replace_other: bool,
    ) -> ApiResult<SendReport> {
        let _write = ryn_device::facts::begin_write(&device.mount_point);
        let options = self.local.options_of_mount(&device.mount_point)?;
        let Some(wired) = self.remote_wired() else {
            return self.on_host(|host| match host {
                Host::InProcess(server) => {
                    let core = server.core();
                    core.send_to_device_at(
                        library,
                        books,
                        &device.mount_point,
                        &options,
                        replace_other,
                    )
                }
                Host::Socket(wired) => self.through_mirror(&device.mount_point, true, true, || {
                    wired.send_to_device_at(
                        library,
                        books,
                        &device.mount_point,
                        &options,
                        replace_other,
                    )
                }),
            });
        };
        let _turn = self.local.device_sync().mtp_write_turn(&device.mount_point);
        // The send updates the row of a book on a Kobo only if it can read the file, so the copy
        // holds these files.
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
            // Filter before the lookup: a folder fault of another e-reader must not stop this send.
            paths.extend(
                of_book
                    .into_iter()
                    .filter(|(key, _, _)| device.key.as_ref() == Some(key)),
            );
        }
        // A folder that does not read must stop the send: else a book on the device looks absent,
        // and the send writes it again.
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
                // The send on the copy would not find the file of such a book, and would write a
                // second one.
                let (left_out, go) = copy.split_left_out(&recorded);
                let mut report = if go.is_empty() {
                    SendReport::default()
                } else {
                    wired.send_to_device_at(library, &go, server, &options, replace_other)?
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
        // To the device, the sync reads the book on the device to place a highlight.
        let books = match direction {
            SyncDirection::ToDevice => BookFiles::Epubs,
            SyncDirection::FromDevice => BookFiles::Placeholders,
        };
        let (mut preview, copy) = self.on_device_copy(&wired, device, books, |server, _| {
            wired.preview_sync_at(library, server, direction, options)
        })?;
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

/// The server keeps one device copy for each Mac: a second copy of the app can replace it, and the
/// server then gives `DeviceGone` for a connected e-reader.
fn copy_gone_error(
    error: ApiError,
    mount: &Path,
    copy_gone: impl FnOnce() -> ApiError,
) -> ApiError {
    use ryn_api::fault::Fault;
    if error.mark != Some(ErrorMark::DeviceGone) {
        return error;
    }
    match ryn_device::files::device_fault(
        mount,
        Fault::DeviceGone,
        &ryn_core::devices::SYNCED_FILES,
    ) {
        Fault::DeviceGone => Fault::DeviceGone.error(),
        _ => copy_gone(),
    }
}

/// A second copy of the app can preview the same sync later: the server then keeps only the newer
/// preview.
fn applied_copy_error(error: ApiError, mount: Option<&Path>) -> ApiError {
    let out_of_date = || ApiError::invalid(text!("core-sync-out-of-date"));
    if error.mark == Some(ErrorMark::SyncNotPreviewed) {
        return out_of_date();
    }
    match mount {
        Some(mount) => copy_gone_error(error, mount, out_of_date),
        None => error,
    }
}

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
    // Before the call: the compaction holds the lock of the library. The version tells that the
    // server has the library.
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
    (with_queued_place $client:ident comic_book ($library:expr, $book:expr)) => {
        $client.comic_with_queued_place($library, $book)
    };
    (saves_review $client:ident $method:ident ($library:expr, $book:expr, $review:expr)) => {{
        $client
            .waiting_notes
            .keep_later_save((&$client.computer(), $library), $book, None, $review.as_deref())?;
        $client.change_after_queue(|b| b.$method($library, $book, $review))?;
        let saved = saved_fields::$method($review.as_deref());
        $client.offline.keep_saved($library, $book, saved);
        Ok(())
    }};
    (changes_review $client:ident $method:ident ($library:expr, $book:expr, $change:expr)) => {{
        $client
            .waiting_notes
            .keep_later_save((&$client.computer(), $library), $book, None, $change.review.as_deref())?;
        let answer = $client.change_after_queue(|b| b.$method($library, $book, $change))?;
        let saved = saved_fields::$method($change, &answer);
        $client.offline.keep_saved($library, $book, saved);
        Ok(answer)
    }};
    (saves_field $client:ident $method:ident ($library:expr, $book:expr $(, $arg:expr)*)) => {{
        $client.change_after_queue(|b| b.$method($library, $book $(, $arg)*))?;
        let saved = saved_fields::$method($($arg),*);
        $client.offline.keep_saved($library, $book, saved);
        Ok(())
    }};
    (saves_shelf $client:ident $method:ident ($library:expr, $books:expr, $shelf:expr, $on:expr)) => {{
        $client.change_after_queue(|b| b.$method($library, $books, $shelf, $on))?;
        for &book in $books {
            let saved = saved_fields::set_shelf($shelf, $on);
            $client.offline.keep_saved($library, book, saved);
        }
        Ok(())
    }};
    (or_default $client:ident $method:ident ($($arg:expr),*)) => {
        match $client.lib(|b| b.$method($($arg),*)) {
            Err(error) if error.kind == ErrorKind::Network => Ok(Default::default()),
            other => other,
        }
    };
    (or_kept $client:ident $method:ident ($($arg:expr),*)) => {
        match $client.lib(|b| b.$method($($arg),*)) {
            Err(error) if error.kind == ErrorKind::Network => Ok($client.offline.$method($($arg),*)),
            other => other,
        }
    };
    (host $client:ident $method:ident ($($arg:expr),*)) => {
        $client.server_call(|host| match host {
            Host::InProcess(server) => server.$method($(again(&$arg)),*),
            Host::Socket(wired) => wired.$method($(again(&$arg)),*),
        })
    };
}

fn again<T: Clone>(value: &T) -> T {
    value.clone()
}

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
        self.in_one_place(|| {
            let result = self.lib(|b| b.libraries());
            match result {
                Ok(libraries) => {
                    self.offline.remember_libraries(&libraries);
                    Ok(libraries)
                }
                Err(error) if error.kind == ErrorKind::Network => {
                    self.offline.libraries().ok_or(error)
                }
                Err(error) => Err(error),
            }
        })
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

    fn jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        let mut jobs = self.lib(|b| b.jobs())?;
        if self.libraries_are_elsewhere() {
            for device in jobs.iter_mut().filter_map(|j| j.device.as_mut()) {
                device.here = false;
            }
            let local = self.local_jobs()?.into_iter();
            jobs.extend(local.filter(|j| j.device.is_some()));
        }
        Ok(jobs)
    }

    /// The local `Core` still lists the jobs that it gave to the background server. Only an import
    /// from an e-reader still runs in the app.
    fn app_jobs(&self) -> ApiResult<Vec<ryn_api::Job>> {
        let in_app = self.in_process().is_some();
        let mut jobs = self.local_jobs()?;
        jobs.retain(|job| in_app || job.device.is_some());
        Ok(jobs)
    }

    fn unseen_imports(&self) -> ApiResult<ryn_api::UnseenImports> {
        self.local.unseen_imports()
    }

    fn note_import(&self, job: &ryn_api::Job) -> ApiResult<()> {
        self.local.note_import(job)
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
        self.in_one_place(|| match self.lib(|b| b.list_books(library, query)) {
            Ok(rows) => {
                if let Some(wired) = self.remote_wired() {
                    self.offline.remember_rows(library, query, &rows);
                    let kept = self.offline.books(library);
                    let sees = self.state.lock().sees();
                    for row in rows.iter().filter(|r| kept.binary_search(&r.id).is_ok()) {
                        let changed =
                            self.offline
                                .copy_detail(library, row.id)
                                .is_some_and(|mut copy| {
                                    sees.row(&mut copy.row);
                                    row_reading_changed(&copy.row, row)
                                });
                        let seen = self.offline.changes_of(library, row.id);
                        if changed && let Ok(detail) = wired.book(library, row.id) {
                            take_detail(&self.offline, &wired, library, (&detail, seen));
                        }
                    }
                    self.settle_copies();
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
        })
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
        self.after_waiting_notes(library, || self.read_book(library, book))
    }

    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        self.lib(|b| b.add_books(library, files))
    }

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
        self.change(
            |b| {
                b.set_books_status(library, books, status)?;
                for &book in books {
                    let saved = SavedField::Status(status);
                    self.offline.keep_saved(library, book, saved);
                }
                Ok(())
            },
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

    fn keep_typed_details(
        &self,
        sheet: &ryn_api::SheetOf,
        typed: Option<&ryn_api::TypedDetails>,
    ) -> ApiResult<()> {
        self.typed_details
            .update(|list: &mut Vec<ryn_api::TypedDetails>| {
                list.retain(|older| !older.sheet.has_same_books(sheet));
                list.extend(typed.cloned());
            })
    }

    fn typed_details(&self) -> ApiResult<Vec<ryn_api::TypedDetails>> {
        self.typed_details.read()
    }
}

impl SyncCalls for Client {
    ryn_api::area_calls!(SyncCalls, client_calls);

    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        self.local.detect_device()
    }

    fn send_to_device(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        self.after_queue()?;
        self.send_books_to(library, books, &self.first_device()?, false)
    }

    fn send_to_mounted_device(
        &self,
        library: &LibraryId,
        books: &[BookId],
        device: &Path,
        replace_other: bool,
    ) -> ApiResult<SendReport> {
        self.after_queue()?;
        let device = self
            .local
            .detect_devices()?
            .into_iter()
            .find(|found| found.mount_point == device)
            .ok_or_else(|| ryn_api::fault::Fault::DeviceGone.error())?;
        self.send_books_to(library, books, &device, replace_other)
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
        let _turn = mount
            .as_deref()
            .and_then(|mount| self.local.device_sync().mtp_write_turn(mount));
        if let Some(mount) = mount.as_deref() {
            self.local.device_sync().mtp_refresh_stale(mount)?;
        }
        let mut copy = {
            let mut kept = self.device_copies.lock();
            let at = kept
                .iter()
                .position(|c| c.preview == preview)
                .ok_or_else(|| ApiError::invalid(text!("client-preview-out-of-date")))?;
            kept.swap_remove(at).copy
        };
        copy.check_app_folder()?;
        let mut report = wired
            .apply_device_sync(library, preview, choices)
            .map_err(|error| applied_copy_error(error, mount.as_deref()))?;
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
        if self.remote_wired().is_none()
            && let Host::InProcess(server) = &*self.host.read()
        {
            return server.core().device_books(library);
        }
        self.mounted_device_books(library, &self.first_device()?.mount_point)
    }

    fn mounted_device_books(
        &self,
        library: &LibraryId,
        device: &Path,
    ) -> ApiResult<DeviceContents> {
        self.restored()?;
        let Some(wired) = self.remote_wired() else {
            return match &*self.host.read() {
                Host::InProcess(server) => server.core().mounted_device_books(library, device),
                Host::Socket(wired) => self.through_mirror(device, true, false, || {
                    wired.device_books_at(library, device)
                }),
            };
        };
        let (mut contents, copy) =
            self.on_device_copy(&wired, device, BookFiles::Listing, |server, _| {
                wired.device_books_at(library, server)
            })?;
        copy.as_on_the_device(&mut contents.not_in_library);
        Ok(contents)
    }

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
        Ok(self.local.device_files_of(book, &paths))
    }

    fn remove_from_device(
        &self,
        library: &LibraryId,
        book: BookId,
        device: &Path,
    ) -> ApiResult<()> {
        self.after_queue()?;
        let Some(wired) = self.remote_wired() else {
            return self.on_host(|host| match host {
                // No write guard: under a guard of this process, the core takes a removal that
                // stopped before as one that still runs, and does not finish it.
                Host::InProcess(server) => server.core().remove_from_device(library, book, device),
                Host::Socket(wired) => {
                    self.remove_from_mtp(wired, library, book, device)?;
                    let _write = ryn_device::facts::begin_write(device);
                    wired.remove_from_device(library, book, device)
                }
            });
        };
        // The upload of the copy comes before the first change of the e-reader: the server refuses it
        // to a level that may not remove a book.
        let (removed, _) =
            self.on_device_copy(&wired, device, BookFiles::Placeholders, |server, _| {
                // Not a fault of the copy: the folder of an e-reader over MTP stays after it left, and
                // `copy_gone_error` would name another cause.
                let on_mtp = self.remove_from_mtp(&wired, library, book, device);
                if on_mtp.is_err() {
                    return Ok(on_mtp);
                }
                let paths = wired.book_device_paths(library, book)?;
                // Before the call to the server, which drops the record of the file.
                self.local.device_sync().remove_recorded(device, |key| {
                    Ok(paths
                        .into_iter()
                        .find(|(of, _, _)| of == key)
                        .map(|(_, path, _)| path))
                })?;
                wired.remove_from_device(library, book, server).map(Ok)
            })?;
        removed
    }

    fn device_backups_folder(&self) -> ApiResult<PathBuf> {
        self.local.device_backups_folder()
    }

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
    fn keep_offline(&self, wired: &Wired, library: &LibraryId, book: BookId) -> ApiResult<()> {
        let connection = self.connection()?;
        if !connection.effective_level().can_save() {
            return Err(ApiError::new(
                ErrorKind::Forbidden,
                text!("client-guest-needs-read", name = connection.name.as_str()),
            ));
        }
        // Not `Client::book`: the last details while the server is away and an EPUB of the file
        // cache would make a copy without the reading place.
        let seen = self.offline.changes_of(library, book);
        let detail = self.lib(|b| b.book(library, book))?;
        self.offline.remember_detail(library, (&detail, seen));
        let file = reading_file(wired, library, &detail)?;
        self.offline
            .keep_book(library, (&detail, seen), &file, false)?;
        follow_reading(&self.offline, wired, library, &detail);
        Ok(())
    }

    fn open_reader_as(
        &self,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ReaderBook> {
        // Not UI text: the name of a thread. Linux keeps at most 15 bytes of a thread name.
        const OFFLINE_COPY_THREAD: &str = "ryn-keep-copy";
        let sent = self.queue_sent().is_ok();
        let remote = self.remote_wired().is_some();
        if remote
            && !sent
            && self.offline.reading_waits(library, book)
            && let Ok(reader) = self.offline.open_reader(library, book)
        {
            return Ok(reader);
        }
        let seen = self.offline.place_changes_of(library, book);
        let result = self.lib(|b| {
            if private {
                b.open_reader_privately(library, book)
            } else {
                b.open_reader(library, book)
            }
        });
        let from_copy = goes_to_queue(remote, &result);
        match result {
            Ok(mut reader) => {
                self.show_queued_place(sent, library, &mut reader);
                let reading = OpenReading {
                    comic: false,
                    private,
                    chapter_lengths: reader.chapter_lengths.clone(),
                };
                let server = self.place();
                let wired = server.wired.clone();
                // Before the first page turn: the thread below can fail or end late.
                let place = wired
                    .as_ref()
                    .and_then(|_| reader.position.as_ref().zip(seen));
                self.offline.opened_on_server(library, book, reading, place);
                if let Some(wired) = wired {
                    let offline = self.offline.clone();
                    let library = library.clone();
                    let position = reader.position.clone();
                    let thread = self.copy_threads.clone();
                    let _ = std::thread::Builder::new()
                        .name(OFFLINE_COPY_THREAD.into())
                        .spawn(move || {
                            chosen_server::with_place(server, || {
                                keep_for_reader(&offline, &wired, (&library, book), position);
                            });
                            drop(thread);
                        });
                }
                Ok(reader)
            }
            Err(_) if from_copy => self.offline.open_reader(library, book),
            other => other,
        }
    }

    fn show_queued_place(&self, sent: bool, library: &LibraryId, reader: &mut ReaderBook) {
        if !sent && let Some(place) = self.offline.queued_position(library, reader.book) {
            reader.position = Some(place);
            reader.opened_from_device = None;
        }
    }

    fn comic_with_queued_place(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<ryn_api::ComicBook> {
        let sent = self.queue_sent().is_ok();
        let mut comic = self.lib(|b| b.comic_book(library, book))?;
        if !sent && let Some(place) = self.offline.queued_position(library, book) {
            comic.position = Some(place);
        }
        Ok(comic)
    }

    fn open_comic_as(
        &self,
        library: &LibraryId,
        book: BookId,
        private: bool,
    ) -> ApiResult<ryn_api::ComicBook> {
        let sent = self.queue_sent().is_ok();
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
            chapter_lengths: Vec::new(),
        };
        self.offline.opened_on_server(library, book, reading, None);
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
        // The bookmark is made here, so a send with a lost answer and the queued change are one
        // bookmark.
        if self.remote_wired().is_some()
            && let Some(bookmark) = self.offline.made_bookmark(library, book, position)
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
        self.in_one_place(|| self.open_reader_as(library, book, false))
    }

    fn open_reader_privately(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.in_one_place(|| self.open_reader_as(library, book, true))
    }

    fn reader_book(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        let sent = self.queue_sent().is_ok();
        let remote = self.remote_wired().is_some();
        if remote
            && !sent
            && self.offline.reading_waits(library, book)
            && let Ok(reader) = self.offline.open_copy(library, book)
        {
            return Ok(reader);
        }
        let mut result = self.lib(|b| b.reader_book(library, book));
        if goes_to_queue(remote, &result) {
            // Not `open_reader`: no reading goes on here, so no close of a reading may join the
            // queue.
            return self.offline.open_copy(library, book);
        }
        if let Ok(reader) = &mut result {
            self.show_queued_place(sent, library, reader);
        }
        result
    }

    fn reader_chapter(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        self.after_waiting_notes(library, || {
            if self.offline.is_open(library, book) {
                return self.offline.reader_chapter(library, book, index);
            }
            self.in_one_place(|| {
                let seen = self.offline.changes_of(library, book);
                match self.lib(|b| b.reader_chapter(library, book, index)) {
                    Err(error) if error.kind == ErrorKind::Network => {
                        self.offline.open_reader(library, book).map_err(|_| error)?;
                        self.offline.reader_chapter(library, book, index)
                    }
                    Ok(chapter) => {
                        self.offline
                            .remember_notes(library, book, (&chapter.highlights, seen));
                        Ok(chapter)
                    }
                    other => other,
                }
            })
        })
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
        self.offline.reader_closed(library, book);
        self.in_one_place(|| {
            if was_offline {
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
                follow_reading(&self.offline, &wired, library, &copy);
            }
            match result {
                Err(error) if error.kind == ErrorKind::Network => Ok(()),
                other => other,
            }
        })
    }

    fn set_reading_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.in_one_place(|| {
            if self.offline.is_open(library, book) {
                return self.offline.queue_position(library, book, position);
            }
            let mut queued = false;
            let result = self.change_once(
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
        })
    }

    fn reading_time_left(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<ryn_api::TimeLeft> {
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
        // As in `add_bookmark`: one highlight, also after a lost answer.
        if self.remote_wired().is_some()
            && let Some(made) = self.offline.made_highlight(library, book, highlight)
        {
            let change = highlight_change(library, book, highlight, &made);
            self.change_once(
                change.clone(),
                |b| b.restore_highlight(library, book, &made),
                || self.offline.push(&change),
            )?;
            return Ok(made);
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
    ) -> ApiResult<ryn_api::ChangedNote> {
        if let Some(text) = &change.note {
            self.waiting_notes.keep_later_save(
                (&self.computer(), library),
                book,
                Some(id),
                text.as_deref(),
            )?;
        }
        if self.offline.is_open(library, book) {
            return self.offline.queue_update(library, book, id, change);
        }
        let queue = || self.offline.queue_update(library, book, id, change);
        if self.remote_wired().is_none() {
            return self.change(|b| b.update_highlight(library, book, id, change), queue);
        }
        let mark = Offline::new_mark();
        let update = Queued::Update {
            library: library.clone(),
            book,
            id: id.to_owned(),
            change: change.clone(),
        };
        let note = self.change(
            |b| self.offline.send_update(b, &mark, &update),
            || self.offline.queue_lost(&update, &mark, queue),
        )?;
        if let Some(wired) = self.remote_wired()
            && let Err(error) = self.end_replaced_notes(&wired)
        {
            log::warn!("a replaced note stays: {}", error.message);
        }
        Ok(note)
    }

    fn highlight_to_delete(
        &self,
        library: &LibraryId,
        book: BookId,
        shown: &Annotation,
    ) -> ApiResult<Option<Annotation>> {
        let waiting = match self.after_queue() {
            Ok(()) => Vec::new(),
            Err(error) if error.kind == ErrorKind::Network => return Ok(Some(shown.clone())),
            Err(_) => match self.offline.read_waiting() {
                Ok(waiting) => waiting,
                Err(_) => return Ok(Some(shown.clone())),
            },
        };
        let mut stored = match self.lib(|b| b.book(library, book)) {
            Err(error) if error.kind == ErrorKind::Network => return Ok(Some(shown.clone())),
            detail => detail?.into_highlight(&shown.id),
        };
        if let Some(stored) = &mut stored {
            for change in waiting.iter().filter(|c| c.book() == (library, book)) {
                keep_shown_fields(stored, shown, change);
            }
        }
        Ok(stored)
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

    fn restore_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        annotation: &Annotation,
    ) -> ApiResult<()> {
        if self.offline.is_open(library, book) {
            return Err(ApiError::other(text!("client-highlight-cannot-come-back"))
                .marked(ErrorMark::SaysWhatFailed));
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
                at: None,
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

    fn keep_waiting_notes(&self, notes: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> {
        self.waiting_notes.keep_typed(notes, old)
    }

    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        self.end_waiting_notes(notes)
    }

    fn store_notes_in_libraries(&self, notes: &[WaitingNote]) -> Vec<NoteEnd> {
        let _shown = self.waiting_notes.shown.lock();
        self.store_in_libraries(notes).ends
    }

    fn waiting_notes_come_first(&self) -> ApiResult<()> {
        self.waiting_notes
            .come_first
            .store(true, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    fn keep_undecided_review(&self, review: &WaitingNote, over: &[WaitingNote]) -> ApiResult<()> {
        self.waiting_notes
            .change(std::slice::from_ref(review), over)
    }

    fn waiting_reviews(
        &self,
        library: &LibraryId,
        book: BookId,
        stored: Option<&str>,
    ) -> Vec<WaitingNote> {
        let is_away = self.remote_wired().is_some() && self.state.lock().is_unreachable();
        self.waiting_notes
            .reviews_of_page((&self.computer(), library), book, stored, is_away)
    }

    fn store_notes_of_last_run(&self) -> ApiResult<()> {
        self.store_all_waiting_notes();
        Ok(())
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
        let turn = self.local.begin_speech();
        if book.is_some() {
            self.restored()?;
        }
        let (language, voice) = match book {
            Some(book) => self.known_language_and_voice(&book.library, book.book),
            None => (None, None),
        };
        self.local
            .speak_in_voice(&turn, text, language.as_deref(), &voice.unwrap_or_default());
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
                self.local.listening().begin_start(request.listening);
                self.restored()?;
                let fetch = self.book_fetch(library, *book);
                let voice = self.lib(|b| b.book_voice(library, *book));
                let voice = or_kept(voice, || self.kept_voice(library, *book));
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

    fn listen_control(&self, turn: ListenTurn, control: &ListenControl) -> ApiResult<()> {
        self.local.listen_control(turn, control)
    }

    fn audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<AudiobookState> {
        self.restored()?;
        // An audiobook of this computer shows also while the other Mac cannot be reached.
        let (language, voice) = self.known_language_and_voice(library, book);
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
        let ticket = self
            .local
            .listening()
            .begin_creation(&*self.local, library, book);
        // An error stops here: the voice of another language would remove the audio of a stopped
        // audiobook.
        let (language, voice) = self.book_language_and_voice(library, book);
        let (language, voice) = (language?, voice?);
        let fetch = self.book_fetch(library, book);
        self.local
            .create_audiobook_with(ticket, fetch, language.as_deref(), Some(&voice))
    }

    fn stop_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.local.stop_audiobook(library, book)
    }

    fn remove_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.local.remove_audiobook(library, book)
    }
}

impl Client {
    fn narration_file(&self, library: &LibraryId, book: BookId) -> Option<PathBuf> {
        if self.remote_wired().is_some() {
            return self.offline.book_file(library, book);
        }
        let detail = self.lib(|b| b.book(library, book)).ok()?;
        detail.reading_epub().map(|file| file.path.clone())
    }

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

    fn book_language_and_voice(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> (ApiResult<Option<String>>, ApiResult<BookVoice>) {
        let language = self
            .lib(|b| b.book(library, book))
            .map(|d| d.row.languages.into_iter().next());
        let voice = match &language {
            // A second call would wait for the same time-out again.
            Err(error) if error.kind == ErrorKind::Network => Err(error.clone()),
            _ => self.lib(|b| b.book_voice(library, book)),
        };
        (language, voice)
    }

    fn known_language_and_voice(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> (Option<String>, Option<BookVoice>) {
        let (language, voice) = self.book_language_and_voice(library, book);
        let language = or_kept(language, || {
            let row = self.offline.row(library, book)?;
            Some(row.languages.into_iter().next())
        });
        let voice = or_kept(voice, || self.kept_voice(library, book));
        (language.flatten(), voice)
    }

    fn kept_voice(&self, library: &LibraryId, book: BookId) -> Option<BookVoice> {
        self.offline
            .detail(library, book)
            .map(|detail| detail.voice)
    }
}

fn or_kept<T>(asked: ApiResult<T>, kept: impl FnOnce() -> Option<T>) -> Option<T> {
    match asked {
        Err(error) if error.kind == ErrorKind::Network => kept(),
        asked => asked.ok(),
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
        if self.host_finder.lock().is_some() {
            return Err(ApiError::invalid(text!("client-server-switch-in-the-app")));
        }
        if !on {
            return self.take_back_from_agent();
        }
        self.restored()?;
        // The server of now: the change can come after a switch, and it concerns this computer.
        if self.remote.read().is_some() {
            return Err(ApiError::invalid(text!(
                "client-choose-this-mac-for-server"
            )));
        }
        self.hand_over_to_agent(|server| server.save_enabled(true))
    }

    fn reset_damaged_file(&self, file: ryn_api::DamagedFile) -> ApiResult<()> {
        match file {
            ryn_api::DamagedFile::FolderAccess => self.local.reset_damaged_file(file),
            _ => self.server_call(|host| match host {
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
        self.restored_now()?;
        let address = address.trim().to_owned();
        let endpoint = Endpoint::tcp(&address)?;
        let chosen = self.new_choice();
        *self.pending.lock() = None;
        let choice = *chosen;
        drop(chosen);
        let waiting = self.pending_of(&address);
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
            Err(failure) => return Ok(self.failed(choice, &address, endpoint, failure)),
        };
        // `key_of` gives no key also if the store does not read now. That must stop here, not start
        // a new pairing.
        match self.secrets.get(&secret_name(&greeting.server_id)) {
            Err(error) if !ryn_core::never_reads(&error) => return Err(ApiError::other(error)),
            _ => {}
        }
        let key = self.key_of(&greeting.server_id);
        let allowed = waiting
            .clone()
            .filter(|_| greeting.status == MacStatus::Paired)
            .and_then(|(mac, asked)| paired_as_asked(Some(mac), asked))
            .filter(|paired| paired.server_id == greeting.server_id);
        let mut failure = match Link::open(&endpoint, &self.identity, key.as_ref()) {
            Ok(link) => return self.connected(choice, &address, endpoint, link, key),
            Err(failure) => failure,
        };
        if !matches!(failure, Failure::Unreachable(_))
            && let Some(paired) = allowed
        {
            match Link::open(&endpoint, &self.identity, Some(&paired)) {
                Ok(link) => {
                    return self.connected_as_asked(choice, &address, endpoint, link, paired);
                }
                Err(
                    refused @ Failure::Refused {
                        status: MacStatus::Waiting | MacStatus::Denied,
                        ..
                    },
                ) => failure = refused,
                Err(_) => {}
            }
        }
        if let Failure::Refused {
            status: MacStatus::Waiting,
            ..
        } = &failure
            && let Some((key, asked)) = waiting
            && let Some(_chosen) = self.still_chosen(choice)
        {
            *self.pending.lock() = Some(Pending {
                address: address.clone(),
                endpoint: endpoint.clone(),
                key: Some(key),
                asked,
            });
        }
        Ok(self.failed(choice, &address, endpoint, failure))
    }

    fn pair_with_code(&self, code: &str) -> ApiResult<Connection> {
        self.restored()?;
        let (choice, pending) = self.choose_pending()?;
        let key = HybridKey::generate();
        let pins = |id: &str| self.pinned_of(id);
        match Link::pair_with_code(&pending.endpoint, &self.identity, &key, code, &pins) {
            Ok((link, pinned)) => {
                let paired = PairedKey {
                    server_id: link.welcome.server_id.clone(),
                    mac: key,
                    pinned,
                };
                self.store_key(&paired)?;
                self.connected(
                    choice,
                    &pending.address,
                    pending.endpoint,
                    link,
                    Some(paired),
                )
            }
            Err(failure) => Ok(self.failed(choice, &pending.address, pending.endpoint, failure)),
        }
    }

    fn ask_to_pair(&self) -> ApiResult<Connection> {
        self.restored()?;
        self.pending()?;
        let _one = self.asking.lock();
        // The server refuses a second key while the first request waits.
        if self.pending.lock().is_none() || self.request_waits() {
            return self.connection();
        }
        let (choice, pending) = self.choose_pending()?;
        let key = HybridKey::generate();
        // Store the key before the request: if the app quits on the way, the server keeps the
        // request.
        let name = pending_secret_name(&pending.address);
        self.secrets
            .set(&name, &PendingItem::text(&key, None))
            .map_err(ApiError::other)?;
        let pins = |id: &str| self.pinned_of(id);
        let (failure, asked) = Link::ask_to_pair(&pending.endpoint, &self.identity, &key, &pins);
        let Some(_chosen) = self.still_chosen(choice) else {
            return self.connection();
        };
        if let Some(asked) = &asked {
            self.secrets
                .set(&name, &PendingItem::text(&key, Some(asked)))
                .map_err(ApiError::other)?;
        }
        if let Some(pending) = self.pending.lock().as_mut() {
            pending.key = Some(key);
            pending.asked = asked;
        }
        let connection = self.store_failure(&pending.address, pending.endpoint, failure);
        self.save_connection()?;
        Ok(connection)
    }

    fn use_this_mac(&self) -> ApiResult<Connection> {
        // No `restored` here: this choice replaces a file that does not read.
        let mut unrestored = self.unrestored.lock();
        let _chosen = self.new_choice();
        let connection = Connection::this_mac(self.identity.mac_name.clone());
        let path = self.connection_file();
        if let Ok(bytes) = fs::read(&path)
            && parse_connection(&bytes).is_err()
        {
            ryn_core::config::set_aside(&path, &bytes, "unread", ryn_api::Timestamp::now())?;
        }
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
        *self.unread.write() = None;
        Ok(connection)
    }

    fn forget_server(&self, server_id: &str) -> ApiResult<Connection> {
        self.restored()?;
        let state = self.state.lock().clone();
        let refused =
            state.state == LinkState::Denied && state.refused_pin.as_deref() == Some(server_id);
        let address = match (&state.target, refused) {
            (Target::AnotherMac { address }, true) => address.clone(),
            _ => {
                return Err(ApiError::invalid(text!("client-forget-only-another-key")));
            }
        };
        self.secrets
            .delete(&secret_name(server_id))
            .map_err(ApiError::other)?;
        // An old request to pair pins the same server: with it, the new key is refused again.
        if let Some((_, Some(asked))) = self.pending_of(&address)
            && asked.server_id == server_id
        {
            self.secrets
                .delete(&pending_secret_name(&address))
                .map_err(ApiError::other)?;
        }
        self.connect_to(&address)
    }

    fn check_connection(&self) -> ApiResult<Connection> {
        self.restored_now()?;
        // The window waits between two checks.
        self.offline.write_unwritten();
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
        let choice = *self.choice.lock();
        let state = self.state.lock().clone();
        match state.state {
            LinkState::Waiting => {
                let pending = self.pending()?;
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
                                choice,
                                &pending.address,
                                pending.endpoint,
                                link,
                                paired,
                            ),
                            (Ok(link), None) => self.connected(
                                choice,
                                &pending.address,
                                pending.endpoint,
                                link,
                                None,
                            ),
                            (
                                Err(
                                    Failure::Unreachable(_)
                                    | Failure::Refused {
                                        status: MacStatus::Waiting,
                                        ..
                                    },
                                ),
                                _,
                            ) => Ok(state),
                            (Err(failure), _) => Ok(self.failed(
                                choice,
                                &pending.address,
                                pending.endpoint,
                                failure,
                            )),
                        }
                    }
                    Ok(greeting) if greeting.status == MacStatus::Waiting => Ok(state),
                    Ok(greeting) => {
                        let Some(_chosen) = self.still_chosen(choice) else {
                            return self.connection();
                        };
                        Ok(self.not_waiting(&pending, greeting))
                    }
                    Err(Failure::Unreachable(_)) => Ok(state),
                    Err(failure) => {
                        Ok(self.failed(choice, &pending.address, pending.endpoint, failure))
                    }
                }
            }
            _ => {
                if self.refresh_standing() {
                    let _ = self.flush_offline();
                    self.try_refused_notes();
                    self.settle_copies();
                }
                Ok(self.state.lock().clone())
            }
        }
    }

    fn chosen_server(&self) -> Option<Arc<dyn ChosenServer>> {
        let unread = self.unread.read().clone();
        let kept = unread.map_or_else(|| Kept::Known(self.place_now()), Kept::Unread);
        Some(Arc::new(kept))
    }

    fn computer_of_calls(&self) -> Option<Computer> {
        self.restored().ok()?;
        Some(self.computer())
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

    fn take_refused_books(&self) -> ApiResult<Vec<RefusedBook>> {
        let place = self.place();
        let Some(wired) = place.wired.clone() else {
            return Ok(Vec::new());
        };
        let refused = chosen_server::with_place(place, || {
            // First, because the take gives only settled changes.
            if self.keep_refused_notes(&wired)? {
                self.offline.take_refused()
            } else {
                Ok(Vec::new())
            }
        })?;
        let mut books: Vec<RefusedBook> = Vec::new();
        for refused in refused {
            let (library, book) = refused.change.book();
            let in_note = refused.in_note == Some(true);
            if let Some(known) = books
                .iter_mut()
                .find(|known| known.library == *library && known.book == book)
            {
                known.only_notes &= in_note;
                continue;
            }
            books.push(RefusedBook {
                library: library.clone(),
                book,
                title: self.copy_of(library, book).map(|copy| copy.row.title),
                only_notes: in_note,
            });
        }
        Ok(books)
    }

    fn refused_notes(&self) -> ApiResult<Vec<RefusedNote>> {
        self.refused_notes.read()
    }

    fn end_refused_notes(&self, ids: &[String]) -> ApiResult<()> {
        self.refused_notes.end(ids)
    }
}

fn reading_file(wired: &Wired, library: &LibraryId, detail: &BookDetail) -> ApiResult<PathBuf> {
    match detail.reading_epub() {
        Some(file) => wired.fetch(&file.path),
        None => wired.book_file(library, detail.row.id),
    }
}

impl OfflineCalls for Client {
    ryn_api::area_calls!(OfflineCalls, client_calls);

    fn set_available_offline(&self, library: &LibraryId, book: BookId, on: bool) -> ApiResult<()> {
        self.in_one_place(|| {
            let Some(wired) = self.remote_wired() else {
                return Err(ApiError::invalid(text!("client-books-always-available")));
            };
            if on {
                self.keep_offline(&wired, library, book)
            } else {
                self.offline.forget_book(library, book)
            }
        })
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
        if self.remote_wired().is_none() {
            return Err(ApiError::invalid(text!("client-connect-first")));
        }
        self.offline.forget_all_kept()
    }

    fn send_queued(&self, mark: &str, change: &Queued) -> ApiResult<ryn_api::ChangedNote> {
        self.lib(|b| b.send_queued(mark, change))
    }
}

impl StatsCalls for Client {
    ryn_api::area_calls!(StatsCalls, client_calls);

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
        if !self.libraries_are_elsewhere() {
            return self.local.year_review_card(library);
        }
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

impl BookSourceCalls for Client {
    ryn_api::area_calls!(BookSourceCalls, client_calls);

    fn book_sources(&self) -> ApiResult<Vec<ryn_api::BookSource>> {
        self.local.book_sources()
    }

    fn book_list(&self, source: &str) -> ApiResult<ryn_api::BookList> {
        self.local.book_list(source)
    }

    fn kept_book_list(&self, source: &str) -> ApiResult<Option<Vec<ryn_api::BookEntry>>> {
        self.local.kept_book_list(source)
    }

    fn book_source_cover(
        &self,
        source: &str,
        cover: &ryn_api::SourceFile,
    ) -> ApiResult<Option<ryn_api::BookSourceCover>> {
        self.local.book_source_cover(source, cover)
    }

    fn start_book_downloads(
        &self,
        source: &str,
        books: &[ryn_api::BookEntry],
        library: &LibraryId,
    ) -> ApiResult<()> {
        self.local.start_book_downloads(source, books, library)
    }

    fn book_queue(&self) -> ApiResult<ryn_api::BookQueue> {
        self.local.book_queue()
    }

    fn control_book_queue(&self, control: &ryn_api::BookQueueControl) -> ApiResult<()> {
        self.local.control_book_queue(control)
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
        self.local.remember_folder(folder, with)
    }

    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        self.local.reader_settings()
    }

    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        self.local.set_reader_settings(settings)
    }

    fn reader_fonts(&self) -> ApiResult<StoredFonts> {
        self.local.reader_fonts()
    }

    fn add_reader_font(&self, file: &Path) -> ApiResult<FontAdd> {
        self.local.add_reader_font(file)
    }

    fn remove_reader_font(&self, id: u64, only: Option<&[PathBuf]>) -> ApiResult<()> {
        self.local.remove_reader_font(id, only)
    }

    fn appearance(&self) -> ApiResult<Appearance> {
        self.local.appearance()
    }

    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        self.local.set_appearance(appearance)
    }

    fn accent_icon(&self, accent: Accent, program: &Path) -> ApiResult<Option<PathBuf>> {
        self.local.accent_icon(accent, program)
    }

    fn download_accent_icon(&self, accent: Accent, program: &Path) -> ApiResult<PathBuf> {
        self.local.download_accent_icon(accent, program)
    }

    fn update_notices(&self) -> ApiResult<Vec<ryn_api::UpdateNotice>> {
        let server = self.remote.read().as_ref().and_then(|remote| {
            let welcome = remote.wired.pool().welcome()?;
            Some(ryn_core::updates::ServerVersion {
                name: remote.server_name.clone(),
                version: welcome.server_version,
                platform: welcome.server_platform,
                headless: welcome.headless,
            })
        });
        Ok(self.local.update_notices_with(server.as_ref()))
    }

    fn dismiss_update(&self, kind: ryn_api::UpdateKind, version: &str) -> ApiResult<()> {
        self.local.dismiss_update(kind, version)
    }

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

    fn command_line_folders(&self) -> ApiResult<Vec<PathBuf>> {
        self.local.command_line_folders()
    }

    fn allow_command_line_folder(&self, folder: &Path) -> ApiResult<Vec<PathBuf>> {
        self.local.allow_command_line_folder(folder)
    }

    fn remove_command_line_folder(&self, folder: &Path) -> ApiResult<Vec<PathBuf>> {
        self.local.remove_command_line_folder(folder)
    }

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
        let remote = self.remote_wired();
        // Before the question to the server: a flush between the two moves a word to the server.
        let waiting = match &remote {
            Some(_) => self.offline.waiting_word_keys(),
            None => HashSet::new(),
        };
        let saved = match (remote, &*self.host.read()) {
            (Some(wired), _) => wired.words_saved(&terms),
            (None, Host::InProcess(server)) => server.core().words_saved(&terms),
            (None, Host::Socket(wired)) => wired.words_saved(&terms),
        }
        .unwrap_or_else(|_| vec![false; terms.len()]);
        for (reading, saved) in lookup.readings.iter_mut().zip(saved) {
            reading.saved = saved || waiting.contains(&word_key(&reading.text));
        }
        Ok(Some(lookup))
    }
}

impl Client {
    fn stats_query(&self, query: &ryn_api::StatsQuery) -> ryn_api::StatsQuery {
        let mut query = query.clone();
        // `local_zone_name` can give a POSIX rule, and a rule leaves out the past changes of the
        // zone.
        if query.zone.is_none() && self.libraries_are_elsewhere() {
            query.zone = ryn_core::stats::zone::local_zone_name();
        }
        query
    }
}

fn backend_of(host: &Host) -> Arc<dyn Backend> {
    match host {
        Host::InProcess(server) => server.core().clone(),
        Host::Socket(wired) => wired.clone(),
    }
}

/// On this Mac the queue has no server.
fn goes_to_queue<T>(remote: bool, result: &ApiResult<T>) -> bool {
    remote && matches!(result, Err(e) if e.kind == ErrorKind::Network)
}

/// Run again only a call that did not run in the stopped process: a second run would save its
/// change twice.
fn runs_again<T>(result: &ApiResult<T>, socket: bool) -> bool {
    matches!(result, Err(e) if e.kind == ErrorKind::Network && !can_have_run(e, socket))
}

/// `LibrariesClosed` through a socket comes from a call that ran in part.
pub(crate) fn can_have_run(error: &ApiError, socket: bool) -> bool {
    error.kind == ErrorKind::Network
        && (error.message == ryn_api::fault::Fault::NetworkLost.message()
            || socket && error.mark == Some(ErrorMark::LibrariesClosed))
}

#[cfg(test)]
#[path = "client_fake_tests.rs"]
pub(crate) mod fake;

#[cfg(test)]
#[path = "client_remote_cache_stays_in_its_folder_tests.rs"]
mod client_remote_cache_stays_in_its_folder_tests;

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
