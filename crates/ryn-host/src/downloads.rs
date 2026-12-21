//! The download of a list of pinned files into a folder: the voices
//! (`docs/reading/listening.md`, "Downloads") and the materials of the 3D library
//! (`docs/library/3d.md`, "Assets").
//!
//! Each file goes to `<file>.part`; the core checks its size and its SHA-256 and renames it.
//! A new download keeps each file with the pinned SHA-256 and goes on with a `.part` file from where
//! it stopped (an HTTP range request). Only a 206 that starts at the end of the kept bytes goes
//! on from them: another answer to the range request (a 416, a 206 of other bytes) starts the
//! file again from the first byte ([`resume`]). A server that sends more than the pinned size of a file
//! stops the download. A server that answers 429 gets the request again after a wait, a few
//! times (`docs/security.md`, "Outbound connections").
//!
//! # Faults of the computer
//!
//! A download of pinned files (the voices, the materials of the 3D library, the fonts of the
//! scripts, and the accent icons) gives the message of the fault for an error of a file or a
//! folder ([`disk`], the rule of the dictionary download too). It makes only its own folders
//! under the app folder (`Words::levels`, `ryn_api::fs_temp::make_folders`): a download into
//! an app folder that is gone fails with `fault-folder-gone` and makes no folder.
//!
//! - The download renames each checked file from its `.part` and syncs the folder, so that a
//!   power loss does not lose the file. The download writes the `.part` file in whole pieces
//!   of 64 KiB ([`Pending`]), whatever pieces the network gives, so the number of writes of a
//!   file depends on its size only. The progress counts each piece of the network as it
//!   comes, and a stop or a lost connection writes the bytes of each earlier piece first: a
//!   new try goes on from them, and asks again for the piece of the read that the stop ended.
//!   The download of a dictionary does the same. The `ready` marker of a voice pack goes
//!   through `ryn_api::fs_temp::replace`: a stop leaves no part of it.
//! - A web page at the start of a file (`ryn_http::is_web_page`) is the page of a portal: the
//!   download stops with `fault-network-portal`, and its `.part` goes.
//! - A `.part` file that is gone after its write (its folder went away) gives the message of
//!   the fault, not a lost connection.
//! - A folder that a download makes reaches the disk with the folder above it
//!   (`ryn_api::fs_temp::make_folders`).
//! - One download into a folder at a time on this computer. The download holds the lock of
//!   `<folder>.download.lock` beside its folder ([`hold`], [`beside`]). The dictionary
//!   download uses the same lock. A second copy of the app waits, then finds the files that
//!   the first copy checked.
//! - The materials of the 3D library use `3D Library.download.lock` in the app folder. Their
//!   removal renames the whole folder `3D Library`.
//! - The lock file is never in a folder that a removal renames. On Windows, a folder that
//!   holds an open file does not rename. The lock files stay after a removal. They hold no
//!   data.
//! - A download whose thread does not start leaves a failed job with the message
//!   `core-download-cannot-start`. The next start tries again.
//! - A download makes the folder of its lock first. It makes its own folder only after it
//!   holds the lock, because a removal can rename that folder until then.
//! - A download checks its stop before it makes a folder, when it takes the lock, and when
//!   the server answers. After a stop, it opens no file.
//! - The work after a download runs while the download holds its lock ([`download_then`]).
//!   This work is the `ready` marker and the measure of the speed of a voice pack, the choice
//!   of a font, and for the 3D materials the yes again and the removal of the folders of
//!   earlier versions.
//! - A start of the download of the 3D materials gives the files that are not there to the
//!   download. At the end, under the lock, it saves the yes again, because a removal can have
//!   saved "no" while the download waited for the lock. Then it checks the whole tier with
//!   the notes of the hashes, and the files that the removal took download again, as the user
//!   asked for them last: the bar of the download starts again for these files. A file that
//!   does not read fails the download with the message of the fault, and a download that
//!   fails keeps the yes, as any failed download does.
//! - A start of the download of a font gives every file of the font to the download. Under
//!   the lock, the download checks each file and downloads only the files that are not there.
//!   Then it saves the choice. So a removal that held the lock cannot leave the choice without
//!   the files.
//! - A removal takes the lock first ([`hold_for_removal`]), before it changes the settings.
//!   It waits until a download that it stopped, or a download of a second copy of the app,
//!   ends. Then no file in the folder is open when it renames the folder. A choice that the
//!   download saved at its end does not stay.
//! - A removal waits at most 180 s. Then it goes on without the lock. A copy of the app that
//!   does not end does not stop a removal.
//! - A removal opens the lock file and makes none. If the lock file does not open, no
//!   download holds it, and the removal goes on.
//! - The state of a voice pack, of the 3D materials, and of the font of a script gives the
//!   message of the fault if a check cannot read a file (the `ready` marker, a material
//!   file), or if the app folder is gone. Then the download does not look as if it never
//!   happened.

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

