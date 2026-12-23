//! "Import from <e-reader>": the books of an e-reader that the library does not have, and
//! the import of the chosen ones.
//!
//! The import only reads the e-reader. It has no probe of [`crate::fault_probe`]: that probe
//! makes a file on the e-reader. For each book it copies the file to a folder of the cache on
//! this computer, checks the copy, and gives it to "Add books". So a cable that the user
//! pulls leaves a whole library: a part of a file never reaches it. "Add books" keeps its own
//! rule of the books that the library has already.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ryn_text::text;

use ryn_api::fault::Fault;
use ryn_api::{
    AddReport, ApiError, ApiResult, CalibreDeviceBook, CannotImport, DeviceBookFacts,
    DeviceImportBook, DeviceImportBooks, DeviceImportLook, DeviceImportReport, Format, ImportStep,
    JobDevice, JobState, LibraryId,
};
use ryn_device::calibre::{CalibreEntry, CalibreIndex, match_books};
use ryn_device::files::{FileFinder, open_device_file, sanitize_component, storage_path};
use ryn_device::{DeviceBook, MAX_BOOK_SIZE};
use ryn_host::jobs::{OnCaller, run_on_caller};
use ryn_kobo::store_books::StoreFile;
use ryn_parse::clean::clean_value;

use crate::ereader::{Ereader, device_error};
use crate::{DeviceSync, device_sync, devices};

/// The folder in the cache folder of the app that holds the copies of the books of a
/// running import, in one folder with a temporary name for each import.
// Not UI text: the name of a folder.
pub const STAGING_FOLDER: &str = "Device import";

/// A book of the e-reader, as the import sees it.
struct Listed {
    book: DeviceImportBook,
    facts: DeviceBookFacts,
    /// The path below the root of the main storage of a book of the Kobo store, whose folder
    /// is hidden. `None` for a book whose key is a path of a file that the user sees.
    store_path: Option<String>,
}

/// What the import tells the caller, and asks it, before each step.
pub trait ImportWatch {
    /// False if the user stopped the import.
    fn go_on(&self) -> bool;
    /// The import starts the book `title` after `done` books.
    fn book(&self, done: u32, title: &str, step: ImportStep);
}

/// What an import from an e-reader needs to start again in another core: nothing can give it
/// the e-reader, so a job of an import has no such work and ends when its core gives up the
/// libraries.
pub enum Work {}

/// The job of an import, as the list of the host has it.
pub type Slot = ryn_host::jobs::Slot<Work>;

/// Finds the books of a library: for the key of an e-reader and the facts of its books, true
/// for each book that the library has.
pub type Matches<'a> = dyn Fn(&str, &[DeviceBookFacts]) -> ApiResult<Vec<bool>> + 'a;

/// The box of the small picture of a cover in the list, at Retina scale.
pub const COVER_BOX: ryn_host::config::ThumbBox = ryn_host::config::ThumbBox {
    width: 90,
    height: 132,
};

/// The job of an import, as the watch of it.
struct JobWatch<'a>(&'a Slot);

impl ImportWatch for JobWatch<'_> {
    fn go_on(&self) -> bool {
        self.0.go_on()
    }

    fn book(&self, done: u32, title: &str, step: ImportStep) {
        self.0.update(|job| {
            job.done = done;
            job.percent = percent(done, job.total);
            job.current = Some(title.to_owned());
            job.step = Some(step);
        });
    }
}

fn percent(done: u32, total: u32) -> u8 {
    let share = u64::from(done) * 100 / u64::from(total.max(1));
    share.min(100) as u8
}

/// Why a file did not reach the folder of the import.
enum Failed {
    /// This book cannot come in.
    Book(CannotImport),
    /// The whole import stops: the e-reader left, or this computer cannot keep the copy.
    Import(ApiError),
}

