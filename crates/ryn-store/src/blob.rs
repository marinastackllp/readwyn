//! Content-addressed blobs: book files, covers, and spine images.
//!
//! A blob is stored by its content hash at `blobs/<sha256>.<ext>`. The store writes a new
//! blob to a temporary file in the folder (`.tmp-*`), then renames it. The store never
//! changes or moves a blob after it writes it. If a blob with the same content exists, the
//! store does not write it again. If the file at the name of the blob has other content (a
//! damaged file), the store replaces it with the new blob.

use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;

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

/// The hash and the extension of the file name of a blob (`<sha256>.<ext>`), or none if
/// `name` is not the name of a blob.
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

/// True if an entry is at `path` and it is not a regular file: a symbolic link, a named
/// pipe, a device, or a folder. The check does not follow a link. A library folder that
/// another device wrote can hold a link to `/dev/zero`, a named pipe without a writer, or
/// a link out of the folder under the name of a blob: a read of it would never end, wait
/// for ever, or read another file (`docs/security.md`, "Local storage"). A missing blob is
/// not such an entry: the app reports it as missing.
pub fn is_not_regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_file())
}

/// Reads the file at `path` (a blob, or a book file that the user chose), if it is a
/// regular file. A symbolic link to a regular file reads: the user can choose one. The
/// open does not wait for the writer of a pipe, the type is checked on the open file, so a
/// link to a device such as `/dev/urandom` does not read, and the read stops at the length
/// that the file had at the open.
pub fn read_regular(path: &Path) -> io::Result<Vec<u8>> {
    let file = ryn_api::fs_open::read_no_wait(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            // Not UI text: an error of the storage, for developers.
            "the file must be a regular file",
        ));
    }
    let mut bytes = Vec::new();
    file.take(metadata.len()).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Copies `reader` into the new file `target` and gives the hash that names a blob of the
/// same bytes: one read of a file that is not in a store.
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

    /// The path of the blob that a column of the cache names (`<sha256>.<ext>`), or none
    /// if `name` is not the name of a blob. The same path as [`BlobStore::path`] of the
    /// parsed [`BlobRef`], without its allocations: a list of 10,000 books reads one for
    /// each cover.
    pub fn path_of_name(&self, name: &str) -> Option<PathBuf> {
        split_blob_name(name).map(|_| self.root.join(name))
    }

    pub fn contains(&self, blob: &BlobRef) -> bool {
        self.path(blob).is_file()
    }

    /// Removes the temporary files of a process that stopped (a power loss, a kill): a
    /// blob that never got its name (`ryn_api::fs_temp`). It lists the whole folder.
    pub fn sweep(&self) {
        ryn_api::fs_temp::sweep(&self.root);
    }

    /// Stores `bytes`. If the blob exists and is whole, the store does not touch it.
    pub fn put_bytes(&self, bytes: &[u8], extension: &str) -> Result<BlobRef, StoreError> {
        self.put_reader(bytes, extension)
    }

    pub fn put_file(&self, source: &Path, extension: &str) -> Result<BlobRef, StoreError> {
        let file = File::open(source).map_err(|e| StoreError::io(source, e))?;
        self.put_reader(file, extension)
    }

    /// The blob that the file at `source` would be, without storing it.
    pub fn hash_file(&self, source: &Path, extension: &str) -> Result<BlobRef, StoreError> {
        let hash = File::open(source)
            .and_then(ryn_hash::sha256_hex_of)
            .map_err(|e| StoreError::io(source, e))?;
        Ok(BlobRef {
            hash,
            extension: extension.to_ascii_lowercase(),
        })
    }

    /// True if the file of `blob` is a regular file of `length` bytes with the content that
    /// its name gives. A file that does not read is not whole.
    fn is_whole(&self, blob: &BlobRef, length: u64) -> bool {
        let path = self.path(blob);
        let read = || -> io::Result<bool> {
            let file = ryn_api::fs_open::read_no_wait(&path)?;
            let metadata = file.metadata()?;
            Ok(metadata.is_file()
                && metadata.len() == length
                && ryn_hash::sha256_hex_of(file.take(length))? == blob.hash)
        };
        !is_not_regular(&path) && read().unwrap_or(false)
    }

    fn put_reader(&self, mut reader: impl Read, extension: &str) -> Result<BlobRef, StoreError> {
        let extension = extension.to_ascii_lowercase();
        // Only the folder of the blobs, never the library folder above it (`log::make_folder`).
        crate::log::make_folder(&self.root)?;
        // The content goes to a temporary file in the same folder while it is hashed.
        // The rename then publishes it in one step.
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
        if self.is_whole(&blob, length) {
            temp.discard();
            return Ok(blob);
        }
        // Nothing is at the name of the blob, or a damaged file: the new bytes are the ones
        // that the name gives, so the rename loses no content.
        temp.file
            .sync_all()
            .map_err(|e| StoreError::io(&temp.path, e))?;
        ryn_api::fs_retry::rename(&temp.path, &target).map_err(|e| StoreError::io(&target, e))?;
        temp.keep();
        sync_dir(&self.root)?;
        Ok(blob)
    }

    /// Fails if the blob folder is a symbolic link. Through a link, a deletion would
    /// delete the files of another folder, for example the book files of another
    /// library (`docs/security.md`). A folder that does not exist yet is fine.
    pub fn check_not_linked(&self) -> Result<(), StoreError> {
        match fs::symlink_metadata(&self.root) {
            Ok(metadata) if metadata.file_type().is_symlink() => Err(StoreError::Invalid(format!(
                // Not UI text: an error of the storage, for developers.
                "{}: the blob folder is a symbolic link, and the library deletes no file through it",
                self.root.display()
            ))),
            Ok(_) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(StoreError::io(&self.root, e)),
        }
    }

    /// Deletes a blob. Only compaction calls this. It deletes nothing through a blob
    /// folder that is a symbolic link: see [`BlobStore::check_not_linked`].
    pub fn delete(&self, blob: &BlobRef) -> Result<bool, StoreError> {
        self.check_not_linked()?;
        let path = self.path(blob);
        match fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(StoreError::io(&path, e)),
        }
    }
}

/// Writes the entries of `dir` to the disk, so that a new name in it survives a power cut.
/// On Windows a folder does not open as a file (`File::open` gives "Access is denied"), and
/// NTFS writes the change of a name to its journal itself: there is nothing to do.
pub(crate) fn sync_dir(dir: &Path) -> Result<(), StoreError> {
    if cfg!(windows) {
        return Ok(());
    }
    File::open(dir)
        .and_then(|d| d.sync_all())
        .map_err(|e| StoreError::io(dir, e))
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
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// A new temporary file in `dir`, named `.tmp-<pid>-<n>` with the ID of this process. A blob
/// and a rewritten segment of compaction use it.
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
