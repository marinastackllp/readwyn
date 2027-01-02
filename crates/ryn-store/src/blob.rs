use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use ryn_api::fs_version::FileVersion;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::StoreError;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlobRef {
    pub hash: String,
    pub extension: String,
}

impl BlobRef {
    pub fn file_name(&self) -> String {
        format!("{}.{}", self.hash, self.extension)
    }
}

impl fmt::Display for BlobRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.file_name())
    }
}

impl FromStr for BlobRef {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !s.contains('.') {
            // Not UI text: an error of the storage, for developers.
            return Err(format!("blob reference `{s}` has no extension"));
        }
        let (hash, extension) = split_blob_name(s)
            // Not UI text: an error of the storage, for developers.
            .ok_or_else(|| format!("`{s}` is not a blob reference"))?;
        Ok(BlobRef {
            hash: hash.to_owned(),
            extension: extension.to_owned(),
        })
    }
}

fn split_blob_name(name: &str) -> Option<(&str, &str)> {
    let (hash, extension) = name.split_once('.')?;
    let valid_hash = hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit());
    let valid_extension =
        !extension.is_empty() && extension.bytes().all(|b| b.is_ascii_alphanumeric());
    (valid_hash && valid_extension).then_some((hash, extension))
}

impl Serialize for BlobRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.file_name())
    }
}

impl<'de> Deserialize<'de> for BlobRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone)]
pub struct BlobStore {
    root: PathBuf,
}

/// A library folder that another device wrote can hold a link to `/dev/zero`, a pipe without a
/// writer, or a link out of the folder under the name of a blob.
pub fn is_not_regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_file())
}

pub fn open_regular(path: &Path) -> io::Result<File> {
    let file = ryn_api::fs_open::read_no_wait(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            // Not UI text: an error of the storage, for developers.
            "the file must be a regular file",
        ));
    }
    Ok(file)
}