/// The reason of a book file by its size on the e-reader: `None` if it is not there. The app
/// reads no book larger than [`MAX_BOOK_SIZE`], and the import holds a book of an MTP device
/// in memory.
fn unread_size(size: Option<u64>) -> Option<CannotImport> {
    match size {
        None => Some(CannotImport::Gone),
        Some(size) if size > MAX_BOOK_SIZE => Some(CannotImport::Damaged),
        Some(_) => None,
    }
}

/// The reason of a book file by its name: a format that the app does not read.
fn unread_format(key: &str) -> Option<CannotImport> {
    let name = key.rsplit('/').next().unwrap_or(key);
    let extension = name.rsplit_once('.').map(|(_, e)| e).unwrap_or_default();
    if extension.eq_ignore_ascii_case("kepub") || Format::from_extension(extension).is_some() {
        return None;
    }
    Some(CannotImport::Format(shown_extension(extension)))
}

/// An extension as the list shows it: "TXT". The name comes from the e-reader.
fn shown_extension(extension: &str) -> String {
    clean_value(extension)
        .unwrap_or_default()
        .chars()
        .take(12)
        .collect::<String>()
        .to_uppercase()
}

/// Checks the whole file at `file` before "Add books" gets it. `name` is the file name on the
/// e-reader. A parser that panics on a bad file gives a damaged file (`docs/security.md`).
fn check(file: &Path, name: &str) -> Result<Format, CannotImport> {
    ryn_host::contained(|| {
        if !ryn_formats::has_book_signature(file).unwrap_or(false) {
            return Err(unread_format(name).unwrap_or(CannotImport::Damaged));
        }
        let format = ryn_formats::detect_format(file).ok_or(CannotImport::Damaged)?;
        match ryn_formats::is_protected(file, format) {
            Ok(false) => Ok(format),
            Ok(true) => Err(CannotImport::Protected),
            Err(_) => Err(CannotImport::Damaged),
        }
    })
    .unwrap_or(Err(CannotImport::Damaged))
}

/// The device book of the facts `facts`, for the match with a library.
fn device_book(facts: &DeviceBookFacts) -> DeviceBook {
    let (path, on_card) = match facts.key.strip_prefix("card:") {
        Some(path) => (path, true),
        None => (facts.key.as_str(), false),
    };
    DeviceBook {
        path: path.to_owned(),
        on_card,
        title: facts.title.clone(),
        attribution: facts.author.clone(),
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: String::new(),
    }
}

