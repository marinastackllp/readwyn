//! The check of the files of the libraries with the code of `ryn-store`, without the core:
//! each line of each log segment is whole with its CRC-32, and each blob has the hash of its
//! name. This check does not trust the program that wrote the files.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ryn_store::blob::BlobStore;
use ryn_store::log::read_segment;

use crate::journey::Result;

/// What the check read, for the record.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FilesReport {
    pub libraries: usize,
    pub segments: usize,
    pub records: usize,
    pub blobs: usize,
    /// Each fault: a file and what is wrong with it.
    pub faults: Vec<String>,
}

/// The data folders of the libraries of `libraries.json` in the app folder `app`.
pub fn library_folders(app: &Path) -> Result<Vec<PathBuf>> {
    let path = app.join("libraries.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let libraries = json["libraries"]
        .as_array()
        .ok_or_else(|| format!("{}: no list of libraries", path.display()))?;
    libraries
        .iter()
        .map(|library| {
            library["data_folder"]
                .as_str()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{}: a library without its folder", path.display()))
        })
        .collect()
}

/// Checks the files of each library of the app folder `app`.
pub fn check(app: &Path) -> Result<FilesReport> {
    let mut report = FilesReport::default();
    for folder in library_folders(app)? {
        report.libraries += 1;
        check_library(&folder, &mut report);
    }
    Ok(report)
}

/// Checks the log and the blobs of one library folder.
pub fn check_library(folder: &Path, report: &mut FilesReport) {
    for path in entries(&folder.join("log"), "jsonl", report) {
        match read_segment(&path) {
            Ok(segment) => {
                report.segments += 1;
                report.records += segment.records.len();
                if segment.discarded_partial {
                    report
                        .faults
                        .push(format!("{}: a partial last line", path.display()));
                }
                if !segment.unread.is_empty() {
                    report.faults.push(format!(
                        "{}: {} lines that this build cannot read",
                        path.display(),
                        segment.unread.len()
                    ));
                }
            }
            Err(e) => report.faults.push(format!("{}: {e}", path.display())),
        }
    }
    let store = BlobStore::new(folder.join("blobs"));
    for path in entries(&folder.join("blobs"), "", report) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let Some((hash, extension)) = name.split_once('.') else {
            report
                .faults
                .push(format!("{}: no blob name", path.display()));
            continue;
        };
        report.blobs += 1;
        match store.hash_file(&path, extension) {
            Ok(blob) if blob.hash == hash => {}
            Ok(blob) => report.faults.push(format!(
                "{}: the content has the hash {}",
                path.display(),
                blob.hash
            )),
            Err(e) => report.faults.push(format!("{}: {e}", path.display())),
        }
    }
}

/// Each queue of changes for another computer in the folder `offline` (`Offline` of the app
/// folder: `<server>/queue.jsonl`, `crates/ryn-client/src/offline.rs`), with its count of
/// lines that are not empty. A missing folder has none.
pub fn queues(offline: &Path) -> Result<Vec<(PathBuf, usize)>> {
    let Ok(list) = std::fs::read_dir(offline) else {
        return Ok(Vec::new());
    };
    let mut queues = Vec::new();
    for entry in list.flatten() {
        let queue = entry.path().join("queue.jsonl");
        match std::fs::read_to_string(&queue) {
            Ok(text) => {
                let lines = text.lines().filter(|l| !l.trim().is_empty()).count();
                queues.push((queue, lines));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{}: {e}", queue.display())),
        }
    }
    queues.sort();
    Ok(queues)
}

/// The length and the time of change of a file.
type Stamp = (PathBuf, u64, Option<SystemTime>);

/// The folders under `roots` and the stamp of each file in them, in the order of their
/// paths: two stamps differ after a write. A missing root gives none.
fn walk(roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<Stamp>) {
    let mut folders = roots.to_vec();
    let mut seen = Vec::new();
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        let Ok(list) = std::fs::read_dir(&folder) else {
            continue;
        };
        seen.push(folder);
        for entry in list.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_dir() {
                folders.push(entry.path());
            } else {
                found.push((entry.path(), meta.len(), meta.modified().ok()));
            }
        }
    }
    seen.sort();
    found.sort();
    (seen, found)
}

/// The changes of the files of the libraries of an app folder after `Watch::start`. The
/// kernel keeps each event (inotify on Linux, kqueue on macOS), so a file that the app makes
/// and removes between two looks still counts: a write that a full disk stops leaves no
/// file. A change of the stamps counts too, also on a system without the events.
pub struct Watch {
    roots: Roots,
    before: Vec<Stamp>,
    events: Option<events::Events>,
}

impl Watch {
    /// Starts to watch the files of the libraries of `app`. No library yet: no file.
    pub fn start(app: &Path) -> Watch {
        Watch::of(Roots::Libraries(app.to_path_buf()))
    }

