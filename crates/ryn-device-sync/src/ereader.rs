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
    Tolino(AndroidTolino),
}

pub(crate) trait DeviceFault {
    fn device_fault(&self) -> Option<ryn_api::fault::Fault> {
        None
    }

    fn message(&self) -> String;
}

impl DeviceFault for ryn_kobo::KoboError {
    fn device_fault(&self) -> Option<ryn_api::fault::Fault> {
        self.fault()
    }

    fn message(&self) -> String {
        self.message()
    }
}

impl DeviceFault for ryn_kindle::KindleError {
    fn device_fault(&self) -> Option<ryn_api::fault::Fault> {
        self.fault()
    }

    fn message(&self) -> String {
        self.message()
    }
}

impl DeviceFault for ryn_device::DeviceError {
    fn device_fault(&self) -> Option<ryn_api::fault::Fault> {
        self.fault()
    }

    fn message(&self) -> String {
        self.message()
    }
}

impl DeviceFault for String {
    fn message(&self) -> String {
        self.clone()
    }
}

impl DeviceFault for &str {
    fn message(&self) -> String {
        (*self).to_owned()
    }
}

pub(crate) fn device_error(error: impl DeviceFault) -> ApiError {
    match error.device_fault() {
        Some(fault) => fault.error(),
        None => ApiError::other(error.message()),
    }
}

/// A device database or the log gives the path: a path that leaves the device must never reach a
/// write or a delete.
pub(crate) fn is_device_key(relative: &str) -> bool {
    !relative.starts_with('.')
        && !ryn_device::files::has_windows_syntax(relative)
        && !relative.contains(['\\', '\0'])
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// A symbolic link on a device can point anywhere on the Mac.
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
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return true,
            Err(_) => return false,
        }
    }
    true
}

/// An Android Tolino can also have the signs of a Kindle. It is never a Kindle here: a Kindle send
/// writes a MOBI book, which the Tolino does not read.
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

    pub fn device_id_checked(&self) -> ApiResult<Option<String>> {
        ryn_device::identity::read_device_id_checked(self.mount()).map_err(device_error)
    }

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
            Ereader::Tolino(d) => Ok(crate::tolino::list_books(
                d,
                d.book_paths(),
                &self.calibre_books(),
            )),
        }
    }

    pub fn calibre_books(&self) -> Vec<CalibreEntry> {
        match self {
            Ereader::Kobo(d) => d.calibre_books(),
            Ereader::Kindle(d) => d.calibre_books(),
            Ereader::Tolino(d) => ryn_device::calibre::read_calibre_list(&d.mount, false),
        }
    }

    /// The root is `None` for a card that is not mounted.
    pub(crate) fn split_key<'k>(&self, key: &'k str) -> Option<(Option<&PathBuf>, &'k str)> {
        match (self, key.strip_prefix("card:")) {
            (Ereader::Kobo(d), Some(relative)) => Some((d.card.as_ref(), relative)),
            (Ereader::Kindle(_) | Ereader::Tolino(_), Some(_)) => None,
            (_, None) => Some((Some(self.mount()), key)),
        }
    }

    pub fn is_safe_key(&self, key: &str) -> bool {
        match self.split_key(key) {
            Some((Some(root), relative)) => is_inside(root, relative),
            Some((None, relative)) => is_device_key(relative),
            None => false,
        }
    }

    pub fn checked_path(&self, key: &str) -> Option<PathBuf> {
        let (root, relative) = self.split_key(key)?;
        let root = root?;
        is_inside(root, relative).then(|| root.join(relative))
    }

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

fn tolino_model() -> String {
    // Not UI text: the name of a product line.
    "Tolino".to_owned()
}

/// A mount outside `mount_roots` is the device copy that another Mac uploaded.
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

#[cfg(test)]
#[path = "ereader_unknown_faults_tests.rs"]
mod ereader_unknown_faults_tests;