/// The wait after an answer 429. The rate limiting rule of `downloads.readwyn.com` blocks an
/// address for 10 s (`docs/website/site.md`, "Hosting").
const BUSY_WAIT: Duration = Duration::from_secs(10);

/// The requests of one file that a busy server can refuse before the download stops
/// (`docs/security.md`). The waits between them take 20 s, so a server that stays busy, also
/// with a `Retry-After` of a day, stops the download in time, with `core-download-busy`. The
/// rate limiting rule of `downloads.readwyn.com` lets the second request through.
const BUSY_TRIES: u32 = 3;

/// The wait after an answer 429: [`BUSY_WAIT`], and a millisecond in the tests.
fn busy_wait() -> Duration {
    if cfg!(test) {
        Duration::from_millis(1)
    } else {
        BUSY_WAIT
    }
}

/// The hosts besides its own that a redirect of a download may go to: the storage hosts of
/// Hugging Face for its files, the storage hosts of the release files of GitHub (the
/// dictionary, `ryn_dict::wordnet::URLS`), and none for `downloads.readwyn.com`: the site of
/// the project answers without a redirect (`docs/security.md`, "Outbound connections"). A
/// redirect to another host would tell it
/// the address of the user, although the hash check or the build refuses its file.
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

/// The size of each write of a download to its `.part` file ([`Pending`]).
pub const WRITE_PIECE: usize = 1 << 16;

/// The bytes of a download that wait for their write. The network gives a body in pieces of
/// any size, and a write of each piece at once would make the number of writes of a file
/// differ from run to run. The file gets the bytes in whole pieces of a fixed size, and the
/// rest at the end ([`Pending::flush`]): the number of writes of a whole file depends on its
/// size only. The progress counts each piece of the network as it comes. A stop and a lost
/// connection write the bytes of each earlier piece first: the `.part` file keeps them, and
/// a new try goes on from there. The piece of the read that the stop ends is not written: the
/// new try asks for it again from the length of the `.part` file.
pub struct Pending {
    bytes: Vec<u8>,
    piece: usize,
}

impl Pending {
    /// Bytes that go to the file in writes of `piece` bytes.
    pub fn new(piece: usize) -> Pending {
        Pending {
            bytes: Vec::with_capacity(piece),
            piece: piece.max(1),
        }
    }

    /// Adds `piece`, and writes each whole piece of bytes to `out`.
    pub fn add(&mut self, piece: &[u8], out: &mut impl Write) -> io::Result<()> {
        self.bytes.extend_from_slice(piece);
        let whole = self.bytes.len() / self.piece * self.piece;
        for chunk in self.bytes[..whole].chunks(self.piece) {
            out.write_all(chunk)?;
        }
        self.bytes.drain(..whole);
        Ok(())
    }

    /// Writes the bytes that wait to `out`.
    pub fn flush(&mut self, out: &mut impl Write) -> io::Result<()> {
        if !self.bytes.is_empty() {
            out.write_all(&self.bytes)?;
            self.bytes.clear();
        }
        Ok(())
    }
}

/// Waits `time`, and gives false if the stop flag ends the wait first.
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