    /// Starts to watch the files under `folder`, for example the folder `Offline` of the
    /// app folder.
    pub fn folder(folder: &Path) -> Watch {
        Watch::of(Roots::Folder(folder.to_path_buf()))
    }

    fn of(roots: Roots) -> Watch {
        let (folders, before) = walk(&roots.list());
        let files: Vec<PathBuf> = before.iter().map(|(path, _, _)| path.clone()).collect();
        Watch {
            events: events::Events::open(&folders, &files),
            roots,
            before,
        }
    }

    /// The first change since the start: the file, or the folder whose list changed. `None`
    /// if nothing changed.
    pub fn changed(&mut self) -> Option<PathBuf> {
        if let Some(path) = self.events.as_mut().and_then(events::Events::next) {
            return Some(path);
        }
        let (_, now) = walk(&self.roots.list());
        if now == self.before {
            return None;
        }
        let changed = now.iter().find(|entry| !self.before.contains(entry));
        let root = match &self.roots {
            Roots::Libraries(app) | Roots::Folder(app) => app.clone(),
        };
        Some(changed.map_or(root, |(path, _, _)| path.clone()))
    }
}

/// What a [`Watch`] watches.
enum Roots {
    /// The folders of the libraries of an app folder, read again at each look: a library
    /// that the step makes counts too.
    Libraries(PathBuf),
    /// One folder.
    Folder(PathBuf),
}

impl Roots {
    fn list(&self) -> Vec<PathBuf> {
        match self {
            Roots::Libraries(app) => library_folders(app).unwrap_or_default(),
            Roots::Folder(folder) => vec![folder.clone()],
        }
    }
}

/// The events of inotify: one watch on each folder, for each entry that comes, changes, or
/// goes.
#[cfg(target_os = "linux")]
mod events {
    use std::collections::HashMap;
    use std::ffi::{CString, OsStr};
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};

    pub struct Events {
        fd: OwnedFd,
        folders: HashMap<i32, PathBuf>,
    }

    impl Events {
        pub fn open(folders: &[PathBuf], _files: &[PathBuf]) -> Option<Events> {
            // SAFETY: inotify_init1 takes flags only, and gives a new descriptor or -1.
            let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
            if fd < 0 {
                return None;
            }
            // SAFETY: fd is a new descriptor that nothing else owns.
            let fd = unsafe { OwnedFd::from_raw_fd(fd) };
            let mask = libc::IN_CREATE
                | libc::IN_MODIFY
                | libc::IN_CLOSE_WRITE
                | libc::IN_DELETE
                | libc::IN_MOVED_FROM
                | libc::IN_MOVED_TO;
            let mut watched = HashMap::new();
            for folder in folders {
                let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
                // SAFETY: fd is open, and path is a string that ends with NUL.
                let wd = unsafe { libc::inotify_add_watch(fd.as_raw_fd(), path.as_ptr(), mask) };
                if wd >= 0 {
                    watched.insert(wd, folder.clone());
                }
            }
            Some(Events {
                fd,
                folders: watched,
            })
        }

        /// The path of the first waiting event, without a wait.
        pub fn next(&mut self) -> Option<PathBuf> {
            // u64 words align the buffer for the header of an event.
            let mut buffer = [0u64; 512];
            let size = std::mem::size_of_val(&buffer);
            // SAFETY: the buffer has `size` bytes, and fd does not block.
            let read = unsafe { libc::read(self.fd.as_raw_fd(), buffer.as_mut_ptr().cast(), size) };
            let read = usize::try_from(read).ok()?;
            let bytes: Vec<u8> = buffer.iter().flat_map(|word| word.to_ne_bytes()).collect();
            first(&bytes[..read], &self.folders)
        }
    }

    /// The path of the first event of `bytes`: the folder of its watch, and its name.
    fn first(bytes: &[u8], folders: &HashMap<i32, PathBuf>) -> Option<PathBuf> {
        let header = std::mem::size_of::<libc::inotify_event>();
        if bytes.len() < header {
            return None;
        }
        // SAFETY: bytes holds at least one header, and the read is unaligned.
        let event: libc::inotify_event = unsafe { std::ptr::read_unaligned(bytes.as_ptr().cast()) };
        let end = (header + event.len as usize).min(bytes.len());
        let name = bytes[header..end].split(|byte| *byte == 0).next()?;
        // A full queue (IN_Q_OVERFLOW) has no watch: something changed.
        let folder = folders
            .get(&event.wd)
            .map_or(Path::new("/"), PathBuf::as_path);
        Some(folder.join(OsStr::from_bytes(name)))
    }
}

