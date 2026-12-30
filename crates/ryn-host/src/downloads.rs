use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use ryn_api::DictionaryState;
use ryn_api::fault::Fault;
use ryn_http::Request;
use ryn_text::text;
use sha2::{Digest, Sha256};

/// The rate limiting rule of `downloads.readwyn.com` blocks an address for 10 s.
const BUSY_WAIT: Duration = Duration::from_secs(10);

const BUSY_TRIES: u32 = 3;

fn busy_wait() -> Duration {
    if cfg!(test) {
        Duration::from_millis(1)
    } else {
        BUSY_WAIT
    }
}

/// A redirect to another host would tell it the address of the user, although the hash check
/// refuses its file.
pub fn storage_hosts(url: &str) -> &'static [&'static str] {
    if url.starts_with("https://huggingface.co/") {
        &[".hf.co", ".huggingface.co"]
    } else if url.starts_with("https://github.com/") && url.contains("/releases/download/") {
        &[
            "release-assets.githubusercontent.com",
            "objects.githubusercontent.com",
        ]
    } else {
        &[]
    }
}

pub const WRITE_PIECE: usize = 1 << 16;

/// The network gives pieces of any size. With writes of a fixed size, the number of writes of a
/// file depends only on its size.
pub struct Pending {
    bytes: Vec<u8>,
    piece: usize,
}

impl Pending {
    pub fn new(piece: usize) -> Pending {
        Pending {
            bytes: Vec::with_capacity(piece),
            piece: piece.max(1),
        }
    }

    pub fn add(&mut self, piece: &[u8], out: &mut impl Write) -> io::Result<()> {
        self.bytes.extend_from_slice(piece);
        let whole = self.bytes.len() / self.piece * self.piece;
        for chunk in self.bytes[..whole].chunks(self.piece) {
            out.write_all(chunk)?;
        }
        self.bytes.drain(..whole);
        Ok(())
    }

    pub fn flush(&mut self, out: &mut impl Write) -> io::Result<()> {
        if !self.bytes.is_empty() {
            out.write_all(&self.bytes)?;
            self.bytes.clear();
        }
        Ok(())
    }
}

fn pause(time: Duration, stop: &AtomicBool) -> bool {
    let end = Instant::now() + time;
    while Instant::now() < end {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100).min(time));
    }
    !stop.load(Ordering::SeqCst)
}

#[derive(Debug, Clone)]
pub struct Wanted {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Clone)]
pub struct Job {
    pub stop: Arc<AtomicBool>,
    pub state: Arc<Mutex<DictionaryState>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum End {
    Done,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub cause: Cause,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Disk(Option<Fault>),
    /// The server does not answer, answers with an error, or the connection was lost.
    Network,
    Gone,
    OtherFile,
}

impl Cause {
    fn with(self, message: impl Into<String>) -> Failure {
        Failure {
            cause: self,
            message: message.into(),
        }
    }
}

pub struct Words {
    pub gone: fn() -> &'static str,
    pub what: &'static str,
    /// The folders of the download under the app folder, without the app folder: 2 for
    /// `Voices/<pack>`.
    pub levels: usize,
}

pub fn disk(path: &Path, error: &io::Error, words: impl FnOnce() -> String) -> String {
    match Fault::of_io(path, error) {
        Some(fault) => fault.message(),
        None => {
            log::warn!("a download: {}: {error}", path.display());
            stopped(words())
        }
    }
}

pub fn not_written(path: &Path) -> impl Fn(io::Error) -> String + '_ {
    move |e| disk(path, &e, || text!("core-download-not-written").to_owned())
}

fn disk_failure(path: &Path, error: &io::Error, words: impl FnOnce() -> String) -> Failure {
    Cause::Disk(Fault::of_io(path, error)).with(disk(path, error, words))
}

fn not_stored(path: &Path) -> impl Fn(io::Error) -> Failure + '_ {
    move |e| Cause::Disk(Fault::of_io(path, &e)).with(not_written(path)(e))
}

fn not_read(path: &Path, error: &io::Error) -> Failure {
    disk_failure(path, error, || text!("core-download-not-read").to_owned())
}

pub const LOCK: &str = "download.lock";