impl DeviceSync<'_> {
    /// True if the e-reader at `mount` is no longer there. It only reads.
    fn left(&self, mount: &Path) -> bool {
        std::fs::read_dir(mount).is_err() || self.ereader_at(mount).is_err()
    }

    /// `error`, or the fault "the e-reader left" if it is no longer at `mount`.
    fn refine_read(&self, mount: &Path, error: ApiError) -> ApiError {
        if self.left(mount) {
            Fault::DeviceGone.error()
        } else {
            error
        }
    }

    /// Every book of the e-reader at `mount`.
    fn listed(&self, mount: &Path) -> ApiResult<(Ereader, Vec<Listed>)> {
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        let found = self
            .listed_on(&device)
            .map_err(|e| self.refine_read(mount, e))?;
        Ok((device, found))
    }

    fn listed_on(&self, device: &Ereader) -> ApiResult<Vec<Listed>> {
        let entries = device.calibre_books();
        let calibre = CalibreIndex::new(&entries);
        // One finder for the list: each folder of the e-reader is read once
        // (`docs/security.md`).
        let mut finder = FileFinder::new();
        let mut found = Vec::new();
        for book in device.list_books()? {
            let key = book.key();
            let file = device.file_of_checked_with(&key, &mut finder)?;
            let size = file.and_then(|file| self.size_of(device.mount(), &key, &file));
            let calibre = calibre.get(book.on_card, &book.path);
            found.push(Listed {
                facts: DeviceBookFacts {
                    key: key.clone(),
                    title: book.title.clone(),
                    author: book.attribution.clone(),
                    calibre: calibre.map(|entry| CalibreDeviceBook {
                        uuid: entry.uuid.clone(),
                        id: entry.application_id,
                        title: entry.title.clone(),
                        authors: entry.authors.clone(),
                    }),
                },
                book: DeviceImportBook {
                    title: devices::book_title(&book.title, &book.path),
                    author: book.attribution.as_deref().and_then(clean_value),
                    size,
                    percent_read: book.percent_read,
                    cannot: unread_size(size).or_else(|| unread_format(&key)),
                    key,
                },
                store_path: None,
            });
        }
        if let Ereader::Kobo(kobo) = device {
            for book in kobo.store_books().map_err(device_error)? {
                let size = storage_path(&kobo.mount, &book.path)
                    .ok()
                    .and_then(|file| std::fs::metadata(file).ok())
                    .map(|meta| meta.len());
                found.push(Listed {
                    facts: DeviceBookFacts {
                        key: book.path.clone(),
                        title: book.title.clone(),
                        author: book.attribution.clone(),
                        calibre: None,
                    },
                    book: DeviceImportBook {
                        key: book.path.clone(),
                        title: devices::book_title(&book.title, &book.path),
                        author: book.attribution.as_deref().and_then(clean_value),
                        size,
                        percent_read: book.percent_read,
                        cannot: match book.file {
                            StoreFile::Here => unread_size(size),
                            StoreFile::Protected => Some(CannotImport::Protected),
                            StoreFile::Cloud => Some(CannotImport::Cloud),
                            StoreFile::Gone => Some(CannotImport::Gone),
                        },
                    },
                    store_path: Some(book.path),
                });
            }
        }
        // First the books that can come in, and by title: the order of the list.
        found.sort_by_cached_key(|l| (l.book.cannot.is_some(), l.book.title.to_lowercase()));
        Ok(found)
    }

    /// The size of a book file. The mirror of an MTP device holds only a part of it.
    fn size_of(&self, mount: &Path, key: &str, file: &Path) -> Option<u64> {
        let mtp = &self.host.device_sync_fields().mtp;
        match mtp.file_size(mount, key) {
            Some((size, _)) => Some(size),
            None => std::fs::symlink_metadata(file).ok().map(|m| m.len()),
        }
    }

    /// The books of the e-reader at `mount` that a library does not have. `matches` gives,
    /// for the key of the e-reader (empty if it has none) and the facts of each book, true
    /// for a book of the library: the library can be on another computer.
    pub fn import_books(
        &self,
        mount: &Path,
        matches: &Matches<'_>,
    ) -> ApiResult<DeviceImportBooks> {
        let (device, found) = self.listed(mount)?;
        let (facts, books): (Vec<_>, Vec<_>) = found.into_iter().map(|l| (l.facts, l.book)).unzip();
        let known = matches(&device.key().unwrap_or_default(), &facts)?;
        let mut out = DeviceImportBooks::default();
        for (index, book) in books.into_iter().enumerate() {
            if known.get(index).copied().unwrap_or(false) {
                out.in_library += 1;
            } else {
                out.books.push(book);
            }
        }
        Ok(out)
    }

    /// For each book of `books`, true if `library` has it, by the match of the sync
    /// (`match_books`). `key` is the key of the e-reader.
    pub fn book_matches(
        &self,
        library: &LibraryId,
        key: &str,
        books: &[DeviceBookFacts],
    ) -> ApiResult<Vec<bool>> {
        let device_books: Vec<DeviceBook> = books.iter().map(device_book).collect();
        let calibre: Vec<CalibreEntry> = books
            .iter()
            .zip(&device_books)
            .filter_map(|(facts, book)| {
                let entry = facts.calibre.as_ref()?;
                Some(CalibreEntry {
                    lpath: book.path.clone(),
                    on_card: book.on_card,
                    uuid: entry.uuid.clone(),
                    application_id: entry.id,
                    title: entry.title.clone(),
                    authors: entry.authors.clone(),
                })
            })
            .collect();
        let library_books = ryn_host::with_store(self.host, library, |store| {
            device_sync::library_books(store, key)
        })?;
        let matched: HashSet<String> = match_books(&device_books, &library_books, &calibre)
            .iter()
            .map(|(_, book)| book.key())
            .collect();
        Ok(books.iter().map(|b| matched.contains(&b.key)).collect())
    }

    /// [`DeviceSync::import`] as a job on the thread of the call: the list of the jobs shows
    /// its progress, and a stop of the job stops the import.
    pub fn import_as_job(
        &self,
        library: &LibraryId,
        mount: &Path,
        keys: &[String],
        add: &dyn Fn(&[PathBuf]) -> ApiResult<AddReport>,
    ) -> ApiResult<DeviceImportReport> {
        let device = self.device_info(self.ereader_at(mount)?);
        let known = self.known_devices_of_libraries().unwrap_or_default();
        let known = known.iter().find(|k| Some(&k.key) == device.key.as_ref());
        let name = device.shown_name(None, known);
        let total = u32::try_from(keys.len()).unwrap_or(u32::MAX);
        let slot = self.host.import_job(library, total)?;
        let _running = OnCaller(slot.clone());
        slot.update(|job| job.device = Some(JobDevice { name, here: true }));
        // A panic fails the job (`run_on_caller`), and leaves this error.
        let mut result = Err(ApiError::other(text!("core-reader-failed")));
        run_on_caller(&slot, |slot| {
            result = self.import(mount, keys, &JobWatch(slot), add);
            match &result {
                Ok(report) => {
                    slot.update(|job| {
                        job.done = u32::try_from(report.in_library()).unwrap_or(u32::MAX);
                        job.percent = percent(job.done, job.total);
                        job.problem_books =
                            u32::try_from(report.not_imported.len()).unwrap_or(u32::MAX);
                    });
                    let state = match (report.stopped, &report.fault) {
                        (true, _) => JobState::Stopped,
                        (false, Some(_)) => JobState::Failed,
                        (false, None) => JobState::Done,
                    };
                    slot.finish(state, report.fault.clone());
                }
                Err(error) => slot.finish(JobState::Failed, Some(error.message.clone())),
            }
        });
        result
    }

    /// The looks of the books `keys` ([`DeviceSync::import_looks`]), each cover as a small
    /// picture in the cache of the app.
    pub fn import_looks_with_covers(
        &self,
        mount: &Path,
        keys: &[String],
    ) -> ApiResult<Vec<DeviceImportLook>> {
        let looks = self.import_looks(mount, keys)?;
        let folder = self.covers_folder();
        Ok(looks
            .into_iter()
            .map(|(cannot, cover)| DeviceImportLook {
                cannot,
                cover: cover.and_then(|cover| self.small_cover(&folder, &cover)),
            })
            .collect())
    }

    /// The folder of the small pictures of this process. The next start of the app removes it.
    fn covers_folder(&self) -> PathBuf {
        let folder = &self.host.device_sync_fields().import_covers;
        folder
            .get_or_init(|| {
                let root = self.host.paths().cache_root.join(STAGING_FOLDER);
                // Not UI text: the name of a folder.
                root.join(ryn_api::fs_temp::temporary_name("covers"))
            })
            .clone()
    }

    /// The small picture of `cover` in `folder`. A cover that does not decode gives none.
    fn small_cover(&self, folder: &Path, cover: &ryn_formats::Cover) -> Option<PathBuf> {
        use std::hash::{Hash, Hasher};
        std::fs::create_dir_all(folder).ok()?;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        cover.bytes.hash(&mut hasher);
        // Not UI text: the name of a file.
        let name = format!("{:016x}-whole", hasher.finish());
        let whole = folder.join(name);
        std::fs::write(&whole, &cover.bytes).ok()?;
        let small = ryn_covers::checked_thumbnail(folder, &whole, COVER_BOX);
        if small.as_deref() != Some(whole.as_path()) {
            let _ = std::fs::remove_file(&whole);
        }
        small
    }

    /// Whether each book of `keys` can come in, with the bytes and the extension of its
    /// cover, in the order of `keys`. A key that names no book of the e-reader is a book that
    /// is gone. The mirror of an MTP device holds only a part of a book: such a book gives
    /// nothing here, and the import checks the whole file.
    pub fn import_looks(
        &self,
        mount: &Path,
        keys: &[String],
    ) -> ApiResult<Vec<(Option<CannotImport>, Option<ryn_formats::Cover>)>> {
        let device = self.ereader_at(mount)?;
        let mut finder = FileFinder::new();
        let mut looks = Vec::with_capacity(keys.len());
        for key in keys {
            let mtp = &self.host.device_sync_fields().mtp;
            if mtp
                .file_size(mount, key)
                .is_some_and(|(_, partial)| partial)
            {
                looks.push((None, None));
                continue;
            }
            let store = key.starts_with('.').then_some(key.as_str());
            let file = match device_file(&device, key, store, &mut finder) {
                Ok(Some(file)) if open_device_file(&file).is_ok() => file,
                Ok(_) => {
                    if self.left(mount) {
                        return Err(Fault::DeviceGone.error());
                    }
                    looks.push((Some(CannotImport::Gone), None));
                    continue;
                }
                Err(error) => return Err(self.refine_read(mount, error)),
            };
            let look = match check(&file, key) {
                Err(cannot) => (Some(cannot), None),
                Ok(format) => {
                    match ryn_host::contained(|| ryn_formats::read_metadata(&file, format)) {
                        Some(Ok(metadata)) => (None, metadata.cover),
                        Some(Err(_)) | None => (Some(CannotImport::Damaged), None),
                    }
                }
            };
            // A read that failed because the e-reader left says nothing about the book.
            if look.0.is_some() && self.left(mount) {
                return Err(Fault::DeviceGone.error());
            }
            looks.push(look);
        }
        Ok(looks)
    }

    /// Brings the books `keys` of the e-reader at `mount` into a library, one at a time:
    /// `add` is "Add books" of that library. `watch` gets each step and can stop the import.
    /// An error comes only before the first book; a fault after it is in the report, with the
    /// books that are in.
    pub fn import(
        &self,
        mount: &Path,
        keys: &[String],
        watch: &dyn ImportWatch,
        add: &dyn Fn(&[PathBuf]) -> ApiResult<AddReport>,
    ) -> ApiResult<DeviceImportReport> {
        // Only a book of the list of the e-reader comes in: no key of a caller names another
        // file.
        let (device, found) = self.listed(mount)?;
        let mut by_key: HashMap<String, Listed> =
            found.into_iter().map(|l| (l.book.key.clone(), l)).collect();
        let mut done = 0;
        let mut out = DeviceImportReport {
            total: u32::try_from(keys.len()).unwrap_or(u32::MAX),
            ..DeviceImportReport::default()
        };
        let staging = self.staging_folder()?;
        let mut finder = FileFinder::new();
        for key in keys {
            if !watch.go_on() {
                out.stopped = true;
                break;
            }
            let Some(listed) = by_key.remove(key) else {
                out.not_imported.push((key.clone(), CannotImport::Gone));
                done += 1;
                continue;
            };
            let title = listed.book.title.clone();
            watch.book(done, &title, ImportStep::Copying);
            let brought = match listed.book.cannot.clone() {
                Some(cannot) => Err(Failed::Book(cannot)),
                None => self
                    .stage(&device, &listed, &staging, done, &mut finder)
                    .and_then(|file| bring(&file, key, watch, (done, &title), add)),
            };
            match brought {
                Ok(report) => merge(&mut out, report, &title),
                Err(Failed::Book(cannot)) => out.not_imported.push((title, cannot)),
                Err(Failed::Import(error)) => {
                    out.fault = Some(error.message);
                    break;
                }
            }
            done += 1;
        }
        // A file that waits for the review stays; the next start of the app removes it.
        if out.report.review.is_empty() {
            let _ = ryn_api::fs_retry::remove_dir_all(&staging);
        }
        Ok(out)
    }

    /// A new folder for the copies of one import. The folders of processes that ended go
    /// first: a stop in the middle of an import leaves one.
    fn staging_folder(&self) -> ApiResult<PathBuf> {
        let root = self.host.paths().cache_root.join(STAGING_FOLDER);
        ryn_api::fs_temp::sweep_folders(&root);
        // Not UI text: the name of a folder.
        let folder = root.join(ryn_api::fs_temp::temporary_name("import"));
        std::fs::create_dir_all(&folder).map_err(|e| ryn_api::fault::io_error(&folder, &e))?;
        Ok(folder)
    }

    /// Copies the file of `listed` to a folder of its own in `staging`: two books can have one
    /// file name. The copy keeps the name of the file, which the library shows and which gives
    /// a book without a title its title.
    fn stage(
        &self,
        device: &Ereader,
        listed: &Listed,
        staging: &Path,
        number: u32,
        finder: &mut FileFinder,
    ) -> Result<PathBuf, Failed> {
        let mount = device.mount();
        let key = &listed.book.key;
        let file = device_file(device, key, listed.store_path.as_deref(), finder)
            .map_err(|e| self.failed_read(mount, e, CannotImport::Damaged))?
            .ok_or_else(|| self.failed_read(mount, Fault::FileGone.error(), CannotImport::Gone))?;
        let folder = staging.join(number.to_string());
        let copy = folder.join(staged_name(listed));
        let local = |e: std::io::Error| Failed::Import(ryn_api::fault::io_error(&copy, &e));
        std::fs::create_dir_all(&folder).map_err(local)?;
        let mut out = std::fs::File::create(&copy).map_err(local)?;
        if self.holds_mtp_mirror(mount) {
            let bytes = self.mtp_file(mount, key)?;
            out.write_all(&bytes).map_err(local)?;
            return Ok(copy);
        }
        let read = |e: std::io::Error| {
            let error = ryn_api::fault::device_io_error(&file, &e);
            self.failed_read(mount, error, CannotImport::Damaged)
        };
        let mut source = open_device_file(&file).map_err(read)?;
        let size = source.metadata().map_err(read)?.len();
        if size > MAX_BOOK_SIZE {
            return Err(Failed::Book(CannotImport::Damaged));
        }
        let mut buffer = vec![0; COPY_BLOCK];
        let mut copied = 0;
        while copied < size {
            let n = source.read(&mut buffer).map_err(read)?;
            if n == 0 {
                break;
            }
            out.write_all(&buffer[..n]).map_err(local)?;
            copied += n as u64;
        }
        if copied != size {
            // Fewer bytes than the file has: never the whole book.
            return Err(self.failed_read(mount, Fault::DiskError.error(), CannotImport::Damaged));
        }
        out.flush().map_err(local)?;
        Ok(copy)
    }

    /// The whole file `key` of the MTP device at `mount`.
    fn mtp_file(&self, mount: &Path, key: &str) -> Result<Vec<u8>, Failed> {
        use ryn_mtp::MtpError;
        let mtp = &self.host.device_sync_fields().mtp;
        mtp.read_file(mount, key).map_err(|error| match error {
            MtpError::NotFound(_) => Failed::Book(CannotImport::Gone),
            MtpError::Refused(_) | MtpError::Other(_) => Failed::Book(CannotImport::Damaged),
            fault => Failed::Import(self.mtp_fault(mount, fault)),
        })
    }

    /// What a read of a file of the e-reader that failed with `error` does: the import stops
    /// if the e-reader left, else only this book stays out, for the reason `cannot`.
    fn failed_read(&self, mount: &Path, error: ApiError, cannot: CannotImport) -> Failed {
        if self.left(mount) {
            return Failed::Import(Fault::DeviceGone.error());
        }
        log::warn!("a book of an e-reader does not read: {}", error.message);
        Failed::Book(cannot)
    }
}

