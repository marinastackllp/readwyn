//! The device as paths: list a folder, read a file or its start, write a file, delete. The
//! mirror ([`crate::mirror`]) works on paths relative to the storage root
//! (`documents/Dune.mobi`). [`MtpResponder`] turns them into the objects of `mtp-rs` on the
//! thread of the device ([`crate::worker`]). The test devices wrap a responder to apply the
//! rules of a firmware band (`crate::testing`).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use bytes::Bytes;
use futures::future::LocalBoxFuture;
use futures::{Stream, StreamExt};
use mtp_rs::{
    ByteRange, DateTime, FileDownload, ListingItem, MtpDevice, NewObjectInfo, ObjectHandle,
    ObjectInfo, Storage, UtcOffset,
};
use ryn_device::facts::Space;

use crate::MtpError;
use crate::replace::{self, Files};
use crate::worker::{Bound, Worker};

/// One entry of a folder of the device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub folder: bool,
    /// The size in bytes; 0 for a folder.
    pub size: u64,
    /// The modification time that the device gives, in seconds since 1970, if it gives one.
    /// The device gives no time zone: the time counts as UTC (`docs/devices/kindle.md`,
    /// "What only a device can confirm").
    pub modified: Option<i64>,
}

/// The time limits of the calls to a device.
///
/// Each request that reads no file (a listing, the description of an object or of the
/// storage) also has the limit `call` on its own, and at the limit it drops
/// (`crate::worker`).
///
/// `mtp-rs` keeps all the data of such a request in one buffer until the device ends it,
/// whatever length the device names. The limit is a bound in time: it frees the thread and
/// stops the growth of the buffer. It is not a useful bound in memory. On USB 2
/// (Hi-Speed, the link of the Kindles and the Tolinos), 60 MB/s × 20 s is 1.2 GB of data;
/// a buffer that grows holds its old and its new allocation, so the peak is about 3 times
/// that, 3.6 GB. On USB 3 the bound is larger still. A real bound in memory needs a cap on
/// the bytes of one request in `mtp-rs`.
///
/// What one request with the limit covers:
/// - A folder other than the root: on a device with `GetObjectPropList` (a Kindle, an
///   Android Tolino), the whole listing is one request of `mtp-rs`: up to six
///   `GetObjectPropList` for each child of the folder, and in the same request the fallback
///   `GetObjectHandles` if the device refuses them. After the fallback, each child is one
///   request (`GetObjectInfo`).
/// - The root: `GetObjectHandles`, then one request for each child (`GetObjectInfo`).
/// - The start of a download: `GetObjectInfo`, and for a read that the device sends in
///   one transfer, its command. The bytes of the file, and on a device that reads in
///   windows (a Kindle, a Tolino) each window, the first included, have the limit of the
///   transfer ([`Limits::transfer`]).
/// - The storage: `GetStorageIDs` and `GetStorageInfo`, or `GetStorageInfo`.
/// - Each of these first ends a request that stopped before (`crate::worker`): 0.6 to
///   0.9 s on a Kindle, up to 5 s if the device reports busy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// A call without a transfer of a file: open, list, delete, rename. Also the limit of
    /// one request that reads no file.
    pub call: Duration,
    /// The time that a transfer adds for each MiB of the file.
    pub per_mib: Duration,
}

impl Default for Limits {
    /// 20 s for a call, and 5 s more for each MiB of a transfer: a device that takes longer
    /// is busy. A USB 2 device moves about 10 to 30 MiB a second.
    fn default() -> Limits {
        Limits {
            call: Duration::from_secs(20),
            per_mib: Duration::from_secs(5),
        }
    }
}

impl Limits {
    /// The limit of a transfer of `bytes` bytes.
    pub fn transfer(&self, bytes: u64) -> Duration {
        let mib = u32::try_from(bytes / (1 << 20))
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        self.call.saturating_add(self.per_mib.saturating_mul(mib))
    }
}

