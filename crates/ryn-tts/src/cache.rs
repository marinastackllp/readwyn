use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use parking_lot::Mutex;

pub const CACHE_LIMIT: u64 = 500 * 1024 * 1024;

pub trait Store: Send + Sync {
    fn get(&self, key: &str) -> Option<Vec<u8>>;
}

fn file_of(dir: &Path, key: &str) -> PathBuf {
    let fan = key.get(..2).unwrap_or("00");
    dir.join(fan).join(format!("{key}.opus"))
}

fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    ryn_api::fs_temp::replace(path, bytes)
}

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

pub fn folder_size(dir: &Path) -> u64 {
    files(dir).iter().map(|f| f.1).sum()
}

pub struct AudioCache {
    dir: PathBuf,
    limit: u64,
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

    pub fn size(&self) -> u64 {
        let mut size = self.size.lock();
        *size.get_or_insert_with(|| folder_size(&self.dir))
    }

    pub fn put(&self, key: &str, bytes: &[u8]) -> io::Result<()> {
        let path = file_of(&self.dir, key);
        let old = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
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

    pub fn clear(&self) {
        for (path, _, _) in files(&self.dir) {
            let _ = fs::remove_file(path);
        }
        *self.size.lock() = Some(0);
    }
}

impl Store for AudioCache {
    fn get(&self, key: &str) -> Option<Vec<u8>> {
        let path = file_of(&self.dir, key);
        let bytes = fs::read(&path).ok()?;
        if let Ok(file) = fs::File::options().append(true).open(&path) {
            let _ = file.set_modified(SystemTime::now());
        }
        Some(bytes)
    }
}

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
        // Never the folder of the audiobook: a removal takes it while a run still speaks.
        if let Some(fan) = path.parent() {
            ryn_api::fs_temp::make_folders(fan, 1)?;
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