/// One file to download: its path in the folder, its address, its size, and its hash.
#[derive(Debug, Clone)]
pub struct Wanted {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// A download that goes on: its stop flag and its state.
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

/// The words of the errors of one kind of download.
pub struct Words {
    /// The server answers 404 or 410: "The server does not have this voice any more."
    pub gone: fn() -> &'static str,
    /// What the files are: the key of the message `core-download-too-large`, for
    /// example "voice".
    pub what: &'static str,
    /// The folders of the download under the app folder, for example 2 for
    /// `Voices/<pack>`: the download makes at most these, never the app folder above them
    /// (`ryn_api::fs_temp::make_folders`, `docs/storage.md`, "A folder that is gone").
    pub levels: usize,
}

/// The message of an error of a file or a folder of a download: the message of the fault
/// of the computer if the error is one (`docs/storage.md`, "Faults of the computer"), else
/// `words` as the reason of a download that stopped. The words of the system go to the log
/// (`docs/ui/text.md`, "Messages of failure").
pub fn disk(path: &Path, error: &io::Error, words: impl FnOnce() -> String) -> String {
    match Fault::of_io(path, error) {
        Some(fault) => fault.message(),
        None => {
            log::warn!("a download: {}: {error}", path.display());
            stopped(words())
        }
    }
}

/// The error of a write of the file of a download at `path`, as [`disk`] gives it.
pub fn not_written(path: &Path) -> impl Fn(io::Error) -> String + '_ {
    move |e| disk(path, &e, || text!("core-download-not-written").to_owned())
}

/// The end of the name of the file that a download of pinned files holds locked while it
/// runs (`docs/storage.md`, "Faults of the computer"): `<folder>.download.lock` beside the
/// folder of the download ([`beside`]), or `download.lock` in the folder of the accent icons.
pub const LOCK: &str = "download.lock";

/// The lock file of a download into `folder`: beside the folder, not in it. On Windows a
/// folder that holds an open file does not rename, and a removal renames the folder while a
/// download that it stopped can still hold its lock.
pub fn beside(folder: &Path) -> PathBuf {
    let mut name = folder.file_name().unwrap_or_default().to_owned();
    name.push(".");
    name.push(LOCK);
    folder.with_file_name(name)
}

/// The pause between two tries of the lock of a download that another process holds.
const HOLD_PAUSE: Duration = Duration::from_millis(100);

/// The lock of a download: while a download holds it, no other process (a second copy of
/// the app) downloads into the same folder. The lock goes when the hold drops.
pub struct Hold {
    // `None` on a file system without locks.
    pub(crate) _file: Option<File>,
}

/// Takes the lock of the file `path`, which it makes if it is missing. While another process
/// holds it, the download waits, and tries again every [`HOLD_PAUSE`]. `None` if `stop` is
/// set while it waits. A file system without locks gives a hold without a lock: the download
/// goes on without it.
pub fn hold(path: &Path, stop: &AtomicBool) -> Result<Option<Hold>, String> {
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
                if stop.load(Ordering::SeqCst) {
                    return Ok(None);
                }
                std::thread::sleep(HOLD_PAUSE);
            }
            Err(fs::TryLockError::Error(_)) => return Ok(Some(Hold { _file: None })),
        }
    }
}

/// The longest wait of a removal for a download. A download that the removal stopped sees the
/// stop after its request (a connect of up to 30 s and an answer of up to 60 s) or after a
/// read of its body (a stall of up to 60 s, `ryn_http::DOWNLOAD_STALL`), so it ends first.
const REMOVAL_WAIT: Duration = Duration::from_secs(180);

/// Waits until no download that holds the lock file `lock` runs on this computer (a
/// download of this process that a stop ends, or of a second copy of the app), and holds the
/// lock while the caller removes the folder of the download: on Windows a folder with an open
/// file does not rename. `None` if no download can hold the lock: the lock file is not there
/// (the removal makes no file, so a full disk does not stop it). `None` too after
/// [`REMOVAL_WAIT`]: the removal goes on without the lock, as a copy of the app that does
/// not end must not stop it. The result is never an error.
pub fn hold_for_removal(lock: &Path) -> Result<Option<Hold>, String> {
    hold_for_removal_within(lock, REMOVAL_WAIT)
}

/// [`hold_for_removal`] with the longest wait `limit`.
pub(crate) fn hold_for_removal_within(
    lock: &Path,
    limit: Duration,
) -> Result<Option<Hold>, String> {
    // A lock file that does not open (it is missing, or another error) holds no download
    // that the removal can wait for: the removal goes on, and its rename gives its own error.
    let Ok(file) = OpenOptions::new().write(true).open(lock) else {
        return Ok(None);
    };
    let deadline = Instant::now() + limit;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Some(Hold { _file: Some(file) })),
            Err(fs::TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(HOLD_PAUSE);
            }
            Err(fs::TryLockError::WouldBlock) => return Ok(None),
            Err(fs::TryLockError::Error(_)) => return Ok(Some(Hold { _file: None })),
        }
    }
}