/// The device as paths. A path is relative to the storage root, with `/` between its
/// names; the root folder is `""`. Names keep their letter case: the storage of an MTP
/// device is a file system that keeps two names apart that differ only in letter case.
pub trait Responder: Send {
    /// The model name of the device (the MTP device name), if it gives one.
    fn model(&mut self) -> Option<String>;
    /// The free and total space of the storage.
    fn space(&mut self) -> Result<Space, MtpError>;
    /// The entries of the folder `folder`. [`MtpError::NotFound`] only if the listing of its
    /// parent does not name it. A folder that does not read, or with an object that the
    /// device does not describe, gives another fault.
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError>;
    /// Forgets each folder that the responder listed: the next list asks the device.
    fn forget(&mut self);
    /// The whole file at `path`, of `size` bytes as its entry says. A device that sends
    /// more bytes gives a fault ([`MtpError::Other`]), and the read holds at most `size`
    /// bytes in memory.
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError>;
    /// At most `len` bytes of the file at `path`, from `offset`. The read holds at most
    /// `len` bytes in memory, whatever the device sends.
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError>;
    /// True if the device reads a part of a file (a partial read). Else each
    /// [`Responder::read_range`] makes the device send the file from its start to the end
    /// of the range.
    fn reads_parts(&self) -> bool;
    /// Writes `bytes` to `path`, with the modification time `modified`, and makes the
    /// folders of the path. A file at the path is replaced. The file never shows under its
    /// name with a part of its bytes ([`MtpResponder`]).
    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError>;
    /// Deletes the file or the empty folder at `path`.
    fn delete(&mut self, path: &str) -> Result<(), MtpError>;
    /// True while a call of the device runs, also one whose caller stopped waiting.
    fn busy(&self) -> bool;
    /// Closes the session: "Eject".
    fn close(&mut self);
}

/// What a bounded read of the chunks of a file gave ([`collect`]).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Collected {
    /// The bytes of the range that came: fewer than its length if the chunks ended early.
    pub(crate) bytes: Vec<u8>,
    /// True if a byte past the end of the range came. In a read of a whole file, the device
    /// sent more bytes than the size that it gave.
    pub(crate) past_end: bool,
}

/// The bytes `[from, from + len)` of the file whose chunks `chunks` gives from its start.
/// A read of a range (`whole` false) stops at the first chunk that reaches the end of the
/// range. A read of a whole file (`whole`) reads to the end of the chunks, and stops at the
/// first chunk that reaches past the range. So the read holds at most `len` bytes and one
/// chunk, whatever the device sends (`docs/security.md`).
pub(crate) async fn collect<E>(
    mut chunks: impl Stream<Item = Result<Bytes, E>> + Unpin,
    from: u64,
    len: u64,
    whole: bool,
) -> Result<Collected, E> {
    let end = from.saturating_add(len);
    let mut at = 0u64;
    let mut bytes = Vec::new();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk?;
        let start = at;
        let chunk_len = chunk.len() as u64;
        at = at.saturating_add(chunk_len);
        let low = from.saturating_sub(start).min(chunk_len) as usize;
        let high = end.saturating_sub(start).min(chunk_len) as usize;
        if low < high {
            bytes.extend_from_slice(&chunk[low..high]);
        }
        if at > end || (at == end && !whole) {
            break;
        }
    }
    Ok(Collected {
        bytes,
        past_end: at > end,
    })
}

/// The chunks of a download of `mtp-rs`, as a stream. The download reads the file in
/// windows, or in one transfer on a device without a partial read; it holds one chunk.
fn chunks_of(download: FileDownload) -> impl Stream<Item = Result<Bytes, mtp_rs::Error>> + Unpin {
    Box::pin(futures::stream::unfold(
        download,
        |mut download| async move { download.next_chunk().await.map(|chunk| (chunk, download)) },
    ))
}

/// The bytes `[from, from + len)` of a download of `range` of the object `handle`, counted
/// from the start of the download. The read stops after the range ([`collect`]). The start
/// of the download has the call limit ([`Bound::ask`]), never a limit from the size that
/// the device gives: `GetObjectInfo`, and the command of a read that the device sends in one
/// transfer. On a device that reads in windows, the first window starts with the bytes,
/// which have the deadline of the job ([`Bound::transfer`]). The outer error is a drop at
/// the limit.
fn download_bounded(
    storage: &Storage,
    handle: ObjectHandle,
    range: ByteRange,
    from: u64,
    len: u64,
    whole: bool,
    bound: Bound,
) -> Result<Result<Collected, mtp_rs::Error>, MtpError> {
    let download = match bound.ask(storage.download(handle, range))? {
        Ok(download) => download,
        Err(e) => return Ok(Err(e)),
    };
    bound.transfer(collect(chunks_of(download), from, len, whole))
}

