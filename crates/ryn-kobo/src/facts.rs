use std::path::{Path, PathBuf};

use ryn_device::facts::{Space, begin_write, space};
use ryn_device::files::FileFinder;

use crate::{KoboDevice, KoboError, io_error};

impl KoboDevice {
    /// The free and the total bytes of the device's main storage, from its mount point.
    pub fn space(&self) -> Option<Space> {
        space(&self.mount)
    }

    /// The number of books in the device database, on the device and on its card: the
    /// book rows (`ContentType` 6).
    pub fn book_count(&self) -> Result<u32, KoboError> {
        let (conn, _) = self.open_checked()?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM content WHERE ContentType = 6 AND BookID IS NULL
               AND (ContentID LIKE 'file:///mnt/onboard/%' OR ContentID LIKE 'file:///mnt/sd/%')",
            [],
            |r| r.get(0),
        )?;
        Ok(count as u32)
    }

    /// The file of the book with key `key` ([`crate::DeviceBook::key`]): a path on the
    /// main storage, or `card:<path>` on the card. `None` if the key is not a device path,
    /// or if a part of it on the device is a symbolic link ([`ryn_device::files::device_file`]).
    /// The file is found as the FAT volume finds it: in any Unicode form and letter case
    /// ([`ryn_device::files::found_device_file`]), so a write replaces the file of the book.
    pub fn file_of(&self, key: &str) -> Option<PathBuf> {
        self.device_file_of(key).ok()
    }

    /// [`KoboDevice::file_of`] through `finder`: a step that looks up the files of many
    /// books reads each folder of the device once (`docs/security.md`).
    pub fn file_of_with(&self, key: &str, finder: &mut FileFinder) -> Option<PathBuf> {
        self.device_file_with(key, finder).ok()
    }

    /// [`KoboDevice::file_of_with`], and the fault of a folder of the path that does not
    /// read: a send and a removal never take such a book as one that is not on the device.
    /// A key that the device refuses gives `None`.
    pub fn file_of_checked_with(
        &self,
        key: &str,
        finder: &mut FileFinder,
    ) -> Result<Option<PathBuf>, KoboError> {
        match self.device_file_with(key, finder) {
            Ok(file) => Ok(Some(file)),
            Err(error @ KoboError::Io { .. }) => Err(error),
            Err(_) => Ok(None),
        }
    }

    pub(crate) fn device_file_of(&self, key: &str) -> Result<PathBuf, KoboError> {
        self.device_file_with(key, &mut FileFinder::new())
    }

    /// [`KoboDevice::file_of`] through `finder`, with the reason for a key that it refuses.
    pub(crate) fn device_file_with(
        &self,
        key: &str,
        finder: &mut FileFinder,
    ) -> Result<PathBuf, KoboError> {
        let (root, relative) = self.storage_of(key)?;
        Ok(finder.found(root, relative)?)
    }

    /// Tells `finder` that the step wrote `file`, the file of the key `key`
    /// ([`FileFinder::learn`]).
    pub(crate) fn learn(&self, key: &str, file: &Path, finder: &mut FileFinder) {
        if let Ok((root, _)) = self.storage_of(key) {
            finder.learn(root, file);
        }
    }

    /// The root of the storage of the key `key` and the path under it: the main storage,
    /// or the card for a key after `card:`.
    pub(crate) fn storage_of<'k>(&self, key: &'k str) -> Result<(&Path, &'k str), KoboError> {
        match key.strip_prefix("card:") {
            Some(relative) => match self.card.as_ref() {
                Some(card) => Ok((card.as_path(), relative)),
                // Not UI text: an error for developers: the app writes only safe paths on the device.
                None => Err(KoboError::Invalid(format!("`{key}` is not a device path"))),
            },
            None => Ok((self.mount.as_path(), key)),
        }
    }

    /// Deletes the book file with key `key` from the device. It writes nothing to the
    /// device database, so it needs no backup: the Kobo removes the book from its list when
    /// it looks for books again, after it leaves USB mode, and the highlights of the book
    /// stay in the `Bookmark` table until then. The Kobo keeps the reading state and the
    /// highlights in its database, not in files beside the book file, so no other file
    /// goes: no file of another book, also not a book file of the same name in another
    /// Unicode form or letter case. False if the file is not there. While the Kobo is
    /// still adding books, only a book that it has not added yet can go; the row of the
    /// book is found by its path in the compare of the FAT volume, as a send finds it. A
    /// key that goes through a symbolic link on the device is refused: the link can point
    /// at a file of the Mac (`docs/security.md`, "A connected Kobo or Kindle").
    pub fn remove_book(&self, key: &str) -> Result<bool, KoboError> {
        let file = self.device_file_of(key)?;
        if !file.is_file() {
            return Ok(false);
        }
        let books = self.list_books()?;
        // The rows are read in composed form (NFC), and the FAT volume finds a name in any
        // letter case.
        let fat = ryn_device::files::fat_form(key);
        let in_database = books
            .iter()
            .any(|b| b.in_database && ryn_device::files::fat_form(&b.key()) == fat);
        if in_database && books.iter().any(|b| !b.in_database) {
            let mut adding: Vec<String> = books
                .iter()
                .filter(|b| !b.in_database)
                .map(ryn_device::DeviceBook::key)
                .collect();
            adding.sort();
            return Err(crate::write::still_adding(&adding, false));
        }
        let _write = begin_write(&self.mount);
        // The removal reaches the disk before the library records it: a power loss does
        // not bring the file back.
        ryn_api::fs_temp::remove(&file).map_err(io_error(&file))?;
        Ok(true)
    }
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