/// The error of a file of a download whose size is not the size that the download wrote:
/// the message of the fault if the file is gone (its folder went away), else a lost
/// connection.
fn not_whole(path: &Path) -> String {
    match fs::metadata(path) {
        Err(e) => disk(path, &e, || text!("core-download-not-read").to_owned()),
        Ok(_) => stopped(text!("core-download-lost")),
    }
}

/// The state of a download that stopped for `reason`, a clause of `core-download-*`.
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

/// True if the file at `path` has `size` bytes and the SHA-256 `sha256`. A file that is not
/// there does not have them. A file that does not read gives its error: the caller tells
/// the user the fault, or takes the file as missing. The stop flag ends the hash with an
/// error of kind `Interrupted`.
pub fn holds(path: &Path, size: u64, sha256: &str, stop: &AtomicBool) -> io::Result<bool> {
    if !path.is_file() || file_len(path) != size {
        return Ok(false);
    }
    Ok(sha256_of(path, stop)? == sha256)
}

/// What the answer to a request for the bytes after the `kept` bytes of a partial file
/// means for those bytes: the one rule of the downloads of the voices, the fonts, the
/// materials of the 3D library, and the dictionaries (`docs/security.md`, "Outbound
/// connections").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resume {
    /// A 206 that starts at the end of the kept bytes: its body goes on from them.
    GoesOn,
    /// A 416 whose `Content-Range` gives the kept bytes as the whole file: the server has
    /// no more bytes, and the kept bytes are complete.
    Complete,
    /// Another 206 or 416: the kept bytes do not fit the file of the server, and the body
    /// is not a part of the file. The download starts again from the first byte, with a
    /// request without a range.
    Again,
    /// Any other answer: its status tells (a 200 sends the whole file again).
    Other,
}

/// The [`Resume`] of the answer `download` to a range request after `kept` bytes.
pub fn resume(download: &ryn_http::Download, kept: u64) -> Resume {
    match download.status {
        206 if download.range_start() == Some(kept) => Resume::GoesOn,
        416 if download.complete_length() == Some(kept) => Resume::Complete,
        206 | 416 => Resume::Again,
        _ => Resume::Other,
    }
}

/// The partial file of a file of a download.
pub fn part_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".part");
    PathBuf::from(name)
}

/// Downloads `files` into `folder` and checks each one. The progress goes into the state of
/// `job`; its stop flag ends the download with [`End::Stopped`].
pub fn download(
    http: &dyn ryn_http::HttpClient,
    files: &[Wanted],
    folder: &Path,
    job: &Job,
    words_of: &Words,
) -> Result<End, String> {
    download_locked(http, files, folder, &beside(folder), job, words_of)
}

/// [`download`] with the lock file `lock`. Its folder must be there after the folders of the
/// download are made, and no removal may rename a folder above it while the download runs.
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

/// [`download_locked`], then `finish` (the marker of a pack, the choice of a font) if the
/// download is done, while the download still holds its lock: a removal that waits for the
/// lock finds that work done, and no file of the folder open. A stop before the first step
/// makes no folder; a stop seen when the lock is taken does nothing more.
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
    // First only the folder of the lock: a removal that holds the lock can rename the folder
    // of the download until the download takes the lock.
    if let Some(lock_folder) = lock.parent() {
        let below = folder
            .strip_prefix(lock_folder)
            .map_or(0, |inner| inner.components().count());
        crate::config::make_folders(lock_folder, words_of.levels.saturating_sub(below))
            .map_err(|e| e.message)?;
    }
    // One download into a folder at a time on this computer: a second copy of the app waits
    // here, then finds the files that the first copy checked.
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