/// The bytes of one read of the copy of a book: between two reads, the copy of a large book
/// holds no more than this in memory.
const COPY_BLOCK: usize = 1 << 20;

/// The file of a book of the e-reader: of the Kobo store at `store`, else at `key`. `None` if
/// it is not there, or if a path leaves the e-reader.
fn device_file(
    device: &Ereader,
    key: &str,
    store: Option<&str>,
    finder: &mut FileFinder,
) -> ApiResult<Option<PathBuf>> {
    let Some(path) = store else {
        return device.file_of_checked_with(key, finder);
    };
    let below = path.strip_prefix(ryn_kobo::store_books::FOLDER);
    if !matches!(device, Ereader::Kobo(_)) || !below.is_some_and(|p| p.starts_with('/')) {
        return Ok(None);
    }
    Ok(storage_path(device.mount(), path)
        .ok()
        .filter(|file| file.is_file()))
}

/// The name of the copy of a book: the name of its file, or for a book of the Kobo store,
/// whose file has an ID as its name, its title and its author.
fn staged_name(listed: &Listed) -> String {
    let name = match (&listed.store_path, &listed.book.author) {
        (None, _) => listed
            .book
            .key
            .rsplit(['/', ':'])
            .next()
            .unwrap_or("book")
            .to_owned(),
        // Not UI text: the name of a file.
        (Some(_), Some(author)) => format!("{} - {author}.epub", listed.book.title),
        (Some(_), None) => format!("{}.epub", listed.book.title),
    };
    let (stem, extension) = name.rsplit_once('.').unwrap_or((&name, "epub"));
    // Not UI text: the name of a file.
    format!(
        "{}.{}",
        sanitize_component(stem),
        sanitize_component(extension)
    )
}

