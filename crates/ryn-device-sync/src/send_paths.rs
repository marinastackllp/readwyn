//! The path where a send writes a book on an e-reader. A send never writes over the file
//! of another book: of the sending library, of another library, or a file that no library
//! knows.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use ryn_api::{ApiResult, BookId, ErrorKind, LibraryId};
use ryn_device::files::{fat_form, fat_names_checked, numbered_path, stored_path_checked};
use ryn_store::Store;

use crate::ereader::{Ereader, device_error, is_inside};
use crate::{DeviceSync, store_error};

/// The device paths that one send must not write over on one e-reader, in the form in
/// which the FAT volume of the device compares them ([`fat_form`]: two paths that differ
/// only in the letter case name one file there). So `Pride And Prejudice` takes a numbered
/// path beside `Pride and Prejudice` of the same author.
pub(crate) struct SendPaths<'d> {
    device: &'d Ereader,
    /// The paths that the sending library records for the device, with their books.
    own: HashMap<String, Vec<BookId>>,
    /// The paths that the other libraries of this Mac record for the device.
    others: HashSet<String>,
    /// The paths that this send gives to books, before the library records them.
    given: HashSet<String>,
    /// The names of the files in each folder of the device, read once for each send.
    folders: HashMap<String, HashSet<String>>,
}

/// The path of a send for a book without a usable recorded path ([`SendPaths::free`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chosen {
    /// The free path where the send writes the book.
    pub path: String,
    /// The paths before `path`, in their order, that only a file of the device takes: a
    /// file that no library records. Such a file can be the file of this book that an
    /// earlier send wrote and whose record a fault took ([`own_file`]).
    pub unknown: Vec<String>,
}

impl Chosen {
    /// The path where the send writes the book: the first path of [`Chosen::unknown`]
    /// whose file holds the bytes `bytes` that the send writes, else the free path. Such a
    /// file is the file of the book: an earlier send wrote it, and a fault or a power loss
    /// took the record before the library saved it. The write then writes nothing at that
    /// path, and the send records it, so the e-reader keeps one file of the book. A file
    /// with other bytes stays the file of another book or of the user. A fault of the
    /// e-reader at the read of a file is the error.
    pub(crate) fn for_bytes(self, device: &Ereader, bytes: &[u8]) -> ApiResult<String> {
        Ok(
            own_file(device, &self.unknown, &mut |file| same_bytes(file, bytes))?
                .unwrap_or(self.path),
        )
    }

    /// [`Chosen::for_bytes`] with the bytes of the file `source` of the Mac.
    pub(crate) fn for_file(self, device: &Ereader, source: &Path) -> ApiResult<String> {
        Ok(
            own_file(device, &self.unknown, &mut |file| same_file(file, source))?
                .unwrap_or(self.path),
        )
    }
}

/// The first of the device keys `candidates` whose file on `device` is a regular file for
/// which `same` is true.
fn own_file(
    device: &Ereader,
    candidates: &[String],
    same: &mut dyn FnMut(&Path) -> ApiResult<bool>,
) -> ApiResult<Option<String>> {
    let mut finder = ryn_device::files::FileFinder::new();
    for candidate in candidates {
        let Some(file) = device.file_of_checked_with(candidate, &mut finder)? else {
            continue;
        };
        if same(&file)? {
            return Ok(Some(candidate.clone()));
        }
    }
    Ok(None)
}

/// True if the regular file `file` of a device holds exactly `bytes`. A missing file, a
/// link, or another entry holds no bytes ([`ryn_device::files::read_device_file_checked`]).
/// A fault of the e-reader is the error.
fn same_bytes(file: &Path, bytes: &[u8]) -> ApiResult<bool> {
    same_bytes_of(file, bytes).map_err(|error| ryn_api::fault::device_io_error(file, &error))
}