/// Not in the folder: on Windows a folder with an open file does not rename, and a removal renames
/// the folder while a stopped download can still hold its lock.
pub fn beside(folder: &Path) -> PathBuf {
    let mut name = folder.file_name().unwrap_or_default().to_owned();
    name.push(".");
    name.push(LOCK);
    folder.with_file_name(name)
}

const HOLD_PAUSE: Duration = Duration::from_millis(100);

pub struct Hold {
    pub(crate) _file: Option<File>,
}

pub fn hold(path: &Path, stop: &AtomicBool) -> Result<Option<Hold>, String> {
    hold_while(path, || !stop.load(Ordering::SeqCst))
}

pub fn hold_while(path: &Path, goes_on: impl Fn() -> bool) -> Result<Option<Hold>, String> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(not_written(path))?;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Some(Hold { _file: Some(file) })),
            Err(fs::TryLockError::WouldBlock) => {
                if !goes_on() {
                    return Ok(None);
                }
                std::thread::sleep(HOLD_PAUSE);
            }
            Err(fs::TryLockError::Error(_)) => return Ok(Some(Hold { _file: None })),
        }
    }
}

/// A stopped download sees the stop only after a connect (up to 30 s) and an answer (up to 60 s),
/// or after a stall of its body (up to 60 s).
const REMOVAL_WAIT: Duration = Duration::from_secs(180);

pub fn hold_for_removal(lock: &Path) -> Result<Option<Hold>, String> {
    hold_for_removal_within(lock, REMOVAL_WAIT)
}

pub(crate) fn hold_for_removal_within(
    lock: &Path,
    limit: Duration,
) -> Result<Option<Hold>, String> {
    let Ok(file) = OpenOptions::new().write(true).open(lock) else {
        return Ok(None);
    };
    let started = Instant::now();
    loop {
        let left = limit.saturating_sub(started.elapsed());
        match file.try_lock() {
            Ok(()) => return Ok(Some(Hold { _file: Some(file) })),
            Err(fs::TryLockError::WouldBlock) if !left.is_zero() => {
                std::thread::sleep(HOLD_PAUSE.min(left));
            }
            Err(fs::TryLockError::WouldBlock) => return Ok(None),
            Err(fs::TryLockError::Error(_)) => return Ok(Some(Hold { _file: None })),
        }
    }
}

/// A lost connection is an error of the read. A body that ends too early without an error is a
/// shorter file.
fn not_whole(path: &Path) -> Failure {
    match fs::metadata(path) {
        Err(e) => not_read(path, &e),
        Ok(_) => Cause::OtherFile.with(stopped(text!("core-download-lost"))),
    }
}

pub fn stopped(reason: impl std::fmt::Display) -> String {
    text!("core-download-stopped", reason = reason.to_string())
}

pub fn file_len(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

fn sha256_of(path: &Path, stop: &AtomicBool) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        if stop.load(Ordering::SeqCst) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "stopped"));
        }
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(hex::encode(hash.finalize()))
}

pub fn holds(path: &Path, size: u64, sha256: &str, stop: &AtomicBool) -> io::Result<bool> {
    if !path.is_file() || file_len(path) != size {
        return Ok(false);
    }
    Ok(sha256_of(path, stop)? == sha256)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resume {
    GoesOn,
    Complete,
    Again,
    Other,
}

pub fn resume(download: &ryn_http::Download, kept: u64) -> Resume {
    match download.status {
        206 if download.range_start() == Some(kept) => Resume::GoesOn,
        416 if download.complete_length() == Some(kept) => Resume::Complete,
        206 | 416 => Resume::Again,
        _ => Resume::Other,
    }
}

pub fn part_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".part");
    PathBuf::from(name)
}

pub fn download(
    http: &dyn ryn_http::HttpClient,
    files: &[Wanted],
    folder: &Path,
    job: &Job,
    words_of: &Words,
) -> Result<End, String> {
    download_locked(http, files, folder, &beside(folder), job, words_of)
}

pub(crate) fn download_locked(
    http: &dyn ryn_http::HttpClient,
    files: &[Wanted],
    folder: &Path,
    lock: &Path,
    job: &Job,
    words_of: &Words,
) -> Result<End, String> {
    download_then(http, files, folder, lock, job, words_of, || Ok(()))
}

