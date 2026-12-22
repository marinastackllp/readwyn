//! The dictionaries of this Mac: their order and the download of a dictionary for offline
//! use.
//!
//! - A download runs on its own thread and writes the file of the dictionary
//!   (`Offline::partial_path`). The bytes stay after a stop, an error, or a quit; the next
//!   download asks for the rest (`Range`). A server that sends the whole file again
//!   starts the file again. A server that answers 416 with the length of the kept bytes as
//!   the length of the file has no more bytes: the kept bytes are the whole file.
//! - A server that the app cannot reach, or that does not have the file any more, gives
//!   way to the next address of the dictionary. Each address has the same checks: its
//!   hosts, the limit of the body, and the build of the index. The next address starts
//!   from the first byte, so the bytes of two addresses never mix.
//! - When the file is complete, the dictionary builds its index from it, and the file is
//!   deleted. If a fault of the computer (a full disk) stops the build, the file stays. If
//!   the build fails for the file, the file is deleted too: its bytes are of no use.
//! - The progress of each download is in memory. After a restart, a dictionary with kept
//!   bytes is not downloaded until the user downloads it again.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use parking_lot::Mutex;
use ryn_api::fault::Fault;
use ryn_api::{ApiError, ApiResult, DictionaryInfo, DictionaryState, ErrorKind};
use ryn_dict::{Dictionary, Offline};
use ryn_http::{HttpClient, Request};
use ryn_text::text;

use crate::{WordsHost, config};

/// The estimate of the time left starts after this much of a download.
const SPEED_AFTER_SECONDS: f64 = 2.0;

/// The body of a download may be this many times the size that the dictionary gives for
/// it (`Offline::download_size`), plus [`BODY_MARGIN`]. The size is an estimate (the file
/// of Open English WordNet was 11.3 MB in December 2026, the estimate is 11.4 MB), so twice
/// the size leaves room for a file that grew. A server that sends more (a body without an end)
/// would fill the disk: the download stops and its bytes are deleted. `docs/security.md`
/// gives the rule.
const BODY_FACTOR: u64 = 2;
/// The bytes that the body of a download may have over [`BODY_FACTOR`] times its size
/// (1 MiB, `docs/security.md`). Twice a small size leaves little room for a file that
/// grew, so the margin gives that room to a dictionary with a small size. The real file of
/// Open English WordNet (11.3 MB, of an estimate of 11.4 MB) does not need it.
const BODY_MARGIN: u64 = 1 << 20;

/// The most bytes of the body of a download: [`BODY_FACTOR`] times the download size of the
/// dictionary, plus [`BODY_MARGIN`]. The download size is one estimate for the dictionary, so
/// the limit is the same for each address.
fn body_limit(offline: &dyn Offline) -> u64 {
    offline
        .download_size()
        .saturating_mul(BODY_FACTOR)
        .saturating_add(BODY_MARGIN)
}

fn too_large() -> String {
    stopped(text!("core-download-too-large", what = "dictionary"))
}

/// The downloads that go on, or that failed, by the name of the dictionary.
#[derive(Default)]
pub(crate) struct Downloads(Arc<Mutex<HashMap<String, Job>>>);

#[derive(Clone)]
struct Job {
    stop: Arc<AtomicBool>,
    progress: Arc<Mutex<Progress>>,
}

impl Job {
    fn is(&self, other: &Job) -> bool {
        Arc::ptr_eq(&self.stop, &other.stop)
    }
}

enum Phase {
    Downloading { done: u64, total: Option<u64> },
    Finishing { done: u64, total: u64 },
    Failed(String),
}

struct Progress {
    phase: Phase,
    /// When the bytes of this download started to come, and how many were kept before.
    started: Instant,
    from: u64,
}

impl Progress {
    fn state(&self) -> DictionaryState {
        match &self.phase {
            Phase::Downloading { done, total } => {
                let seconds = self.started.elapsed().as_secs_f64();
                let speed = (*done - self.from) as f64 / seconds;
                let seconds_left = match total {
                    Some(total) if seconds >= SPEED_AFTER_SECONDS && speed > 0.0 => {
                        Some((total.saturating_sub(*done) as f64 / speed).ceil() as u64)
                    }
                    _ => None,
                };
                DictionaryState::Downloading {
                    done: *done,
                    total: *total,
                    seconds_left,
                }
            }
            Phase::Finishing { done, total } => DictionaryState::Finishing {
                done: *done,
                total: *total,
            },
            Phase::Failed(message) => DictionaryState::Failed {
                message: message.clone(),
            },
        }
    }
}

