//! "Send to device" for an Android Tolino: the reading EPUB of each book, with the details
//! of the library in its package, goes into `Books/`, and a book of a shelf into the folder
//! of the shelf, `Books/<shelf>/`, on a firmware that makes a collection of it
//! (`docs/devices/kobo.md`, "The Android Tolinos"). Every firmware finds a book in
//! `Books/`. The file stays an EPUB, as the library has it after the details go in. A book
//! without an EPUB goes as its PDF, as the library has it. A Tolino reads EPUB, PDF, and
//! TXT, and a library book has no TXT file. A Tolino reads no MOBI, no KEPUB, and no comic
//! archive.
//!
//! The folders go one way. The device keeps its collections inside the device, so a
//! collection of the device never comes to Readwyn, and Readwyn never changes a collection.

use ryn_text::text;
use std::path::PathBuf;

use ryn_api::{ApiResult, BookId, Format, LibraryId, SendReport};
use ryn_device::android_tolino::{self, AndroidTolino};
use ryn_store::Event;

use crate::ereader::Ereader;
use crate::send_paths::{Chosen, SendPaths};
use crate::{DeviceSync, device_sync, store_error};

/// The file of a book that the send writes.
enum Source {
    /// The reading EPUB, which gets the details of the library.
    Epub {
        path: PathBuf,
        details: Box<ryn_formats::PackageDetails>,
    },
    /// A PDF, as it is.
    Pdf(PathBuf),
}

impl Source {
    fn extension(&self) -> &'static str {
        // Not UI text: the extensions of the files of the device.
        match self {
            Source::Epub { .. } => "epub",
            Source::Pdf(_) => "pdf",
        }
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        match self {
            // A panic of the rebuild on a bad EPUB fails that book only (`docs/security.md`).
            Source::Epub { path, details } => {
                std::panic::catch_unwind(|| ryn_kobo::kepubify::device_book(path, false, details))
                    .unwrap_or_else(|_| Err(text!("core-kindle-converter-failed").to_owned()))
            }
            // A blob that is a link, a pipe, or a device is not read (`crate::blobs`).
            Source::Pdf(path) => crate::blobs::read(path).map_err(|e| e.message),
        }
    }
}

/// A book that the send writes, planned with the store held.
struct Planned {
    book: BookId,
    source: Source,
    /// The path that the log records for the book on the device.
    recorded: Option<String>,
    path: Chosen,
}

enum Step {
    Skip(BookId, String),
    Send(Box<Planned>),
}

/// The folder of the shelves of `shelves` in `Books/` for a send: the folder of the first
/// shelf in the order of the names that makes a collection
/// ([`android_tolino::shelf_folder`]). `None` if the firmware makes no collection of a
/// folder, or does not tell its version (no `device.xml`, or a version that is not a list
/// of numbers): then the book goes into `Books/`. This is the safe choice: every firmware
/// finds a book there, and the device of an old firmware would show a book in a folder only
/// in the list of its files. The reason of "Shelves as collections" then tells why
/// (`crate::tolino::unavailable`).
fn shelf_of(tolino: &AndroidTolino, shelves: &[String]) -> Option<String> {
    if tolino.takes_shelves() != Some(true) {
        return None;
    }
    let mut sorted: Vec<&String> = shelves.iter().collect();
    sorted.sort();
    sorted
        .into_iter()
        .find_map(|shelf| android_tolino::shelf_folder(shelf))
}