pub fn download_then(
    http: &dyn ryn_http::HttpClient,
    files: &[Wanted],
    folder: &Path,
    lock: &Path,
    job: &Job,
    words_of: &Words,
    finish: impl FnOnce() -> Result<(), String>,
) -> Result<End, String> {
    if job.stop.load(Ordering::SeqCst) {
        return Ok(End::Stopped);
    }
    // Only the folder of the lock: a removal can rename the folder of the download until the
    // download takes the lock.
    if let Some(lock_folder) = lock.parent() {
        let below = folder
            .strip_prefix(lock_folder)
            .map_or(0, |inner| inner.components().count());
        crate::config::make_folders(lock_folder, words_of.levels.saturating_sub(below))
            .map_err(|e| e.message)?;
    }
    let Some(_hold) = hold(lock, &job.stop)? else {
        return Ok(End::Stopped);
    };
    if job.stop.load(Ordering::SeqCst) {
        return Ok(End::Stopped);
    }
    crate::config::make_folders(folder, words_of.levels).map_err(|e| e.message)?;
    let end = transfer(http, files, folder, job, words_of)?;
    if end == End::Done {
        finish()?;
    }
    Ok(end)
}

/// The caller holds the lock of the download.
pub fn transfer(
    http: &dyn ryn_http::HttpClient,
    files: &[Wanted],
    folder: &Path,
    job: &Job,
    words_of: &Words,
) -> Result<End, String> {
    transfer_or_cause(http, files, folder, job, words_of).map_err(|failure| failure.message)
}

