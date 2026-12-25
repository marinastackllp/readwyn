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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub folder: bool,
    pub size: u64,
    /// In seconds since 1970. The device gives no time zone: the time counts as UTC.
    pub modified: Option<i64>,
}

/// `mtp-rs` keeps the answer to a request that reads no file in one buffer without a cap, and only
/// `call` stops its growth: on USB 2, 60 MB/s × 20 s is 1.2 GB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub call: Duration,
    pub per_mib: Duration,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            call: Duration::from_secs(20),
            per_mib: Duration::from_secs(5),
        }
    }
}

impl Limits {
    pub fn transfer(&self, bytes: u64) -> Duration {
        let mib = u32::try_from(bytes / (1 << 20))
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        self.call.saturating_add(self.per_mib.saturating_mul(mib))
    }
}

/// A path is relative to the storage root; the root folder is `""`. Two names can differ only in
/// letter case.
pub trait Responder: Send {
    fn model(&mut self) -> Option<String>;
    fn space(&mut self) -> Result<Space, MtpError>;
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError>;
    fn forget(&mut self);
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError>;
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError>;
    fn reads_parts(&self) -> bool;
    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError>;
    fn delete(&mut self, path: &str) -> Result<(), MtpError>;
    fn busy(&self) -> bool;
    /// [`MtpError::Busy`] while a write past its time limit goes on: close it again later.
    fn close(&mut self) -> Result<(), MtpError>;
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Collected {
    pub(crate) bytes: Vec<u8>,
    pub(crate) past_end: bool,
}

/// Holds at most `len` bytes and one chunk, whatever the device sends.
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

fn chunks_of(download: FileDownload) -> impl Stream<Item = Result<Bytes, mtp_rs::Error>> + Unpin {
    Box::pin(futures::stream::unfold(
        download,
        |mut download| async move { download.next_chunk().await.map(|chunk| (chunk, download)) },
    ))
}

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

/// On Windows, `mtp-rs` gives an object that the device does not describe with an empty name, not
/// as [`ListingItem::Skipped`].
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

/// An object that the device does not describe fails the list: a list without it makes a sync
/// remove the highlights of the book from the library.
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

/// A device that shows no storage has its file transfer off: it is not a device without files.
pub(crate) fn user_storage(storages: Vec<Storage>) -> Result<Storage, MtpError> {
    storages.into_iter().next().ok_or(MtpError::NoStorage)
}

/// Android gives its objects new handles after a media scan.
fn stale(error: &mtp_rs::Error) -> bool {
    matches!(error, mtp_rs::Error::StaleHandle | mtp_rs::Error::NotFound)
}

pub type Opener =
    Box<dyn FnMut() -> LocalBoxFuture<'static, Result<MtpDevice, mtp_rs::Error>> + Send>;

struct Session {
    opener: Opener,
    open: Option<(MtpDevice, Storage)>,
    listings: HashMap<String, Vec<ObjectInfo>>,
    bound: Bound,
    call: Duration,
    settle: bool,
}

/// For a request that writes: to its end, never under a timer.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    futures::executor::block_on(future)
}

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

pub(crate) fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

impl Session {
    fn reading<T>(
        &mut self,
        deadline: Option<Instant>,
        job: impl FnOnce(&mut Session) -> Result<T, MtpError>,
    ) -> Result<T, MtpError> {
        self.settle().map_err(MtpError::of_read)?;
        self.bound = Bound {
            deadline,
            call: self.call,
        };
        let result = job(self);
        self.bound = self.writing();
        result.map_err(MtpError::of_read)
    }

    fn writing(&self) -> Bound {
        Bound {
            deadline: None,
            call: self.call,
        }
    }

    fn writing_job(&mut self) -> Result<(), MtpError> {
        self.bound = self.writing();
        self.settle()
    }

    /// On Android, an upload that stops can leave its edit open, and `mtp-rs` ends the edit before
    /// the next request of the session. A drop in the middle of that end loses the rest of its
    /// steps, and the cut file stays. So one small request goes first: its drop at the call limit
    /// comes after that end.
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
            self.settle = false;
            self.open = Some((device, storage));
        }
        match &self.open {
            Some((_, storage)) => Ok(storage),
            None => Err(MtpError::Gone),
        }
    }

    fn fail(&mut self, error: MtpError) -> MtpError {
        if error.ends_session() {
            self.open = None;
            self.listings.clear();
        }
        error
    }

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
                if let Some(partial) = error.partial {
                    let _ = block_on(storage.delete(partial));
                }
                // Now, before the next request of this job.
                self.settle = true;
                let _ = self.settle();
                Err(self.fail(MtpError::of(error.source, path)))
            }
        }
    }

    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        let deleted = match self.delete_object(path)? {
            Err(e) if stale(&e) => self.delete_object(path)?,
            deleted => deleted,
        };
        deleted.map_err(|e| self.fail(MtpError::unread(e, path)))
    }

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

pub struct MtpResponder {
    worker: Worker<Session>,
    limits: Limits,
    model: Option<String>,
    partial: bool,
}

impl MtpResponder {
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
        let writes = self.worker.writes().clone();
        self.worker.run(self.limits.call, move |session, deadline| {
            // The recovery writes, so it runs after `reading`, without a deadline.
            let found = session.reading(deadline, |session| Files::list(session, &folder))?;
            let _write = writes.begin();
            replace::recover(session, &folder, found).map_err(MtpError::of_read)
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
        self.worker.run_write(limit, move |session| {
            session.writing_job()?;
            replace::write(session, &path, &bytes, modified)
        })
    }

    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        let path = path.to_owned();
        self.worker.run_write(self.limits.call, move |session| {
            session.writing_job()?;
            session.delete(&path)
        })
    }

    fn busy(&self) -> bool {
        self.worker.busy()
    }

    fn close(&mut self) -> Result<(), MtpError> {
        let closed = self.worker.run(self.limits.call, |session, _| {
            if let Some((device, _)) = session.open.take() {
                let _ = block_on(device.close());
            }
            Ok(())
        });
        if closed == Err(MtpError::Busy) && self.worker.writes().any() {
            return Err(MtpError::Busy);
        }
        self.worker.stop();
        Ok(())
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

#[cfg(test)]
#[path = "responder_eject_during_a_late_write_tests.rs"]
mod eject_during_a_late_write_tests;