/// The transfer and the check of each file of a download that holds its lock. The work after
/// a download can call it again under the same lock (the files that a removal took while the
/// download waited, `library3d_materials`).
pub fn transfer(
    http: &dyn ryn_http::HttpClient,
    files: &[Wanted],
    folder: &Path,
    job: &Job,
    words_of: &Words,
) -> Result<End, String> {
    let total: u64 = files.iter().map(|f| f.size).sum();
    let started = Instant::now();
    let mut done: u64 = 0;
    // The bytes that the files on disk already hold.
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
        // A file stays only if it has the pinned bytes: a new release can pin other bytes of
        // the same size under the same name (`docs/security.md`).
        if path.is_file() {
            match holds(&path, file.size, &file.sha256, &job.stop) {
                Ok(true) => continue,
                // The count above took this file; the download goes on with its `.part`.
                Ok(false) => {
                    done = done.saturating_sub(file_len(&path).min(file.size))
                        + file_len(&part_of(&path)).min(file.size);
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(End::Stopped),
                Err(e) => {
                    return Err(disk(&path, &e, || {
                        text!("core-download-not-read").to_owned()
                    }));
                }
            }
        }
        // A file can be in a folder of the download (`espeak-ng-data/`, `packed/`).
        // It goes only under the folder of the download, which is there.
        if let Some(parent) = path.parent().filter(|p| *p != folder) {
            let levels = parent
                .strip_prefix(folder)
                .map_or(0, |inner| inner.components().count());
            crate::config::make_folders(parent, levels).map_err(|e| e.message)?;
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
                let download = http
                    .download(&request)
                    .map_err(|_| stopped(text!("core-download-unreachable")))?;
                // A stop that came while the request ran: no file opens, so the kept
                // bytes stay and no file of the folder is open for a removal.
                if job.stop.load(Ordering::SeqCst) {
                    return Ok(End::Stopped);
                }
                if download.status == 429 {
                    tries += 1;
                    if tries >= BUSY_TRIES {
                        return Err(stopped(text!("core-download-busy")));
                    }
                    if !pause(busy_wait(), &job.stop) {
                        return Ok(End::Stopped);
                    }
                    continue;
                }
                // The kept bytes go on only with a 206 that starts at their end. Another
                // 206 or a 416 starts the file again from the first byte, and its body
                // never goes into the `.part` file. The kept bytes are fewer than the
                // pinned size, so a 416 that calls them the whole file is of another file
                // too ([`resume`]).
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
                404 | 410 => return Err((words_of.gone)().to_owned()),
                status => {
                    log::warn!("a download: the server answered {status}");
                    return Err(stopped(text!("core-download-server-answered")));
                }
            }
            .map_err(not_written(&part))?;
            // A file of a pinned size has no byte past it: the download stops at the first one
            // and writes none of it.
            let limit = file.size;
            // The first bytes of a file from its start show the web page of a portal.
            let mut first = kept == 0;
            let mut body = download.body;
            let mut buffer = vec![0u8; 1 << 16];
            // Whole pieces for each write: the number of writes depends on the size of the
            // file only ([`Pending`]).
            let mut pending = Pending::new(WRITE_PIECE);
            loop {
                let read = body.read(&mut buffer);
                if job.stop.load(Ordering::SeqCst) {
                    pending.flush(&mut out).map_err(not_written(&part))?;
                    return Ok(End::Stopped);
                }
                let n = match read {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => {
                        pending.flush(&mut out).map_err(not_written(&part))?;
                        return Err(stopped(text!("core-download-lost")));
                    }
                };
                if std::mem::take(&mut first) && ryn_http::is_web_page(&buffer[..n]) {
                    drop(out);
                    let _ = fs::remove_file(&part);
                    return Err(Fault::NetworkPortal.message());
                }
                kept += n as u64;
                if kept > limit {
                    drop(out);
                    let _ = fs::remove_file(&part);
                    return Err(stopped(text!(
                        "core-download-too-large",
                        what = words_of.what
                    )));
                }
                pending
                    .add(&buffer[..n], &mut out)
                    .map_err(not_written(&part))?;
                done += n as u64;
                show(done);
            }
            pending.flush(&mut out).map_err(not_written(&part))?;
            out.sync_all().map_err(not_written(&part))?;
        }
        if file_len(&part) != file.size {
            return Err(not_whole(&part));
        }
        *job.state.lock() = DictionaryState::Finishing { done, total };
        match sha256_of(&part, &job.stop) {
            Ok(hash) if hash == file.sha256 => {}
            Ok(_) => {
                let _ = fs::remove_file(&part);
                return Err(text!("core-download-not-expected").to_owned());
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(End::Stopped),
            Err(e) => {
                return Err(disk(&part, &e, || {
                    text!("core-download-not-read").to_owned()
                }));
            }
        }
        // The new name reaches the disk with its folder: a power loss after the download
        // does not lose the file (`docs/storage.md`, "Faults of the computer").
        fs::rename(&part, &path)
            .and_then(|()| match path.parent() {
                Some(parent) => ryn_api::fs_temp::sync_folder_checked(parent),
                None => Ok(()),
            })
            .map_err(|e| disk(&path, &e, || text!("core-download-not-kept").to_owned()))?;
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
