//! The folder of the downloads: the file of the queue, its lock, and the books that are not in
//! their library yet.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use ryn_api::fault::io_error;
use ryn_api::{ApiError, ApiResult, FileHash, Timestamp};
use ryn_host::config::Paths;
use ryn_host::downloads::{file_len, part_of};

use super::saved::{Change, Saved, SavedBook};

/// More than ten thousand books with the longest titles.
const MAX_WHOLE_BYTES: u64 = 32 * 1024 * 1024;
/// The file is written again before it is twice as long, and one line is shorter than the whole.
const MAX_FILE_BYTES: u64 = 3 * MAX_WHOLE_BYTES;
/// A small file is not worth the write.
const MIN_AGAIN_BYTES: u64 = 64 * 1024;
/// With `.epub.part`, the path stays short enough for Windows.
const MAX_FILE_NAME_BYTES: usize = 80;

#[derive(Debug, Clone)]
pub(crate) struct QueueFolder(PathBuf);

impl QueueFolder {
    pub(crate) fn of(paths: &Paths) -> QueueFolder {
        QueueFolder(paths.book_downloads_folder())
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    fn queue(&self) -> PathBuf {
        self.0.join("queue.jsonl")
    }

    /// `false` also if the system does not tell: a later "Download" gets the error.
    pub(crate) fn has_queue(&self) -> bool {
        self.queue().exists()
    }

    /// From the folder of the downloads. The library shows the name of the file to the user.
    pub(crate) fn book(&self, book: &SavedBook) -> String {
        let title = ryn_parse::cut::cut_text(&book.title, MAX_FILE_NAME_BYTES);
        let name = ryn_device::files::sanitize_component(&title);
        format!("{}/{name}.epub", book.epub.sha256.as_str())
    }

    /// The bytes of the book that are on this computer.
    pub(crate) fn arrived(&self, book: &SavedBook) -> u64 {
        let path = self.0.join(self.book(book));
        let whole = file_len(&path);
        let arrived = if whole > 0 {
            whole
        } else {
            file_len(&part_of(&path))
        };
        arrived.min(book.epub.size)
    }

    pub(crate) fn remove_files(&self, file: &FileHash) {
        let folder = self.0.join(file.as_str());
        if let Err(e) = ryn_api::fs_retry::remove_dir_all(&folder)
            && e.kind() != io::ErrorKind::NotFound
        {
            log::warn!("a downloaded book stays: {}: {e}", folder.display());
        }
    }

    pub(crate) fn remove_files_except(&self, kept: &HashSet<&FileHash>) {
        ryn_api::fs_temp::sweep(&self.0);
        let entries = fs::read_dir(&self.0).into_iter().flatten().flatten();
        for entry in entries {
            let file = entry.file_name().to_str().and_then(FileHash::new);
            if let Some(file) = file.filter(|file| !kept.contains(file)) {
                self.remove_files(&file);
            }
        }
    }
}

/// The open file of the queue. While it lives, no other process has the queue.
pub(crate) struct QueueFile {
    path: PathBuf,
    /// The length after the last write of the whole queue.
    whole: u64,
    appended: u64,
    /// The next change writes the whole queue: a line did not reach the file, or there is no file.
    /// The name of a new file is safe only after a sync of the folder.
    behind: bool,
    _lock: File,
}

pub(crate) enum Opened {
    Queue(QueueFile, Saved),
    /// Another process has the queue.
    Busy,
}

impl QueueFile {
    /// The folder exists.
    pub(crate) fn open(folder: &QueueFolder) -> ApiResult<Opened> {
        let lock_path = folder.path().join("queue.lock");
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|e| io_error(&lock_path, &e))?;
        match lock.try_lock() {
            // A file system without locks: one process with the queue is the normal case.
            Ok(()) | Err(fs::TryLockError::Error(_)) => {}
            Err(fs::TryLockError::WouldBlock) => return Ok(Opened::Busy),
        }
        let mut file = QueueFile {
            path: folder.queue(),
            whole: 0,
            appended: 0,
            behind: true,
            _lock: lock,
        };
        let saved = file.read()?;
        Ok(Opened::Queue(file, saved))
    }