impl DeviceSync<'_> {
    /// Sends books to an Android Tolino. A comic is skipped with `core-tolino-no-comics`,
    /// and a book without an EPUB and without a PDF with `core-tolino-no-file`. The device
    /// gets its ID at the first send, as a Kobo
    /// does. A book with a usable recorded path stays at that path, also if its shelves
    /// changed: the device loses the reading state of a book whose file moves. The store is
    /// held only to plan the sends and to record the paths, as for a Kindle
    /// (`Core::send_to_kindle`).
    pub(crate) fn send_to_tolino(
        &self,
        library: &LibraryId,
        books: &[BookId],
        tolino: &AndroidTolino,
        device: &Ereader,
    ) -> ApiResult<SendReport> {
        let others = self.paths_of_other_libraries(library, device)?;
        let (key, steps) = ryn_host::with_store(self.host, library, |store| {
            let key = device_sync::identify(store, device)?;
            let mut steps = Vec::with_capacity(books.len());
            let mut paths = SendPaths::new(store, &key, device, others)?;
            for &book in books {
                let detail = self.host.detail(store, book)?;
                if detail.comic_file().is_some() {
                    steps.push(Step::Skip(book, text!("core-tolino-no-comics").to_owned()));
                    continue;
                }
                let source = match detail.reading_epub() {
                    Some(epub) => Source::Epub {
                        path: epub.path.clone(),
                        details: Box::new(crate::send_to_device::package_details(&detail)),
                    },
                    None => match detail.files.iter().find(|f| f.format == Format::Pdf) {
                        Some(pdf) => Source::Pdf(pdf.path.clone()),
                        None => {
                            steps.push(Step::Skip(book, text!("core-tolino-no-file").to_owned()));
                            continue;
                        }
                    },
                };
                let extension = format!(".{}", source.extension());
                let recorded = store.cache().device_path(book, &key).map_err(store_error)?;
                // A recorded path that leaves the device gives way to the default path
                // (`docs/security.md`). So does a path of another form, or outside
                // `Books/` (a book that a sync matched in `Downloads/`): the sync records
                // the path of every book that it matches, and the write would replace that
                // file. That file stays.
                let usable = recorded.clone().filter(|p| {
                    device.is_safe_key(p)
                        && crate::ereader::has_form(p, &extension)
                        && android_tolino::is_books_path(p)
                });
                let path = match usable {
                    Some(recorded) => {
                        paths.keep(&recorded);
                        Chosen {
                            path: recorded,
                            unknown: Vec::new(),
                        }
                    }
                    None => {
                        let shelf = shelf_of(tolino, &detail.row.shelves);
                        let default = android_tolino::device_path(
                            &detail.row.title,
                            &detail.row.authors,
                            source.extension(),
                            shelf.as_deref(),
                        );
                        paths.free(book, default)?
                    }
                };
                if !device.is_safe_key(&path.path) {
                    steps.push(Step::Skip(book, text!("core-kindle-link-out").to_owned()));
                    continue;
                }
                steps.push(Step::Send(Box::new(Planned {
                    book,
                    source,
                    recorded,
                    path,
                })));
            }
            Ok((key, steps))
        })?;
        let mut report = SendReport::default();
        let mut events = Vec::new();
        // One finder for the writes of all the books: each folder of the device is read
        // once, and the finder learns each file that the send writes (`docs/security.md`).
        let mut finder = ryn_device::files::FileFinder::new();
        for step in steps {
            let planned = match step {
                Step::Skip(book, reason) => {
                    report.skipped.push((book, reason));
                    continue;
                }
                Step::Send(planned) => planned,
            };
            let book = planned.book;
            // A file that no library records, with the bytes of the book, is the file of the
            // book that an earlier send wrote: the write writes nothing there, and the send
            // records the path (`Chosen::for_bytes`).
            let written = planned.source.bytes().and_then(|bytes| {
                let path = planned
                    .path
                    .clone()
                    .for_bytes(device, &bytes)
                    .map_err(|e| e.message)?;
                tolino
                    .write_book_with(&bytes, &path, &mut finder)
                    .map(|wrote| (wrote, path))
                    .map_err(|e| crate::ereader::device_error(e).message)
            });
            let path = match written {
                Ok((true, path)) => {
                    report.copied.push(book);
                    path
                }
                Ok((false, path)) => {
                    report.already_on_device.push(book);
                    path
                }
                Err(e) => {
                    report.skipped.push((book, e));
                    continue;
                }
            };
            if planned.recorded.as_deref() != Some(path.as_str()) {
                events.push(Event::DevicePathSet {
                    book,
                    device: key.clone(),
                    path: Some(path),
                });
            }
        }
        if !events.is_empty() {
            ryn_host::with_store(self.host, library, |store| {
                ryn_host::store::append(store, events)
            })?;
        }
        Ok(report)
    }
}