/// The object of `item`, one item of a listing, or the fault of an object that the device
/// lists and does not describe. Over USB, `mtp-rs` gives such an object as
/// [`ListingItem::Skipped`]. On Windows it gives an object with an empty name, no size, and
/// no time (`read_object_info` of its Windows Portable Devices backend): no file and no
/// folder of a device has an empty name.
fn described(item: Result<ListingItem, mtp_rs::Error>) -> Result<ObjectInfo, mtp_rs::Error> {
    match item? {
        ListingItem::Object(object) if object.filename.is_empty() => Err(mtp_rs::Error::Other {
            // Not UI text: the detail of the message `mtp-other`, for the log.
            detail: "the device listed an object and gave no name for it".to_owned(),
        }),
        ListingItem::Object(object) => Ok(object),
        ListingItem::Skipped(skip) => Err(skip.error),
    }
}

/// The objects of the folder `parent`. An object that the device lists and does not
/// describe gives its fault ([`described`]): the folder did not read. A list without the
/// object says that its file is gone from the device: the mirror then drops its copy, and a
/// sync removes the highlights of the book from the library (`docs/process.md`, "The data
/// of the user"). The start of the listing and each later description each have the call
/// limit ([`Bound::ask`]). On a device with `GetObjectPropList`, the start is the whole
/// listing of a folder other than the root ([`Limits`]). The outer error is a drop at the
/// limit.
fn list_bounded(
    storage: &Storage,
    parent: Option<ObjectHandle>,
    bound: Bound,
) -> Result<Result<Vec<ObjectInfo>, mtp_rs::Error>, MtpError> {
    let mut listing = match bound.ask(storage.list_objects_stream(parent))? {
        Ok(listing) => listing,
        Err(e) => return Ok(Err(e)),
    };
    // No capacity from the count that the device names: it is not bounded.
    let mut objects = Vec::new();
    while let Some(item) = bound.ask(listing.next())? {
        match described(item) {
            Ok(object) => objects.push(object),
            Err(e) => return Ok(Err(e)),
        }
    }
    Ok(Ok(objects))
}

/// The storage of a device that shows `storages`. An MTP Kindle and an Android Tolino show
/// one: the user storage. A device that shows none (its file transfer is off) is busy: it is
/// not a device without files.
fn user_storage(storages: Vec<Storage>) -> Result<Storage, MtpError> {
    storages.into_iter().next().ok_or(MtpError::Busy)
}

/// True if the device no longer knows the handle or the storage of the request. Android
/// gives its objects new handles after a media scan: a new listing of the parent gives the
/// new handle, or shows that the object left.
fn stale(error: &mtp_rs::Error) -> bool {
    matches!(error, mtp_rs::Error::StaleHandle | mtp_rs::Error::NotFound)
}

/// Opens the session of a device: the future runs on the thread of the device, and drops
/// at the deadline of the job.
pub type Opener =
    Box<dyn FnMut() -> LocalBoxFuture<'static, Result<MtpDevice, mtp_rs::Error>> + Send>;

/// The state of the session on the thread of the device.
struct Session {
    opener: Opener,
    open: Option<(MtpDevice, Storage)>,
    /// The objects of each folder that the session listed, by the path of the folder.
    listings: HashMap<String, Vec<ObjectInfo>>,
    /// The bound of the job that runs: no deadline outside [`Session::reading`].
    bound: Bound,
    /// The limit of one request that reads no file: [`Limits::call`]. The tests set a
    /// shorter one.
    call: Duration,
    /// True after an upload that failed: `mtp-rs` can hold the end of its edit for the next
    /// request ([`Session::settle`]).
    settle: bool,
}

