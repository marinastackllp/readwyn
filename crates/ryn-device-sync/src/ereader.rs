//! A connected e-reader: a Kobo, a Kindle, or an Android Tolino. The sync, the send, the
//! Sync screen, and the book details call the device through this type, so that each maker
//! keeps its own files (`docs/devices/kobo.md`, `docs/devices/kindle.md`).

use std::path::{Path, PathBuf};

use ryn_api::{ApiError, ApiResult, DeviceKind, UnavailableFeature};
use ryn_device::DeviceBook;
use ryn_device::android_tolino::AndroidTolino;
use ryn_device::calibre::CalibreEntry;
use ryn_kindle::KindleDevice;
use ryn_kobo::KoboDevice;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ereader {
    Kobo(KoboDevice),
    Kindle(KindleDevice),
    /// A Tolino of the Android line (`docs/devices/kobo.md`, "The Android Tolinos").
    Tolino(AndroidTolino),
}

/// An error of an e-reader crate, which a fault of the computer can give.
pub(crate) trait DeviceFault: std::fmt::Display {
    fn device_fault(&self) -> Option<ryn_api::fault::Fault> {
        None
    }
}

impl DeviceFault for ryn_kobo::KoboError {
    fn device_fault(&self) -> Option<ryn_api::fault::Fault> {
        self.fault()
    }
}

impl DeviceFault for ryn_kindle::KindleError {
    fn device_fault(&self) -> Option<ryn_api::fault::Fault> {
        self.fault()
    }
}

impl DeviceFault for ryn_device::DeviceError {
    fn device_fault(&self) -> Option<ryn_api::fault::Fault> {
        self.fault()
    }
}

impl DeviceFault for String {}

impl DeviceFault for &str {}

/// The error of a call that an e-reader stopped: the message of the fault of the computer
/// (the e-reader left, its disk is read-only or full), else the words of the error
/// (`docs/storage.md`, "Faults of the computer").
pub(crate) fn device_error(error: impl DeviceFault) -> ApiError {
    match error.device_fault() {
        Some(fault) => fault.error(),
        None => ApiError::other(error.to_string()),
    }
}

/// True if the recorded device path `path` names a file of the form that a send writes:
/// it ends in `ending` (`.mobi`, `.kepub.epub`, `.epub`, `.cbz`), in any case. A sync
/// records the path of every book that it matches, also a PDF or an AZW3 of the same
/// book. A send writes over the file at the path, so a path of another form gives way to
/// the default path, and that file stays.
pub(crate) fn has_form(path: &str, ending: &str) -> bool {
    path.to_ascii_lowercase().ends_with(ending)
}

/// True if `relative` is a path inside a device: relative, with no empty, `.`, or `..`
/// part, not hidden, and with no NUL or backslash. A device database or the log gives the
/// path of a book on the device; a path that climbs out of the device or is absolute
/// must never reach a write or a delete (`docs/security.md`).
pub(crate) fn is_device_key(relative: &str) -> bool {
    !relative.starts_with('.')
        && !ryn_device::files::has_windows_syntax(relative)
        && !relative.contains(['\\', '\0'])
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// True if `relative` is a path inside the folder `root` ([`is_device_key`]) whose parts
/// are no symbolic links. A part that does not exist yet is fine: a write makes it. A
/// symbolic link on a device can point anywhere on the Mac, so a write or a delete
/// through it would change a file outside the device (`docs/security.md`).
pub(crate) fn is_inside(root: &Path, relative: &str) -> bool {
    if !is_device_key(relative) {
        return false;
    }
    let mut path = root.to_path_buf();
    for part in relative.split('/') {
        path.push(part);
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_symlink() => return false,
            Ok(_) => {}
            // The rest of the path does not exist.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return true,
            Err(_) => return false,
        }
    }
    true
}