fn file_len(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// The file next to the download that names its address.
fn url_file(partial: &Path) -> PathBuf {
    let mut name = partial.file_name().unwrap_or_default().to_owned();
    name.push(".url");
    partial.with_file_name(name)
}

/// The file that a download into `partial` holds locked while it runs: beside the folder of
/// the download (`Dictionaries/WordNet.download.lock`, [`crate::downloads::beside`]), not
/// in it, because a removal renames that folder.
fn lock_file(partial: &Path) -> PathBuf {
    match partial.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(folder) => crate::downloads::beside(folder),
        None => crate::downloads::beside(partial),
    }
}

/// Takes the lock of the download into `partial` ([`crate::downloads::hold`]): while
/// another process holds it, the download waits. `None` if the user stops the download
/// while it waits.
fn hold(partial: &Path, job: &Job) -> Result<Option<crate::downloads::Hold>, String> {
    crate::downloads::hold(&lock_file(partial), &job.stop)
}

pub(crate) use ryn_host::timestamp;

fn not_found(name: &str) -> ApiError {
    ApiError::not_found(text!("core-dictionary-not-found", name = name))
}

fn not_downloaded(name: &str) -> ApiError {
    ApiError::invalid(text!("core-dictionary-no-download", name = name))
}

enum End {
    Done,
    Stopped,
}

/// What an address of a download gave.
enum Answer {
    Body(ryn_http::Download),
    /// The kept bytes are the whole file.
    Complete,
    /// The app did not reach the server: the next address.
    Next,
}

use crate::downloads::{Resume, disk, not_written, stopped};

/// The error of a read of the file of a download at `path`, as [`disk`] gives it.
fn not_read(path: &Path) -> impl Fn(io::Error) -> String + '_ {
    move |e| disk(path, &e, || text!("core-download-not-read").to_owned())
}

/// The message of a build of a dictionary that failed. SQLite says "disk I/O error" for a
/// full disk, a missing permission, and a folder that is gone alike: a probe of the folder
/// of the download finds the fault (`fault_probe`). A build fails for the file, for example,
/// if the file is not a WN-LMF file or has no English lexicon.
fn build_error(message: String, folder: Option<&Path>) -> String {
    let error = ApiError::new(ErrorKind::Io, message);
    match folder {
        Some(folder) => crate::fault_probe::refine(error, &[folder]).message,
        None => error.message,
    }
}

/// A reader that counts the bytes into the progress and fails when the user stops.
struct Counted<'a, R> {
    inner: R,
    job: &'a Job,
    done: u64,
}

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.job.stop.load(Ordering::SeqCst) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "stopped"));
        }
        let n = self.inner.read(buf)?;
        self.done += n as u64;
        if let Phase::Finishing { done, .. } = &mut self.job.progress.lock().phase {
            *done = self.done;
        }
        Ok(n)
    }
}