fn same_bytes_of(file: &Path, bytes: &[u8]) -> std::io::Result<bool> {
    match std::fs::symlink_metadata(file) {
        Ok(meta) if meta.is_file() && meta.len() == bytes.len() as u64 => {}
        Ok(_) => return Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    }
    Ok(
        ryn_device::files::read_device_file_checked(file, bytes.len() as u64)?.as_deref()
            == Some(bytes),
    )
}

/// True if the regular file `file` of a device holds the bytes of the file `source` of the
/// Mac, read in pieces: a comic can be large. A fault of the file of the Mac gives the
/// message of a fault of the Mac, and a fault of the file of the e-reader the message of
/// a fault of the e-reader.
fn same_file(file: &Path, source: &Path) -> ApiResult<bool> {
    use std::io::Read;
    let mac = |error: std::io::Error| ryn_api::fault::io_error(source, &error);
    let device = |error: std::io::Error| ryn_api::fault::device_io_error(file, &error);
    let size = std::fs::metadata(source).map_err(mac)?.len();
    match std::fs::symlink_metadata(file) {
        Ok(meta) if meta.is_file() && meta.len() == size => {}
        Ok(_) => return Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(device(error)),
    }
    let mut on_device = ryn_device::files::open_device_file(file).map_err(device)?;
    let mut from = std::fs::File::open(source).map_err(mac)?;
    let (mut a, mut b) = (vec![0u8; 64 << 10], vec![0u8; 64 << 10]);
    loop {
        let read = from.read(&mut a).map_err(mac)?;
        if read == 0 {
            return Ok(on_device.read(&mut b[..1]).map_err(device)? == 0);
        }
        match on_device.read_exact(&mut b[..read]) {
            Ok(()) => {}
            // The file of the e-reader is shorter now: it changed after its size.
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(false),
            Err(error) => return Err(device(error)),
        }
        if a[..read] != b[..read] {
            return Ok(false);
        }
    }
}

impl DeviceSync<'_> {
    /// The device paths that the libraries other than `library` record for `device`
    /// ([`fat_form`]). A send reads them before it takes the store of its own library, so
    /// that it never holds two stores at once. A device without an ID has no records. A
    /// library that does not open, or whose folder is gone, gives none: its files on the
    /// device still count ([`SendPaths`]). A fault of the computer at the open of another
    /// library is the error, with the message of the fault of the Mac.
    pub(crate) fn paths_of_other_libraries(
        &self,
        library: &LibraryId,
        device: &Ereader,
    ) -> ApiResult<HashSet<String>> {
        let Some(key) = device.key() else {
            return Ok(HashSet::new());
        };
        let mut paths = HashSet::new();
        for info in self.host.libraries()? {
            if &info.id == library {
                continue;
            }
            let recorded = ryn_host::with_store(self.host, &info.id, |store| {
                store.cache().live_device_paths(&key).map_err(store_error)
            });
            match recorded {
                Ok(recorded) => {
                    for (_, path) in recorded {
                        paths.insert(fat_form(&path));
                    }
                }
                // A fault of the computer (a disk error, a read-only disk, no access) stops the
                // send with the message of the fault of the Mac, found by a probe of the
                // folders of that library: the send never goes on as if the library recorded
                // nothing, and a later step of the e-reader never gives the fault an e-reader
                // message. A library whose folder is gone (a volume that is not there) gives
                // none, as a library that does not open for another reason.
                Err(error)
                    if error.kind == ErrorKind::Io
                        && error.message != ryn_api::fault::Fault::FolderGone.message() =>
                {
                    return Err(self.host.refine_store_error(&info.id, error));
                }
                Err(_) => {}
            }
        }
        Ok(paths)
    }
}