    fn read(&mut self) -> ApiResult<Saved> {
        let bytes = match read_file(&self.path) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Ok(Saved::default()),
            // The file stays, and nothing replaces it: a later read can work.
            Err(e) => return Err(io_error(&self.path, &e)),
        };
        let (saved, damaged) = replay(&bytes);
        if damaged {
            log::warn!("the queue of the book downloads has damaged lines");
            ryn_host::config::set_aside(&self.path, &bytes, "damaged", Timestamp::now())?;
        }
        self.appended = bytes.len() as u64;
        // Damaged lines must not stay before the next ones.
        self.behind = damaged || !bytes.ends_with(b"\n");
        Ok(saved)
    }

    /// `before` is the state without `change`.
    pub(crate) fn write(&mut self, change: &Change, before: &Saved) -> ApiResult<()> {
        let line = line_of(change)?;
        let written = if self.behind || self.appended > self.whole.max(MIN_AGAIN_BYTES) {
            self.write_whole(before, line)
        } else {
            let length = line.len() as u64;
            ryn_api::fs_temp::append_lines(&self.path, line)
                .map(|()| self.appended = self.appended.saturating_add(length))
                .map_err(|e| io_error(&self.path, &e))
        };
        self.behind = written.is_err();
        written
    }

    fn write_whole(&mut self, before: &Saved, change: Vec<u8>) -> ApiResult<()> {
        let mut lines = line_of(&Change::Whole(before.clone()))?;
        let whole = lines.len() as u64;
        lines.extend(change);
        ryn_host::config::replace_file(&self.path, &lines)?;
        self.whole = whole;
        self.appended = lines.len() as u64 - whole;
        Ok(())
    }

    /// A full disk refuses a new file, but it can remove this one.
    pub(crate) fn remove(&mut self) -> ApiResult<()> {
        self.behind = true;
        self.whole = 0;
        self.appended = 0;
        match ryn_api::fs_temp::remove(&self.path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(io_error(&self.path, &e)),
            _ => Ok(()),
        }
    }
}

fn line_of(change: &Change) -> ApiResult<Vec<u8>> {
    let mut line =
        serde_json::to_vec(change).map_err(|error| ApiError::other(error.to_string()))?;
    line.push(b'\n');
    if line.len() as u64 > MAX_WHOLE_BYTES {
        // Not UI text: an error for developers: the next start could not read the queue.
        return Err(ApiError::invalid("the queue of the book downloads is full"));
    }
    Ok(line)
}

fn read_file(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let file = match ryn_api::fs_open::read_no_wait(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(io::Error::from(io::ErrorKind::FileTooLarge));
    }
    Ok(Some(bytes))
}

/// `true`: a line is damaged. The other lines count. The last line can be a write that the end of
/// the process cut off, and that is no damage. After a damaged line, a number can be the one of
/// another book: such a line does not count, and the worst result is a book that comes again.
fn replay(bytes: &[u8]) -> (Saved, bool) {
    let mut saved = Saved::default();
    let mut damaged = false;
    let mut numbers = true;
    for line in bytes.split_inclusive(|byte| *byte == b'\n') {
        if line.trim_ascii().is_empty() {
            continue;
        }
        let change = serde_json::from_slice::<Change>(line)
            .ok()
            .filter(Change::is_valid);
        match change {
            Some(change) => {
                numbers |= matches!(change, Change::Whole(_));
                if numbers || !change.has_numbers() {
                    saved.apply(change);
                }
            }
            None => {
                numbers = false;
                damaged |= line.ends_with(b"\n");
            }
        }
    }
    (saved, damaged)
}

#[cfg(test)]
#[path = "file_tests.rs"]
mod tests;
