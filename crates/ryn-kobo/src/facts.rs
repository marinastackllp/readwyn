use std::path::{Path, PathBuf};

use ryn_device::facts::{Space, begin_write, space};
use ryn_device::files::FileFinder;

use crate::{KoboDevice, KoboError, io_error};

impl KoboDevice {
    pub fn space(&self) -> Option<Space> {
        space(&self.mount)
    }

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

    pub fn file_of(&self, key: &str) -> Option<PathBuf> {
        self.device_file_of(key).ok()
    }

    pub fn file_of_with(&self, key: &str, finder: &mut FileFinder) -> Option<PathBuf> {
        self.device_file_with(key, finder).ok()
    }

    /// A folder that does not read is an error, not `None`: the book can still be on the device.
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

    pub(crate) fn device_file_with(
        &self,
        key: &str,
        finder: &mut FileFinder,
    ) -> Result<PathBuf, KoboError> {
        let (root, relative) = self.storage_of(key)?;
        Ok(finder.found(root, relative)?)
    }

    pub(crate) fn learn(&self, key: &str, file: &Path, finder: &mut FileFinder) {
        if let Ok((root, _)) = self.storage_of(key) {
            finder.learn(root, file);
        }
    }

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

    /// It writes nothing to the device database, so it needs no backup: the Kobo removes the book
    /// from its list after it leaves USB mode.
    pub fn remove_book(&self, key: &str) -> Result<bool, KoboError> {
        let file = self.device_file_of(key)?;
        if !file.is_file() {
            return Ok(false);
        }
        let books = self.list_books()?;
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
        ryn_api::fs_temp::remove(&file).map_err(io_error(&file))?;
        Ok(true)
    }
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