/// The events of kqueue: one watch on each folder for each entry that comes or goes, and one
/// on each file for each write. kqueue names no entry of a folder, so the list of each folder
/// at the open gives the entry that came or went, as inotify names it on Linux.
#[cfg(target_os = "macos")]
mod events {
    use std::collections::HashMap;
    use std::ffi::CString;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};

    pub struct Events {
        queue: OwnedFd,
        watched: HashMap<usize, (OwnedFd, PathBuf)>,
        /// The entries of each watched folder at the open.
        lists: HashMap<PathBuf, Vec<PathBuf>>,
    }

    impl Events {
        pub fn open(folders: &[PathBuf], files: &[PathBuf]) -> Option<Events> {
            // SAFETY: kqueue takes no argument, and gives a new descriptor or -1.
            let queue = unsafe { libc::kqueue() };
            if queue < 0 {
                return None;
            }
            // SAFETY: queue is a new descriptor that nothing else owns.
            let queue = unsafe { OwnedFd::from_raw_fd(queue) };
            let mut watched = HashMap::new();
            for path in folders.iter().chain(files) {
                let name = CString::new(path.as_os_str().as_bytes()).ok()?;
                // SAFETY: name is a string that ends with NUL.
                let fd = unsafe { libc::open(name.as_ptr(), libc::O_EVTONLY | libc::O_CLOEXEC) };
                if fd < 0 {
                    continue;
                }
                // SAFETY: fd is a new descriptor that nothing else owns.
                let fd = unsafe { OwnedFd::from_raw_fd(fd) };
                let change = libc::kevent {
                    ident: fd.as_raw_fd() as usize,
                    filter: libc::EVFILT_VNODE,
                    flags: libc::EV_ADD | libc::EV_CLEAR,
                    fflags: libc::NOTE_WRITE
                        | libc::NOTE_EXTEND
                        | libc::NOTE_DELETE
                        | libc::NOTE_RENAME,
                    data: 0,
                    udata: std::ptr::null_mut(),
                };
                // SAFETY: one change, no event out, and the queue and fd are open.
                let added = unsafe {
                    libc::kevent(
                        queue.as_raw_fd(),
                        &change,
                        1,
                        std::ptr::null_mut(),
                        0,
                        std::ptr::null(),
                    )
                };
                if added == 0 {
                    watched.insert(change.ident, (fd, path.clone()));
                }
            }
            let lists = folders
                .iter()
                .map(|folder| (folder.clone(), entries(folder)))
                .collect();
            Some(Events {
                queue,
                watched,
                lists,
            })
        }

        /// The path of the first waiting event, without a wait.
        pub fn next(&mut self) -> Option<PathBuf> {
            // SAFETY: kevent is plain data; zero is a valid value of each field.
            let mut event: libc::kevent = unsafe { std::mem::zeroed() };
            let now = libc::timespec {
                tv_sec: 0,
                tv_nsec: 0,
            };
            // SAFETY: no change in, room for one event out, and a zero wait.
            let count = unsafe {
                libc::kevent(
                    self.queue.as_raw_fd(),
                    std::ptr::null(),
                    0,
                    &mut event,
                    1,
                    &now,
                )
            };
            if count < 1 {
                return None;
            }
            // A copy: the struct is packed on some targets.
            let ident = event.ident;
            let path = &self.watched.get(&ident)?.1;
            Some(match self.lists.get(path) {
                Some(before) => entry_that_changed(path, before),
                None => path.clone(),
            })
        }
    }

    /// The entries of `folder`, in the order of their paths.
    fn entries(folder: &Path) -> Vec<PathBuf> {
        let mut list: Vec<PathBuf> = std::fs::read_dir(folder)
            .map(|list| list.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default();
        list.sort();
        list
    }

    /// The first entry of `folder` that came since `before`, else the first that went, else
    /// the folder (an entry that came and went).
    fn entry_that_changed(folder: &Path, before: &[PathBuf]) -> PathBuf {
        let now = entries(folder);
        now.iter()
            .find(|path| !before.contains(path))
            .or_else(|| before.iter().find(|path| !now.contains(path)))
            .map_or_else(|| folder.to_path_buf(), PathBuf::clone)
    }
}

/// No events on another system: the stamps alone.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod events {
    use std::path::PathBuf;

    pub struct Events;

    impl Events {
        pub fn open(_folders: &[PathBuf], _files: &[PathBuf]) -> Option<Events> {
            None
        }

        pub fn next(&mut self) -> Option<PathBuf> {
            None
        }
    }
}

/// The regular files of `folder` with the extension `extension` (any for an empty one), in
/// the order of their names. A missing folder has none.
fn entries(folder: &Path, extension: &str, report: &mut FilesReport) -> Vec<PathBuf> {
    let Ok(list) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in list {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                let wanted =
                    extension.is_empty() || path.extension().is_some_and(|e| e == extension);
                if wanted && path.is_file() {
                    paths.push(path);
                }
            }
            Err(e) => report.faults.push(format!("{}: {e}", folder.display())),
        }
    }
    paths.sort();
    paths
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