/// Every e-reader under the folders of `mount_roots`, by mount point. A folder that has the
/// signs of a Kindle and of an Android Tolino is a Tolino, not a Kindle: a Kindle send
/// writes a MOBI book into `documents/`, which the Tolino does not read
/// (`ryn_device::android_tolino::is_android_tolino`).
pub(crate) fn detect_in(mount_roots: &[PathBuf]) -> Vec<Ereader> {
    let mut found: Vec<Ereader> = ryn_kobo::detect_in(mount_roots)
        .into_iter()
        .map(Ereader::Kobo)
        .collect();
    found.extend(
        ryn_kindle::detect_in(mount_roots)
            .into_iter()
            .filter(|d| !ryn_device::android_tolino::is_android_tolino(&d.mount))
            .map(Ereader::Kindle),
    );
    found.extend(
        ryn_device::android_tolino::detect_in(mount_roots)
            .into_iter()
            .map(Ereader::Tolino),
    );
    found.sort_by(|a, b| a.mount().cmp(b.mount()));
    found
}

impl Ereader {
    pub fn kind(&self) -> DeviceKind {
        match self {
            Ereader::Kobo(_) => DeviceKind::Kobo,
            Ereader::Kindle(_) => DeviceKind::Kindle,
            Ereader::Tolino(_) => DeviceKind::AndroidTolino,
        }
    }

    pub fn mount(&self) -> &PathBuf {
        match self {
            Ereader::Kobo(d) => &d.mount,
            Ereader::Kindle(d) => &d.mount,
            Ereader::Tolino(d) => &d.mount,
        }
    }

    /// The volume name.
    pub fn name(&self) -> &str {
        match self {
            Ereader::Kobo(d) => &d.name,
            Ereader::Kindle(d) => &d.name,
            Ereader::Tolino(d) => &d.name,
        }
    }

    pub fn device_id(&self) -> Option<String> {
        match self {
            Ereader::Kobo(d) => d.device_id(),
            Ereader::Kindle(d) => d.device_id(),
            Ereader::Tolino(d) => d.device_id(),
        }
    }

    pub fn write_device_id(&self, id: &str) -> ApiResult<()> {
        match self {
            Ereader::Kobo(d) => d.write_device_id(id).map_err(device_error),
            Ereader::Kindle(d) => d.write_device_id(id).map_err(device_error),
            Ereader::Tolino(d) => d.write_device_id(id).map_err(device_error),
        }
    }

    /// The key of the device with this ID: `kobo:<id>`, `kindle:<id>`, or `tolino:<id>`.
    pub fn key_of(&self, id: &str) -> String {
        match self {
            Ereader::Kobo(_) => ryn_kobo::identity::device_key(id),
            Ereader::Kindle(_) => ryn_kindle::device_key(id),
            Ereader::Tolino(_) => ryn_device::android_tolino::device_key(id),
        }
    }

    pub fn key(&self) -> Option<String> {
        self.device_id().map(|id| self.key_of(&id))
    }

    /// As [`Ereader::device_id`], but an ID file that the disk cannot read is an error of
    /// the e-reader, not "no ID" (`ryn_device::identity::read_device_id_checked`).
    pub fn device_id_checked(&self) -> ApiResult<Option<String>> {
        ryn_device::identity::read_device_id_checked(self.mount()).map_err(device_error)
    }

    /// As [`Ereader::key`], with the errors of [`Ereader::device_id_checked`].
    pub fn key_checked(&self) -> ApiResult<Option<String>> {
        Ok(self.device_id_checked()?.map(|id| self.key_of(&id)))
    }

    pub fn model(&self) -> Option<String> {
        match self {
            Ereader::Kobo(d) => crate::device_sync::model(d),
            Ereader::Kindle(_) => None,
            Ereader::Tolino(_) => Some(tolino_model()),
        }
    }