/// Runs an upload, a rename, a delete, a new folder, or the close: to its end, never under
/// a timer.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    futures::executor::block_on(future)
}

/// Runs `request`, the `GetStorageInfo` of [`Session::settle`], with the call limit `call`
/// of a job that writes. `mtp-rs` sends its command only after the end of the request that
/// stopped and of the edits that it holds (`recover_if_needed` in `execute_with_receive`),
/// so a drop in its data phase loses no step of that end. A device that sends data without
/// end holds the thread no longer than the limit.
pub(crate) fn settle_request<F: std::future::Future>(
    call: Duration,
    request: F,
) -> Result<F::Output, MtpError> {
    Bound {
        deadline: None,
        call,
    }
    .ask(request)
}

/// The folder and the name of `path`: `("documents", "Dune.mobi")`.
pub(crate) fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

impl Session {
    /// Runs the job `job`, which reads, with the deadline `deadline`: each request of the
    /// job drops at its limit ([`Bound`]).
    fn reading<T>(
        &mut self,
        deadline: Option<Instant>,
        job: impl FnOnce(&mut Session) -> Result<T, MtpError>,
    ) -> Result<T, MtpError> {
        self.settle()?;
        self.bound = Bound {
            deadline,
            call: self.call,
        };
        let result = job(self);
        self.bound = self.writing();
        result
    }

    /// The bound of a job that writes: no deadline, and the call limit for each request
    /// that reads no file.
    fn writing(&self) -> Bound {
        Bound {
            deadline: None,
            call: self.call,
        }
    }

    /// The start of a job that writes: the bound of [`Session::writing`] for each of its
    /// requests, then [`Session::settle`].
    fn writing_job(&mut self) -> Result<(), MtpError> {
        self.bound = self.writing();
        self.settle()
    }

    /// After an upload that failed, one request ([`settle_request`]) before any other
    /// request of the session. An upload of `mtp-rs` that stops on Android can leave its
    /// edit open: the next request of the session first ends it (`close_deferred_edits` in
    /// `recover_if_needed`: `TruncateObject`, `EndEditObject`, `DeleteObject`). `mtp-rs`
    /// takes the list of these steps before it sends them, so a drop in the middle of them
    /// loses the rest: the edit stays open until the device connects again, and the cut
    /// object stays. So this request is one whose drop at the call limit comes after that
    /// end, except if the end itself takes the whole limit. A drop keeps the flag: the next
    /// job tries again.
    ///
    /// An upload error that ends the session drops the `MtpDevice`, and with it the list of
    /// `mtp-rs`: then the edit stays open on an Android device until it connects again.
    /// Readwyn does not repair this.
    fn settle(&mut self) -> Result<(), MtpError> {
        if !self.settle {
            return Ok(());
        }
        let call = self.call;
        let Some((_, storage)) = self.open.as_mut() else {
            self.settle = false;
            return Ok(());
        };
        #[cfg(test)]
        crate::worker::tests::note("settle");
        match settle_request(call, storage.refresh())? {
            Ok(()) => {
                self.settle = false;
                Ok(())
            }
            Err(e) => Err(self.fail(MtpError::unread(e, ""))),
        }
    }

    /// The session, after a new open if the last fault ended it.
    fn storage(&mut self) -> Result<&Storage, MtpError> {
        if self.open.is_none() {
            let device = self
                .bound
                .transfer((self.opener)())?
                .map_err(|e| MtpError::unread(e, ""))?;
            let storages = self
                .bound
                .ask(device.storages())?
                .map_err(|e| MtpError::unread(e, ""))?;
            let storage = user_storage(storages)?;
            self.listings.clear();
            // The edits of an earlier session went with it.
            self.settle = false;
            self.open = Some((device, storage));
        }
        match &self.open {
            Some((_, storage)) => Ok(storage),
            None => Err(MtpError::Gone),
        }
    }

    /// `error`, after it ended the session if it is a fault of the session.
    fn fail(&mut self, error: MtpError) -> MtpError {
        if error.ends_session() {
            self.open = None;
            self.listings.clear();
        }
        error
    }