pub fn read_regular(path: &Path) -> io::Result<Vec<u8>> {
    let file = open_regular(path)?;
    let length = file.metadata()?.len();
    let mut bytes = Vec::new();
    file.take(length).read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub fn copy_and_hash(mut reader: impl Read, target: &Path) -> Result<(String, u64), StoreError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)
        .map_err(|e| StoreError::io(target, e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut length = 0u64;
    loop {
        let n = reader
            .read(&mut buffer)
            .map_err(|e| StoreError::io(target, e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
        file.write_all(&buffer[..n])
            .map_err(|e| StoreError::io(target, e))?;
        length += n as u64;
    }
    Ok((hex::encode(hasher.finalize()), length))
}

impl BlobStore {
    pub fn new(root: impl Into<PathBuf>) -> BlobStore {
        BlobStore { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn path(&self, blob: &BlobRef) -> PathBuf {
        self.root.join(blob.file_name())
    }

    pub fn path_of_name(&self, name: &str) -> Option<PathBuf> {
        split_blob_name(name).map(|_| self.root.join(name))
    }

    pub fn contains(&self, blob: &BlobRef) -> bool {
        self.path(blob).is_file()
    }

    pub fn sweep(&self) {
        ryn_api::fs_temp::sweep(&self.root);
    }

    pub fn put_bytes(&self, bytes: &[u8], extension: &str) -> Result<BlobRef, StoreError> {
        self.put_reader(bytes, extension)
    }

    pub fn put_file(&self, source: &Path, extension: &str) -> Result<BlobRef, StoreError> {
        let file = File::open(source).map_err(|e| StoreError::io(source, e))?;
        self.put_reader(file, extension)
    }

    pub fn hash_file(&self, source: &Path, extension: &str) -> Result<BlobRef, StoreError> {
        let hash = File::open(source)
            .and_then(ryn_hash::sha256_hex_of)
            .map_err(|e| StoreError::io(source, e))?;
        Ok(BlobRef {
            hash,
            extension: extension.to_ascii_lowercase(),
        })
    }

    /// An error if the file does not read now: such a file can be whole.
    pub fn is_whole(&self, blob: &BlobRef, length: u64) -> Result<bool, StoreError> {
        let path = self.path(blob);
        if is_not_regular(&path) {
            return Ok(false);
        }
        let read = || -> io::Result<bool> {
            let file = ryn_api::fs_open::read_no_wait(&path)?;
            let metadata = file.metadata()?;
            Ok(metadata.is_file()
                && metadata.len() == length
                && ryn_hash::sha256_hex_of(file.take(length))? == blob.hash)
        };
        match read() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            read => read.map_err(|e| StoreError::io(&path, e)),
        }
    }

    /// `None`: the file is missing.
    pub fn version(&self, blob: &BlobRef) -> Result<Option<FileVersion>, StoreError> {
        let path = self.path(blob);
        match ryn_api::fs_version::version(&path) {
            Ok(version) => Ok(Some(version)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(StoreError::io(&path, e)),
        }
    }

    fn put_reader(&self, mut reader: impl Read, extension: &str) -> Result<BlobRef, StoreError> {
        let extension = extension.to_ascii_lowercase();
        crate::log::make_folder(&self.root)?;
        let mut temp = tempfile_in(&self.root)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; 64 * 1024];
        let mut length = 0u64;
        loop {
            let n = reader
                .read(&mut buffer)
                .map_err(|e| StoreError::io(&temp.path, e))?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
            temp.file
                .write_all(&buffer[..n])
                .map_err(|e| StoreError::io(&temp.path, e))?;
            length += n as u64;
        }
        let blob = BlobRef {
            hash: hex::encode(hasher.finalize()),
            extension,
        };
        let target = self.path(&blob);
        // The new bytes have the hash of the name, so a file that does not read loses nothing.
        if self.is_whole(&blob, length).unwrap_or(false) {
            temp.discard();
            return Ok(blob);
        }
        temp.file
            .sync_all()
            .map_err(|e| StoreError::io(&temp.path, e))?;
        ryn_api::fs_retry::rename(&temp.path, &target).map_err(|e| StoreError::io(&target, e))?;
        temp.keep();
        sync_dir(&self.root)?;
        Ok(blob)
    }

    pub fn check_not_linked(&self) -> Result<(), StoreError> {
        match fs::symlink_metadata(&self.root) {
            Ok(metadata) if metadata.file_type().is_symlink() => Err(StoreError::io(
                &self.root,
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    // Not UI text: an error of the storage, for developers.
                    "the blob folder is a symbolic link, and the library deletes no file through it",
                ),
            )),
            Ok(_) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(StoreError::io(&self.root, e)),
        }
    }

    /// Only compaction calls this.
    pub fn delete(&self, blob: &BlobRef) -> Result<bool, StoreError> {
        self.check_not_linked()?;
        let path = self.path(blob);
        match ryn_api::fs_retry::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(StoreError::io(&path, e)),
        }
    }
}

pub(crate) fn sync_dir(dir: &Path) -> Result<(), StoreError> {
    ryn_api::fs_temp::sync_folder_checked(dir).map_err(|e| StoreError::io(dir, e))
}

pub(crate) struct TempFile {
    pub(crate) path: PathBuf,
    pub(crate) file: File,
    keep: bool,
}

impl TempFile {
    pub(crate) fn keep(mut self) {
        self.keep = true;
    }

    pub(crate) fn discard(self) {}
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if !self.keep {
            let _ = ryn_api::fs_retry::remove_file(&self.path);
        }
    }
}

pub(crate) fn tempfile_in(dir: &Path) -> Result<TempFile, StoreError> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    loop {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".tmp-{}-{n}", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                return Ok(TempFile {
                    path,
                    file,
                    keep: false,
                });
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(StoreError::io(&path, e)),
        }
    }
}

#[cfg(test)]
#[path = "blob_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "blob_references_and_temporary_files_tests.rs"]
mod blob_references_and_temporary_files_tests;

#[cfg(test)]
#[path = "blob_links_and_pipes_tests.rs"]
mod links_and_pipes_tests;

#[cfg(test)]
#[path = "blob_put_over_a_damaged_file_tests.rs"]
mod put_over_a_damaged_file_tests;