    /// As [`Ereader::model`], but a fault of the disk at the read of the model is an error.
    pub fn model_checked(&self) -> ApiResult<Option<String>> {
        match self {
            Ereader::Kobo(d) => crate::device_sync::model_checked(d),
            Ereader::Kindle(_) => Ok(None),
            Ereader::Tolino(_) => Ok(Some(tolino_model())),
        }
    }

    pub fn firmware(&self) -> Option<String> {
        match self {
            Ereader::Kobo(d) => d.version().and_then(|v| v.firmware),
            Ereader::Kindle(d) => d.firmware(),
            Ereader::Tolino(d) => d.firmware.clone(),
        }
    }

    /// The drawing: `kobo-390`; for a Kindle, whose model is not known, `kindle-keyboard`
    /// for firmware 1 to 4 and `kindle` for the others. A Kobo-made Tolino has the drawing
    /// of the Kobo with the same hardware (`ryn_kobo::drawing_product`): `kobo-390` for the
    /// Tolino Vision Color (690). An Android Tolino has no drawing of its own.
    pub fn art(&self) -> Option<String> {
        match self {
            Ereader::Kobo(d) => d
                .version()
                .and_then(|v| v.product_id)
                .map(|id| format!("kobo-{}", ryn_kobo::drawing_product(id))),
            Ereader::Kindle(d) => Some(
                match d.generation {
                    ryn_kindle::Generation::Classic => "kindle-keyboard",
                    _ => "kindle",
                }
                .to_owned(),
            ),
            Ereader::Tolino(_) => None,
        }
    }

    pub fn unavailable(&self) -> Vec<UnavailableFeature> {
        match self {
            Ereader::Kobo(d) => d.unavailable(),
            Ereader::Kindle(d) => d.unavailable(),
            Ereader::Tolino(d) => crate::tolino::unavailable(d),
        }
    }

    pub fn space(&self) -> Option<ryn_device::facts::Space> {
        match self {
            Ereader::Kobo(d) => d.space(),
            Ereader::Kindle(d) => d.space(),
            Ereader::Tolino(d) => d.space(),
        }
    }

    pub fn book_count(&self) -> ApiResult<u32> {
        match self {
            Ereader::Kobo(d) => d.book_count().map_err(device_error),
            Ereader::Kindle(d) => Ok(d.book_count()),
            Ereader::Tolino(d) => Ok(d.book_paths().len() as u32),
        }
    }

    pub fn list_books(&self) -> ApiResult<Vec<DeviceBook>> {
        match self {
            Ereader::Kobo(d) => d.list_books().map_err(device_error),
            Ereader::Kindle(d) => d.list_books_checked().map_err(device_error),
            Ereader::Tolino(d) => Ok(crate::tolino::list_books(d, &self.calibre_books())),
        }
    }

    pub fn calibre_books(&self) -> Vec<CalibreEntry> {
        match self {
            Ereader::Kobo(d) => d.calibre_books(),
            Ereader::Kindle(d) => d.calibre_books(),
            Ereader::Tolino(d) => ryn_device::calibre::read_calibre_list(&d.mount, false),
        }
    }