    /// The objects of the folder `folder`, from its last listing or from the device. If the
    /// device no longer knows the folder that the listing of its parent named ([`stale`]),
    /// the parent lists again, and the folder once more. [`MtpError::NotFound`] only if the
    /// listing of the parent does not name the folder: a second failure is a fault that
    /// stops the caller ([`MtpError::unread`]).
    fn objects(&mut self, folder: &str) -> Result<Vec<ObjectInfo>, MtpError> {
        if let Some(objects) = self.listings.get(folder) {
            return Ok(objects.clone());
        }
        let listed = match self.list_objects(folder)? {
            Err(e) if stale(&e) => {
                self.listings.remove(split(folder).0);
                self.list_objects(folder)?
            }
            listed => listed,
        };
        let objects = listed.map_err(|e| self.fail(MtpError::unread(e, folder)))?;
        self.listings.insert(folder.to_owned(), objects.clone());
        Ok(objects)
    }

    /// One listing of `folder` by the device. The inner error is the answer to this listing;
    /// the outer error is a fault of a folder above it, or a drop at the limit.
    fn list_objects(
        &mut self,
        folder: &str,
    ) -> Result<Result<Vec<ObjectInfo>, mtp_rs::Error>, MtpError> {
        let parent = if folder.is_empty() {
            None
        } else {
            let object = self.object(folder)?;
            if !object.is_folder() {
                return Err(MtpError::NotFound(folder.to_owned()));
            }
            Some(object.handle)
        };
        let bound = self.bound;
        list_bounded(self.storage()?, parent, bound)
    }

    fn object(&mut self, path: &str) -> Result<ObjectInfo, MtpError> {
        let (folder, name) = split(path);
        self.objects(folder)?
            .into_iter()
            .find(|o| o.filename == name)
            .ok_or_else(|| MtpError::NotFound(path.to_owned()))
    }

    /// The handle of the folder `folder`, made with each folder above it if it is not there.
    /// A folder that it made stays if the write then fails: an empty new folder can stay on
    /// the device after a refused write in a new folder. Readwyn does not delete it.
    fn make_folder(&mut self, folder: &str) -> Result<Option<ObjectHandle>, MtpError> {
        if folder.is_empty() {
            return Ok(None);
        }
        match self.object(folder) {
            Ok(object) if object.is_folder() => return Ok(Some(object.handle)),
            Ok(_) => return Err(MtpError::Refused(folder.to_owned())),
            Err(MtpError::NotFound(_)) => {}
            Err(e) => return Err(e),
        }
        let (above, name) = split(folder);
        let parent = self.make_folder(above)?;
        let storage = self.storage()?;
        let made = block_on(storage.create_folder(parent, name));
        self.listings.remove(above);
        made.map(Some)
            .map_err(|e| self.fail(MtpError::of(e, folder)))
    }

    fn upload_object(
        &mut self,
        parent: Option<ObjectHandle>,
        name: &str,
        bytes: &[u8],
        modified: Option<i64>,
        path: &str,
    ) -> Result<(), MtpError> {
        let mut info = NewObjectInfo::file(name, bytes.len() as u64);
        if let Some(time) = modified.and_then(|m| DateTime::from_unix_seconds(m, UtcOffset::UTC)) {
            info = info.with_modified(time);
        }
        let chunks: Vec<Result<Bytes, std::io::Error>> = bytes
            .chunks(1 << 20)
            .map(|chunk| Ok(Bytes::copy_from_slice(chunk)))
            .collect();
        let storage = self.storage()?;
        #[cfg(test)]
        crate::worker::tests::note("upload");
        match block_on(storage.upload(parent, info, futures::stream::iter(chunks))) {
            Ok(_) => Ok(()),
            Err(error) => {
                // A part of the file that the device keeps goes: a file under a name of the
                // device is whole or not there.
                if let Some(partial) = error.partial {
                    let _ = block_on(storage.delete(partial));
                }
                // The end of an edit that the upload left runs now, before the next request
                // of this job ([`Session::settle`]). If it stops, the next job tries again.
                self.settle = true;
                let _ = self.settle();
                Err(self.fail(MtpError::of(error.source, path)))
            }
        }
    }