/// The caller holds the lock of the download.
pub fn transfer_or_cause(
    http: &dyn ryn_http::HttpClient,
    files: &[Wanted],
    folder: &Path,
    job: &Job,
    words_of: &Words,
) -> Result<End, Failure> {
    let total: u64 = files.iter().map(|f| f.size).sum();
    let started = Instant::now();
    let mut done: u64 = 0;
    for file in files {
        let path = folder.join(&file.name);
        done += if path.is_file() {
            file_len(&path).min(file.size)
        } else {
            file_len(&part_of(&path)).min(file.size)
        };
    }
    let from = done;
    let show = |done: u64| {
        let seconds = started.elapsed().as_secs_f64();
        let speed = (done.saturating_sub(from)) as f64 / seconds.max(1e-3);
        let seconds_left = (seconds >= 2.0 && speed > 0.0)
            .then(|| (total.saturating_sub(done) as f64 / speed).ceil() as u64);
        *job.state.lock() = DictionaryState::Downloading {
            done,
            total: Some(total),
            seconds_left,
        };
    };
    show(done);
    for file in files {
        let path = folder.join(&file.name);
        if path.is_file() {
            match holds(&path, file.size, &file.sha256, &job.stop) {
                Ok(true) => continue,
                Ok(false) => {
                    done = done.saturating_sub(file_len(&path).min(file.size))
                        + file_len(&part_of(&path)).min(file.size);
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(End::Stopped),
                Err(e) => {
                    return Err(not_read(&path, &e));
                }
            }
        }
        if let Some(parent) = path.parent().filter(|p| *p != folder) {
            let levels = parent
                .strip_prefix(folder)
                .map_or(0, |inner| inner.components().count());
            ryn_api::fs_temp::make_folders(parent, levels).map_err(|e| {
                Cause::Disk(Fault::of_io(parent, &e))
                    .with(crate::config::io_error(parent, e).message)
            })?;
        }
        let part = part_of(&path);
        let mut kept = file_len(&part);
        if kept > file.size {
            let _ = fs::remove_file(&part);
            done = done.saturating_sub(kept);
            kept = 0;
        }
        if kept < file.size {
            let mut tries = 0;
            let download = loop {
                let mut request =
                    Request::get(file.url.clone()).redirects_within(storage_hosts(&file.url));
                if kept > 0 {
                    // Not UI text: a header of HTTP.
                    request = request.header("Range", &format!("bytes={kept}-"));
                }
                let download = http.download(&request).map_err(|_| {
                    Cause::Network.with(stopped(text!("core-download-unreachable")))
                })?;
                if job.stop.load(Ordering::SeqCst) {
                    return Ok(End::Stopped);
                }
                if download.status == 429 {
                    tries += 1;
                    if tries >= BUSY_TRIES {
                        return Err(Cause::Network.with(stopped(text!("core-download-busy"))));
                    }
                    if !pause(busy_wait(), &job.stop) {
                        return Ok(End::Stopped);
                    }
                    continue;
                }
                // The kept bytes are fewer than the pinned size, so a 416 that calls them the whole
                // file is of another file.
                if kept > 0 && matches!(resume(&download, kept), Resume::Again | Resume::Complete) {
                    done = done.saturating_sub(kept);
                    kept = 0;
                    continue;
                }
                break download;
            };
            let mut out = match download.status {
                206 if kept > 0 => OpenOptions::new().append(true).open(&part),
                200..=299 => {
                    done = done.saturating_sub(kept);
                    kept = 0;
                    File::create(&part)
                }
                404 | 410 => return Err(Cause::Gone.with((words_of.gone)())),
                status => {
                    log::warn!("a download: the server answered {status}");
                    return Err(
                        Cause::Network.with(stopped(text!("core-download-server-answered")))
                    );
                }
            }
            .map_err(not_stored(&part))?;
            let limit = file.size;
            let mut first = kept == 0;
            let mut body = download.body;
            let mut buffer = vec![0u8; 1 << 16];
            let mut pending = Pending::new(WRITE_PIECE);
            loop {
                let read = body.read(&mut buffer);
                if job.stop.load(Ordering::SeqCst) {
                    pending.flush(&mut out).map_err(not_stored(&part))?;
                    return Ok(End::Stopped);
                }
                let n = match read {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => {
                        pending.flush(&mut out).map_err(not_stored(&part))?;
                        return Err(Cause::Network.with(stopped(text!("core-download-lost"))));
                    }
                };
                if std::mem::take(&mut first) && ryn_http::is_web_page(&buffer[..n]) {
                    drop(out);
                    let _ = fs::remove_file(&part);
                    return Err(Cause::Network.with(Fault::NetworkPortal.message()));
                }
                kept += n as u64;
                if kept > limit {
                    drop(out);
                    let _ = fs::remove_file(&part);
                    return Err(Cause::OtherFile.with(stopped(text!(
                        "core-download-too-large",
                        what = words_of.what
                    ))));
                }
                pending
                    .add(&buffer[..n], &mut out)
                    .map_err(not_stored(&part))?;
                done += n as u64;
                show(done);
            }
            pending.flush(&mut out).map_err(not_stored(&part))?;
            out.sync_all().map_err(not_stored(&part))?;
        }
        if file_len(&part) != file.size {
            return Err(not_whole(&part));
        }
        *job.state.lock() = DictionaryState::Finishing { done, total };
        match sha256_of(&part, &job.stop) {
            Ok(hash) if hash == file.sha256 => {}
            Ok(_) => {
                let _ = fs::remove_file(&part);
                return Err(Cause::OtherFile.with(text!("core-download-not-expected")));
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(End::Stopped),
            Err(e) => {
                return Err(not_read(&part, &e));
            }
        }
        ryn_api::fs_retry::rename(&part, &path)
            .and_then(|()| match path.parent() {
                Some(parent) => ryn_api::fs_temp::sync_folder_checked(parent),
                None => Ok(()),
            })
            .map_err(|e| disk_failure(&path, &e, || text!("core-download-not-kept").to_owned()))?;
        show(done);
    }
    Ok(End::Done)
}

#[cfg(test)]
#[path = "downloads_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "downloads_faults_tests.rs"]
mod faults_tests;

#[cfg(test)]
#[path = "downloads_redirect_hosts_tests.rs"]
mod redirect_hosts_tests;

#[cfg(test)]
#[path = "downloads_hostile_server_tests.rs"]
mod hostile_server_tests;

#[cfg(test)]
#[path = "downloads_full_writes_tests.rs"]
mod full_writes_tests;

#[cfg(test)]
#[path = "downloads_resume_tests.rs"]
mod resume_tests;