/// Downloads the file of `offline` (or the rest of it) and builds its index.
fn run(http: &dyn HttpClient, offline: &dyn Offline, job: &Job) -> Result<End, String> {
    let partial = offline.partial_path();
    let folder = partial.parent().filter(|p| !p.as_os_str().is_empty());
    // A download that a removal stopped before it began makes no folder.
    if job.stop.load(Ordering::SeqCst) {
        return Ok(End::Stopped);
    }
    // First only the folder of the dictionaries, where the lock is: a removal that holds the
    // lock can rename the folder of the download until the download takes the lock. Never the
    // app folder above it: a download into an app folder that is gone fails with
    // `fault-folder-gone` and makes no folder (`docs/storage.md`, "A folder that is gone").
    if let Some(dictionaries) = folder.and_then(Path::parent) {
        crate::config::make_folders(dictionaries, 1).map_err(|e| e.message)?;
    }
    // One download of a dictionary at a time on this computer: a second copy of the app
    // waits here, then finds the dictionary that the first copy installed
    // (`docs/reading/dictionaries.md`, "Two copies of the app").
    let Some(_hold) = hold(&partial, job)? else {
        return Ok(End::Stopped);
    };
    if job.stop.load(Ordering::SeqCst) {
        return Ok(End::Stopped);
    }
    if let Some(folder) = folder {
        crate::config::make_folders(folder, 2).map_err(|e| e.message)?;
    }
    if offline.installed_at().is_some() {
        return Ok(End::Done);
    }
    let urls_file = url_file(&partial);
    let limit = body_limit(offline);
    // A file over the limit is of no use: its bytes are deleted.
    let discard = || {
        let _ = fs::remove_file(&partial);
        let _ = fs::remove_file(&urls_file);
    };
    let mut kept = file_len(&partial);
    if kept > limit {
        discard();
        kept = 0;
    }
    let mut urls = offline.urls();
    // Kept bytes go on from the address that they came from.
    if kept > 0
        && let Ok(url) = fs::read_to_string(&urls_file)
    {
        urls.retain(|u| *u != url);
        urls.insert(0, url);
    }
    let mut answered = false;
    let mut unreachable = false;
    for (index, url) in urls.into_iter().enumerate() {
        if index > 0 {
            kept = 0;
        }
        let answer = loop {
            // The file comes only from the host of its address and its storage hosts
            // (`docs/security.md`).
            let mut request =
                Request::get(url.clone()).redirects_within(crate::downloads::storage_hosts(&url));
            if kept > 0 {
                // Not UI text: a header of HTTP.
                request = request.header("Range", &format!("bytes={kept}-"));
            }
            let download = http.download(&request);
            // A stop that came while the request ran: no file opens, so the kept bytes stay.
            if job.stop.load(Ordering::SeqCst) {
                return Ok(End::Stopped);
            }
            let Ok(download) = download else {
                unreachable = true;
                break Answer::Next;
            };
            // The kept bytes go on only with a 206 that starts at their end. A 416 that
            // gives their length as the length of the file says that they are the whole
            // file: a build that a fault stopped kept them. Another answer to the range
            // request (a 416, a 206 of other bytes) starts again from the first byte
            // (`docs/security.md`).
            if kept > 0 {
                match crate::downloads::resume(&download, kept) {
                    Resume::Complete => break Answer::Complete,
                    Resume::Again => {
                        kept = 0;
                        continue;
                    }
                    Resume::GoesOn | Resume::Other => {}
                }
            }
            break Answer::Body(download);
        };
        let download = match answer {
            Answer::Body(download) => download,
            Answer::Complete => {
                answered = true;
                break;
            }
            Answer::Next => continue,
        };
        let mut file = match download.status {
            404 | 410 => continue,
            206 if kept > 0 => OpenOptions::new().append(true).open(&partial),
            200..=299 => {
                kept = 0;
                File::create(&partial)
            }
            status => {
                log::warn!("a download of a dictionary: the server answered {status}");
                return Err(stopped(text!("core-download-server-answered")));
            }
        }
        .map_err(not_written(&partial))?;
        let _ = fs::write(&urls_file, &url);
        answered = true;
        let total = download.length.map(|length| length.saturating_add(kept));
        if total.is_some_and(|total| total > limit) {
            drop(file);
            discard();
            return Err(too_large());
        }
        {
            let mut progress = job.progress.lock();
            progress.phase = Phase::Downloading { done: kept, total };
            progress.started = Instant::now();
            progress.from = kept;
        }
        let mut body = download.body;
        let mut buffer = vec![0u8; 1 << 16];
        let mut done = kept;
        // Whole pieces for each write: the number of writes depends on the size of the file
        // only (`crate::downloads::Pending`).
        let mut pending = crate::downloads::Pending::new(crate::downloads::WRITE_PIECE);
        loop {
            let read = body.read(&mut buffer);
            if job.stop.load(Ordering::SeqCst) {
                pending.flush(&mut file).map_err(not_written(&partial))?;
                return Ok(End::Stopped);
            }
            let n = match read {
                Ok(0) => break,
                Ok(n) => n,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    pending.flush(&mut file).map_err(not_written(&partial))?;
                    return Err(stopped(text!("core-download-lost")));
                }
            };
            if done.saturating_add(n as u64) > limit {
                drop(file);
                discard();
                return Err(too_large());
            }
            pending
                .add(&buffer[..n], &mut file)
                .map_err(not_written(&partial))?;
            done += n as u64;
            if let Phase::Downloading { done: shown, .. } = &mut job.progress.lock().phase {
                *shown = done;
            }
        }
        pending.flush(&mut file).map_err(not_written(&partial))?;
        file.sync_all().map_err(not_written(&partial))?;
        if total.is_some_and(|total| done < total) {
            return Err(stopped(text!("core-download-lost")));
        }
        break;
    }
    if !answered && unreachable {
        return Err(stopped(text!("core-download-unreachable")));
    }
    if !answered {
        return Err(text!("core-dictionary-gone").to_owned());
    }

    let total = file_len(&partial);
    job.progress.lock().phase = Phase::Finishing { done: 0, total };
    let file = File::open(&partial).map_err(not_read(&partial))?;
    let mut counted = Counted {
        inner: io::BufReader::with_capacity(1 << 20, file),
        job,
        done: 0,
    };
    let built = offline.install(&mut counted);
    if job.stop.load(Ordering::SeqCst) {
        return Ok(End::Stopped);
    }
    drop(counted);
    let built = built.map_err(|message| build_error(message, folder));
    // A fault of the computer (a full disk) says nothing of the bytes of the file: the file
    // stays, and the next download builds the index from it without a new download. A
    // build that the file failed deletes it: its bytes are of no use.
    if !built
        .as_ref()
        .is_err_and(|message| ryn_api::fault::is_file_fault(message))
    {
        remove_download_files(offline);
    }
    built.map(|()| End::Done)
}