/// Checks the copy `file` and gives it to "Add books". `name` is the key of the book. The copy
/// goes away, unless it waits for the review.
fn bring(
    file: &Path,
    name: &str,
    watch: &dyn ImportWatch,
    (done, title): (u32, &str),
    add: &dyn Fn(&[PathBuf]) -> ApiResult<AddReport>,
) -> Result<AddReport, Failed> {
    let brought = check(file, name).map_err(Failed::Book).and_then(|format| {
        if !format.is_comic() && format != Format::Epub {
            watch.book(done, title, ImportStep::Converting(format));
        }
        let report = add(&[file.to_owned()]).map_err(Failed::Import)?;
        match report.failed.first() {
            // A fault of this computer meets each next book too.
            Some((_, reason)) if is_fault(reason) => Err(Failed::Import(ApiError::new(
                ryn_api::ErrorKind::Io,
                reason.clone(),
            ))),
            Some(_) => Err(Failed::Book(CannotImport::Damaged)),
            None => Ok(report),
        }
    });
    if !matches!(&brought, Ok(report) if !report.review.is_empty()) {
        let _ = std::fs::remove_file(file);
    }
    brought
}

/// Adds `report` of the book `title` to `out`.
fn merge(out: &mut DeviceImportReport, report: AddReport, title: &str) {
    let all = &mut out.report;
    all.added.extend(report.added);
    all.duplicates.extend(report.duplicates);
    all.review.extend(report.review);
    all.added_to.extend(report.added_to);
    if !report.skipped.is_empty() {
        // A comic without a page.
        out.not_imported
            .push((title.to_owned(), CannotImport::Damaged));
    }
}

/// True if `reason` is the message of a fault of the computer or of its connection, not of a
/// book: a full disk, a folder that is gone, a network that is lost.
fn is_fault(reason: &str) -> bool {
    Fault::ALL.iter().any(|fault| fault.message() == reason)
}

#[cfg(test)]
#[path = "device_import_tests.rs"]
mod tests;