    /// Deletes the object at `path`. If the device no longer knows the handle of the last
    /// listing ([`stale`]), the folder lists again, and the delete runs once more.
    /// [`MtpError::NotFound`] only if the folder does not name the object.
    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        let deleted = match self.delete_object(path)? {
            Err(e) if stale(&e) => self.delete_object(path)?,
            deleted => deleted,
        };
        deleted.map_err(|e| self.fail(MtpError::unread(e, path)))
    }

    /// One delete of the object at `path` by the device; the next use of its folder lists
    /// it again. The inner error is the answer to the delete.
    fn delete_object(&mut self, path: &str) -> Result<Result<(), mtp_rs::Error>, MtpError> {
        let object = self.object(path)?;
        let deleted = block_on(self.storage()?.delete(object.handle));
        self.listings.remove(split(path).0);
        self.listings.remove(path);
        Ok(deleted)
    }
}

impl Files for Session {
    fn renames(&self) -> bool {
        self.open.as_ref().is_some_and(|(d, _)| d.supports_rename())
    }

    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        Ok(self.objects(folder)?.iter().map(entry).collect())
    }

    fn entry(&mut self, path: &str) -> Result<Option<Entry>, MtpError> {
        match self.object(path) {
            Ok(object) => Ok(Some(entry(&object))),
            Err(MtpError::NotFound(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn upload(&mut self, path: &str, bytes: &[u8], modified: Option<i64>) -> Result<(), MtpError> {
        let (folder, name) = split(path);
        let parent = self.make_folder(folder)?;
        let uploaded = self.upload_object(parent, name, bytes, modified, path);
        self.listings.remove(folder);
        uploaded
    }

    fn rename(&mut self, path: &str, name: &str) -> Result<(), MtpError> {
        let object = self.object(path)?;
        let storage = self.storage()?;
        let renamed = block_on(storage.rename(object.handle, name));
        self.listings.remove(split(path).0);
        self.listings.remove(path);
        renamed.map_err(|e| self.fail(MtpError::of(e, path)))
    }

    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        Session::delete(self, path)
    }

    /// The whole file, of `size` bytes: the size of its entry, which the device gave. A
    /// device that sends more or fewer bytes gives a fault, and the read holds at most
    /// `size` bytes and one chunk ([`collect`]).
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        let object = self.object(path)?;
        let bound = self.bound;
        let storage = self.storage()?;
        match download_bounded(
            storage,
            object.handle,
            ByteRange::Full,
            0,
            size,
            true,
            bound,
        )? {
            Ok(read) if read.past_end => Err(MtpError::Other(format!(
                // Not UI text: the detail of the message `mtp-other`, for the log.
                "{path}: the device sends more than the size of the file, {size} bytes"
            ))),
            Ok(read) if read.bytes.len() as u64 != size => Err(MtpError::Other(format!(
                // Not UI text: the detail of the message `mtp-other`, for the log.
                "{path}: the device ends the file after {} of its {size} bytes",
                read.bytes.len()
            ))),
            Ok(read) => Ok(read.bytes),
            Err(e) => Err(self.fail(MtpError::of(e, path))),
        }
    }
}

fn entry(object: &ObjectInfo) -> Entry {
    Entry {
        name: object.filename.clone(),
        folder: object.is_folder(),
        size: object.size,
        modified: object
            .modified
            .and_then(|m| m.to_unix_seconds_with_fallback(UtcOffset::UTC)),
    }
}

/// A device over `mtp-rs`, on the thread of the device.
pub struct MtpResponder {
    worker: Worker<Session>,
    limits: Limits,
    model: Option<String>,
    /// True if the device reads a part of a file ([`Responder::reads_parts`]).
    partial: bool,
}

impl MtpResponder {
    /// Opens the session of a device with `opener` on a new thread, within the time limit.
    pub fn open(opener: Opener, limits: Limits) -> Result<MtpResponder, MtpError> {
        let worker = Worker::start(Session {
            opener,
            open: None,
            listings: HashMap::new(),
            bound: Bound {
                deadline: None,
                call: limits.call,
            },
            call: limits.call,
            settle: false,
        })?;
        let (model, partial) = worker.run(limits.call, |session, deadline| {
            session.reading(deadline, |session| {
                session.storage()?;
                let device = session.open.as_ref().map(|(device, _)| device);
                let model = device
                    .map(|device| device.device_info().model.trim().to_owned())
                    .filter(|model| !model.is_empty());
                let partial =
                    device.is_some_and(|device| device.capabilities().supports_partial_download);
                Ok((model, partial))
            })
        })?;
        Ok(MtpResponder {
            worker,
            limits,
            model,
            partial,
        })
    }
}

impl Responder for MtpResponder {
    fn model(&mut self) -> Option<String> {
        self.model.clone()
    }

    fn space(&mut self) -> Result<Space, MtpError> {
        self.worker.run(self.limits.call, |session, deadline| {
            session.reading(deadline, |session| {
                session.storage()?;
                let bound = session.bound;
                let Some((_, storage)) = session.open.as_mut() else {
                    return Err(MtpError::Gone);
                };
                if let Err(e) = bound.ask(storage.refresh())? {
                    return Err(session.fail(MtpError::unread(e, "")));
                }
                let info = storage.info();
                Ok(Space {
                    free: info.free_space,
                    total: info.total_capacity,
                })
            })
        })
    }

    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        let folder = folder.to_owned();
        self.worker.run(self.limits.call, move |session, deadline| {
            // The list reads. The recovery of a write that stopped writes: as in a job that
            // writes, only its requests that read no file have a limit.
            let found = session.reading(deadline, |session| Files::list(session, &folder))?;
            replace::recover(session, &folder, found)
        })
    }

    fn forget(&mut self) {
        let _ = self.worker.run(self.limits.call, |session, _| {
            session.listings.clear();
            Ok(())
        });
    }

    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        let path = path.to_owned();
        self.worker
            .run(self.limits.transfer(size), move |session, deadline| {
                session.reading(deadline, |session| Files::read(session, &path, size))
            })
    }

    /// A download of the range, in windows of a partial read; on a device without a partial
    /// read, a download of the file from its start that stops after the range. Either way
    /// the read keeps at most `len` bytes and one chunk ([`collect`]): never a buffer of the
    /// length that the device names.
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError> {
        let path = path.to_owned();
        let partial = self.partial;
        self.worker.run(
            self.limits.transfer(u64::from(len)),
            move |session, deadline| {
                session.reading(deadline, |session| {
                    let object = session.object(&path)?;
                    let bound = session.bound;
                    let storage = session.storage()?;
                    let len = u64::from(len);
                    let (range, from) = if partial {
                        (ByteRange::Range { offset, len }, 0)
                    } else {
                        (ByteRange::Full, offset)
                    };
                    match download_bounded(storage, object.handle, range, from, len, false, bound)?
                    {
                        Ok(read) => Ok(read.bytes),
                        Err(e) => Err(session.fail(MtpError::of(e, &path))),
                    }
                })
            },
        )
    }

    fn reads_parts(&self) -> bool {
        self.partial
    }

    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError> {
        let path = path.to_owned();
        let limit = self.limits.transfer(bytes.len() as u64);
        // A job that writes: only its requests that read no file have a limit
        // (`crate::worker`).
        self.worker.run(limit, move |session, _| {
            session.writing_job()?;
            replace::write(session, &path, &bytes, modified)
        })
    }

    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        let path = path.to_owned();
        // A job that writes: only its requests that read no file have a limit
        // (`crate::worker`).
        self.worker.run(self.limits.call, move |session, _| {
            session.writing_job()?;
            session.delete(&path)
        })
    }

    fn busy(&self) -> bool {
        self.worker.busy()
    }

    fn close(&mut self) {
        let _ = self.worker.run(self.limits.call, |session, _| {
            if let Some((device, _)) = session.open.take() {
                let _ = block_on(device.close());
            }
            Ok(())
        });
        self.worker.stop();
    }
}

impl Drop for MtpResponder {
    fn drop(&mut self) {
        self.worker.stop();
    }
}

#[cfg(test)]
#[path = "responder_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "responder_undescribed_tests.rs"]
mod undescribed_tests;

#[cfg(test)]
#[path = "responder_moved_folder_tests.rs"]
mod moved_folder_tests;