/// Deletes the file of a download and the file of its address, and syncs their folder, so
/// that a power loss does not bring them back. A download that ended with the index in
/// place needs them no more. An error leaves them: the next download of a ready dictionary
/// deletes them (`start_dictionary_download`).
fn remove_download_files(offline: &dyn Offline) {
    let partial = offline.partial_path();
    for path in [url_file(&partial), partial] {
        if fs::symlink_metadata(&path).is_ok() {
            let _ = ryn_api::fs_temp::remove(&path);
        }
    }
}

/// The error of a removal of the dictionary `name` that failed: the message of the fault
/// of the computer at `folder` (the folder of the dictionary), else a message of its own. The
/// words of the system go to the log (`docs/ui/text.md`, "Messages of failure").
fn not_removed(name: &str, folder: &Path, error: &io::Error) -> ApiError {
    match Fault::of_io(folder, error) {
        Some(fault) => fault.error(),
        None => {
            log::warn!("the removal of a dictionary: {}: {error}", folder.display());
            ApiError::other(text!("core-dictionary-not-removed", name = name))
        }
    }
}

impl dyn WordsHost + '_ {
    fn offline_dictionary(&self, name: &str) -> ApiResult<Arc<dyn Dictionary>> {
        let dictionary = self
            .dictionaries()
            .get(name)
            .ok_or_else(|| not_found(name))?;
        if dictionary.offline().is_none() {
            return Err(not_downloaded(name));
        }
        Ok(dictionary)
    }

    /// The dictionaries of this Mac in the order of the lookup, with their state.
    pub fn dictionary_list(&self) -> ApiResult<Vec<DictionaryInfo>> {
        let jobs = self.words_fields().downloads.0.lock();
        let mut list = Vec::new();
        for dictionary in self.ordered_dictionaries().all() {
            let offline = dictionary.offline();
            if offline.is_none() && !dictionary.available() {
                continue;
            }
            let state = match jobs.get(dictionary.name()) {
                Some(job) => job.progress.lock().state(),
                None if dictionary.available() => DictionaryState::Ready,
                None => DictionaryState::NotDownloaded,
            };
            list.push(DictionaryInfo {
                name: dictionary.name().to_owned(),
                state,
                downloadable: offline.is_some(),
                download_size: offline.map(|o| o.download_size()),
                disk_size: offline.map(|o| o.disk_size()),
                kept: offline.map_or(0, |o| file_len(&o.partial_path())),
                installed_at: offline.and_then(|o| o.installed_at()).and_then(timestamp),
                language: dictionary.language(),
                attribution: dictionary.attribution(),
            });
        }
        Ok(list)
    }

    pub fn set_order_of_dictionaries(&self, names: &[String]) -> ApiResult<()> {
        let all = self.dictionaries().in_order(names).all();
        config::Settings::update(self.paths(), |settings| {
            settings.dictionary_order = all.iter().map(|d| d.name().to_owned()).collect();
            Ok(())
        })
    }

    pub fn start_dictionary_download(&self, name: &str) -> ApiResult<()> {
        let dictionary = self.offline_dictionary(name)?;
        if dictionary.available() {
            // A kill, a power loss, or a fault of the disk after the index was in place can
            // leave the file of the download. It serves no more: it goes now.
            if let Some(offline) = dictionary.offline() {
                remove_download_files(offline);
            }
            return Ok(());
        }
        let mut jobs = self.words_fields().downloads.0.lock();
        if let Some(job) = jobs.get(name)
            && !matches!(job.progress.lock().phase, Phase::Failed(_))
        {
            return Ok(());
        }
        let job = Job {
            stop: Arc::new(AtomicBool::new(false)),
            progress: Arc::new(Mutex::new(Progress {
                phase: Phase::Downloading {
                    done: 0,
                    total: None,
                },
                started: Instant::now(),
                from: 0,
            })),
        };
        if let Some(offline) = dictionary.offline() {
            let kept = file_len(&offline.partial_path());
            job.progress.lock().phase = Phase::Downloading {
                done: kept,
                total: None,
            };
        }
        jobs.insert(name.to_owned(), job.clone());
        drop(jobs);
        let http = self.http();
        let jobs = self.words_fields().downloads.0.clone();
        let name = name.to_owned();
        std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name(format!("download {name}"))
            .spawn(move || {
                let offline = dictionary
                    .offline()
                    .expect("offline_dictionary gave this dictionary, so it has offline data");
                let result = run(http.as_ref(), offline, &job);
                let mut jobs = jobs.lock();
                // A stopped or removed download is no longer in the list.
                if !jobs.get(&name).is_some_and(|j| j.is(&job)) {
                    return;
                }
                match result {
                    Ok(End::Done) | Ok(End::Stopped) => {
                        jobs.remove(&name);
                    }
                    Err(message) => job.progress.lock().phase = Phase::Failed(message),
                }
            })
            .map_err(|e| {
                log::warn!("the thread of a download did not start: {e}");
                ApiError::other(text!("core-download-cannot-start"))
            })?;
        Ok(())
    }

    pub fn stop_dictionary(&self, name: &str) -> ApiResult<()> {
        if let Some(job) = self.words_fields().downloads.0.lock().remove(name) {
            job.stop.store(true, Ordering::SeqCst);
        }
        Ok(())
    }

    pub fn remove_dictionary_data(&self, name: &str) -> ApiResult<()> {
        let dictionary = self.offline_dictionary(name)?;
        self.stop_dictionary(name)?;
        let offline = dictionary.offline().ok_or_else(|| not_downloaded(name))?;
        let partial = offline.partial_path();
        let folder = partial.parent().unwrap_or(partial.as_path());
        // A download of another copy of the app ends first: a folder with an open file does
        // not rename on Windows.
        let _hold =
            crate::downloads::hold_for_removal(&lock_file(&partial)).map_err(ApiError::other)?;
        offline
            .remove()
            .map_err(|e| not_removed(name, folder, &e))?;
        // A dictionary whose download file is outside the folder that it removed.
        remove_download_files(offline);
        Ok(())
    }
}

#[cfg(test)]
#[path = "dictionaries_download_size_limit_tests.rs"]
mod dictionaries_download_size_limit_tests;

#[cfg(test)]
#[path = "dictionaries_download_stops_past_its_size_tests.rs"]
mod dictionaries_download_stops_past_its_size_tests;

#[cfg(test)]
#[path = "dictionaries_download_resume_tests.rs"]
mod dictionaries_download_resume_tests;

#[cfg(test)]
#[path = "dictionaries_faults_tests.rs"]
mod dictionaries_faults_tests;

#[cfg(test)]
#[path = "dictionaries_removal_and_leftovers_tests.rs"]
mod dictionaries_removal_and_leftovers_tests;

#[cfg(test)]
#[path = "dictionaries_two_copies_tests.rs"]
mod dictionaries_two_copies_tests;
