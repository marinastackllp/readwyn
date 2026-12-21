//! Where the audio of a sentence is kept: the audio cache of this computer, with a size
//! limit, and the folder of an audiobook, without one (`docs/storage.md`, "Voices").
//!
//! A file is the Ogg Opus file of one sentence ([`crate::audio::encode`]), named by its
//! key ([`crate::text::audio_key`]): `<first two hex digits>/<key>.opus`.
//!
//! The cache keeps the files that were used last: when it passes its limit, it deletes
//! the files that were read or written longest ago until it is at 90 % of the limit.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use parking_lot::Mutex;

/// The size limit of the audio cache: about 35 hours of speech.
pub const CACHE_LIMIT: u64 = 500 * 1024 * 1024;

/// A place that holds the audio of sentences by key.
pub trait Store: Send + Sync {
    fn get(&self, key: &str) -> Option<Vec<u8>>;
}

fn file_of(dir: &Path, key: &str) -> PathBuf {
    let fan = key.get(..2).unwrap_or("00");
    dir.join(fan).join(format!("{key}.opus"))
}

/// Writes `bytes` to `path` in one step (`ryn_api::fs_temp::replace`), so a reader never
/// sees half a file. The folder must exist.
fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    ryn_api::fs_temp::replace(path, bytes)
}

/// Every `.opus` file under `dir`, with its size and its time of last use.
fn files(dir: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let mut out = Vec::new();
    let Ok(fans) = fs::read_dir(dir) else {
        return out;
    };
    for fan in fans.flatten() {
        let Ok(entries) = fs::read_dir(fan.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "opus")
                && let Ok(meta) = entry.metadata()
            {
                let time = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                out.push((path, meta.len(), time));
            }
        }
    }
    out
}

/// The size of the `.opus` files under `dir`.
pub fn folder_size(dir: &Path) -> u64 {
    files(dir).iter().map(|f| f.1).sum()
}

/// The audio cache.
pub struct AudioCache {
    dir: PathBuf,
    limit: u64,
    /// The size of the files, once it is known.
    size: Mutex<Option<u64>>,
}

impl AudioCache {
    pub fn new(dir: PathBuf, limit: u64) -> AudioCache {
        AudioCache {
            dir,
            limit,
            size: Mutex::new(None),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The size of the files of the cache.
    pub fn size(&self) -> u64 {
        let mut size = self.size.lock();
        *size.get_or_insert_with(|| folder_size(&self.dir))
    }

    /// Keeps `bytes` as the audio of `key`, then deletes the oldest files if the cache
    /// passes its limit.
    pub fn put(&self, key: &str, bytes: &[u8]) -> io::Result<()> {
        let path = file_of(&self.dir, key);
        let old = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        // The voice cache makes its folders: it is a cache.
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        write_whole(&path, bytes)?;
        let total = {
            let mut size = self.size.lock();
            let total = size
                .get_or_insert_with(|| folder_size(&self.dir).saturating_sub(bytes.len() as u64))
                .saturating_sub(old)
                + bytes.len() as u64;
            *size = Some(total);
            total
        };
        if total > self.limit {
            self.trim();
        }
        Ok(())
    }

    /// Deletes the files used longest ago until the cache is at 90 % of its limit.
    pub fn trim(&self) {
        let mut list = files(&self.dir);
        list.sort_by_key(|f| f.2);
        let mut total: u64 = list.iter().map(|f| f.1).sum();
        let target = self.limit / 10 * 9;
        for (path, len, _) in list {
            if total <= target {
                break;
            }
            if fs::remove_file(&path).is_ok() {
                total = total.saturating_sub(len);
            }
        }
        *self.size.lock() = Some(total);
    }

    /// Deletes every file of the cache.
    pub fn clear(&self) {
        for (path, _, _) in files(&self.dir) {
            let _ = fs::remove_file(path);
        }
        *self.size.lock() = Some(0);
    }
}

impl Store for AudioCache {
    /// The audio of `key`. A read counts as a use: the file stays longer.
    fn get(&self, key: &str) -> Option<Vec<u8>> {
        let path = file_of(&self.dir, key);
        let bytes = fs::read(&path).ok()?;
        if let Ok(file) = fs::File::options().append(true).open(&path) {
            let _ = file.set_modified(SystemTime::now());
        }
        Some(bytes)
    }
}

/// The folder of an audiobook: every sentence of one book in one voice, without a size
/// limit.
pub struct Folder {
    dir: PathBuf,
}

impl Folder {
    pub fn new(dir: PathBuf) -> Folder {
        Folder { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn has(&self, key: &str) -> bool {
        file_of(&self.dir, key).is_file()
    }

    pub fn put(&self, key: &str, bytes: &[u8]) -> io::Result<()> {
        let path = file_of(&self.dir, key);
        // The folder of the audiobook and its fan folder, never a folder above them that
        // went away (`ryn_api::fs_temp::make_folders`).
        if let Some(fan) = path.parent() {
            ryn_api::fs_temp::make_folders(fan, 2)?;
        }
        write_whole(&path, bytes)
    }

    pub fn size(&self) -> u64 {
        folder_size(&self.dir)
    }
}

impl Store for Folder {
    fn get(&self, key: &str) -> Option<Vec<u8>> {
        fs::read(file_of(&self.dir, key)).ok()
    }
}

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;