    /// The root folder and the relative path of the device key `key`: the mount, or for
    /// a Kobo, the card for a key after `card:`. The root is `None` for a card that is not
    /// mounted. `None` for a `card:` key of a Kindle or a Tolino: Readwyn uses no card of
    /// either.
    pub(crate) fn split_key<'k>(&self, key: &'k str) -> Option<(Option<&PathBuf>, &'k str)> {
        match (self, key.strip_prefix("card:")) {
            (Ereader::Kobo(d), Some(relative)) => Some((d.card.as_ref(), relative)),
            (Ereader::Kindle(_) | Ereader::Tolino(_), Some(_)) => None,
            (_, None) => Some((Some(self.mount()), key)),
        }
    }

    /// True if the device key `key` stays inside the device: a path of `is_inside` the
    /// mount, or for a Kobo, a path after `card:` inside its card. The path of a card that
    /// is not mounted gets the check of `is_device_key` only.
    pub fn is_safe_key(&self, key: &str) -> bool {
        match self.split_key(key) {
            Some((Some(root), relative)) => is_inside(root, relative),
            Some((None, relative)) => is_device_key(relative),
            None => false,
        }
    }

    /// The file of the device key `key` if it stays inside the device
    /// ([`Ereader::is_safe_key`]) and its root is mounted. The file need not exist.
    pub fn checked_path(&self, key: &str) -> Option<PathBuf> {
        let (root, relative) = self.split_key(key)?;
        let root = root?;
        is_inside(root, relative).then(|| root.join(relative))
    }

    /// The file of the device key `key`, found through `finder`: a step that looks up the
    /// files of many books reads each folder of the device once (`docs/security.md`). `None`
    /// for a key that leaves the device ([`Ereader::checked_path`]). A folder of the path
    /// that does not read is the error: a send and a removal never take such a book as one
    /// that is not on the device (`docs/storage.md`, "Faults of the computer").
    pub fn file_of_checked_with(
        &self,
        key: &str,
        finder: &mut ryn_device::files::FileFinder,
    ) -> ApiResult<Option<PathBuf>> {
        if self.checked_path(key).is_none() {
            return Ok(None);
        }
        match self {
            Ereader::Kobo(d) => d.file_of_checked_with(key, finder).map_err(device_error),
            Ereader::Kindle(d) => d.file_of_checked_with(key, finder).map_err(device_error),
            Ereader::Tolino(d) => d.file_of_checked_with(key, finder).map_err(device_error),
        }
    }

    /// `Ereader::book_file` through `finder`: a step that looks up the files of many
    /// books reads each folder of the device once (`docs/security.md`).
    pub fn find_book_file(
        &self,
        book: &DeviceBook,
        finder: &mut ryn_device::files::FileFinder,
    ) -> Option<PathBuf> {
        match self {
            Ereader::Kobo(d) => d.find_book_file(book, finder),
            Ereader::Kindle(d) => d.find_book_file(book, finder),
            Ereader::Tolino(d) => d.find_book_file(&book.path, finder),
        }
    }

    /// Deletes the book file with key `key` from the device. A key that leaves the device
    /// ([`Ereader::is_safe_key`]) deletes nothing: the book is not on the device. On a
    /// Kindle, the book and the files beside it go as one step, with a journal in
    /// `backup_root` (the folder `kobo-backups` of the app) until the end
    /// (`KindleDevice::remove_book_noted`).
    pub fn remove_book(&self, key: &str, backup_root: Option<&Path>) -> ApiResult<bool> {
        if !self.is_safe_key(key) {
            return Ok(false);
        }
        match self {
            Ereader::Kobo(d) => d.remove_book(key).map_err(device_error),
            Ereader::Kindle(d) => d.remove_book_noted(key, backup_root).map_err(device_error),
            Ereader::Tolino(d) => d.remove_book(key).map_err(device_error),
        }
    }
}

/// The model of an Android Tolino: the name of its product line. The device does not name
/// its model on its storage.
fn tolino_model() -> String {
    // Not UI text: the name of a product line.
    "Tolino".to_owned()
}

/// The e-reader at `mount`: a device under `mount_roots`, else the device copy that
/// another Mac uploaded there.
pub(crate) fn at(mount_roots: &[PathBuf], mount: &Path) -> ApiResult<Ereader> {
    let mut found = detect_in(mount_roots);
    if let Some(parent) = mount.parent()
        && !mount_roots.iter().any(|root| root == parent)
    {
        found.extend(detect_in(&[parent.to_owned()]));
    }
    found
        .into_iter()
        .find(|d| d.mount() == mount)
        .ok_or_else(|| ryn_api::fault::Fault::DeviceGone.error())
}

#[cfg(test)]
#[path = "ereader_device_paths_stay_on_the_device_tests.rs"]
mod ereader_device_paths_stay_on_the_device_tests;