impl<'d> SendPaths<'d> {
    /// The taken paths of a send to `device` with key `key` from the library of `store`.
    /// `others` holds the paths of the other libraries
    /// (`Core::paths_of_other_libraries`).
    pub(crate) fn new(
        store: &Store,
        key: &str,
        device: &'d Ereader,
        others: HashSet<String>,
    ) -> ApiResult<SendPaths<'d>> {
        let mut own: HashMap<String, Vec<BookId>> = HashMap::new();
        for (book, path) in store.cache().live_device_paths(key).map_err(store_error)? {
            own.entry(fat_form(&path)).or_default().push(book);
        }
        Ok(SendPaths {
            device,
            own,
            others,
            given: HashSet::new(),
            folders: HashMap::new(),
        })
    }

    /// Notes that the send writes a book to `path`, its recorded path: a later book of the
    /// same send does not take it.
    pub(crate) fn keep(&mut self, path: &str) {
        self.given.insert(fat_form(path));
    }

    /// The path where the send writes `book`: its default path `path` if it is free, else
    /// the first free numbered path ([`numbered_path`]). The send keeps the path
    /// ([`SendPaths::keep`]). A folder of the device that does not read stops the send with
    /// its fault ([`SendPaths::on_device`]).
    pub(crate) fn free(&mut self, book: BookId, path: String) -> ApiResult<Chosen> {
        let mut chosen = path.clone();
        let mut unknown = Vec::new();
        let mut n = 2;
        while self.taken(book, &chosen)? {
            if self.only_on_device(&chosen) {
                unknown.push(chosen.clone());
            }
            chosen = numbered_path(&path, n);
            n += 1;
        }
        self.keep(&chosen);
        Ok(Chosen {
            path: chosen,
            unknown,
        })
    }

    /// True if no library records the path `candidate` and no book of the send takes it:
    /// only a file of the device can take it ([`SendPaths::taken`]).
    fn only_on_device(&self, candidate: &str) -> bool {
        let form = fat_form(candidate);
        !self.given.contains(&form) && !self.others.contains(&form) && !self.own.contains_key(&form)
    }

    /// True if `candidate` names the file of another book: a path that a book before it in
    /// this send takes, a path that another library of the Mac records for the device, a
    /// path that this library records for another book (a second book with the same title
    /// and first author), or a file on the device that this library does not record for
    /// `book` (a book of a library that forgot it, or a file that the user copied).
    fn taken(&mut self, book: BookId, candidate: &str) -> ApiResult<bool> {
        let form = fat_form(candidate);
        if self.given.contains(&form) || self.others.contains(&form) {
            return Ok(true);
        }
        match self.own.get(&form) {
            Some(books) => Ok(books.iter().any(|&owner| owner != book)),
            None => self.on_device(candidate),
        }
    }

    /// True if a file or a folder of the device has the path `candidate`. The folder of
    /// the path is found as the FAT volume finds it, in any Unicode form and letter case
    /// ([`stored_path`]), and its names are compared in their [`fat_form`]. The write
    /// finds a file in the same way (`ryn_device::files::found_device_file`), so the check
    /// and the write name the same file: on a file system that compares names byte for
    /// byte (the copy of the device on the server of another computer), a folder `books`
    /// holds the files of `Books/`. A folder of the path that does not read is the error:
    /// the check never takes it as a folder without the file, or the send would write over
    /// a file that it cannot see (`docs/storage.md`, "Faults of the computer").
    fn on_device(&mut self, candidate: &str) -> ApiResult<bool> {
        let Some((Some(root), relative)) = self.device.split_key(candidate) else {
            return Ok(false);
        };
        if !is_inside(root, relative) {
            return Ok(false);
        }
        let (folder, name) = relative.rsplit_once('/').unwrap_or(("", relative));
        let prefix = fat_form(&candidate[..candidate.len() - name.len()]);
        if !self.folders.contains_key(&prefix) {
            let dir = if folder.is_empty() {
                Some(root.clone())
            } else {
                stored_path_checked(root, folder).map_err(device_error)?
            };
            let names = match dir {
                Some(dir) => fat_names_checked(&dir).map_err(device_error)?,
                None => HashSet::new(),
            };
            self.folders.insert(prefix.clone(), names);
        }
        Ok(self
            .folders
            .get(&prefix)
            .is_some_and(|names| names.contains(&fat_form(name))))
    }
}
