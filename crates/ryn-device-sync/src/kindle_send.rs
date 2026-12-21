//! "Send to device" for a Kindle: the reading EPUB of each book becomes a MOBI 6 book in
//! `documents/`.

use ryn_text::text;
use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, BookId, DeviceOptions, KindleContentType, LibraryId, SendReport};
use ryn_kindle::KindleDevice;
use ryn_store::Event;

use crate::ereader::Ereader;
use crate::send_paths::{Chosen, SendPaths};
use crate::{DeviceSync, device_sync, store_error};

/// The creation time of a MOBI header: seconds since 1970 in a `u32`.
fn mobi_created(added: ryn_api::Timestamp) -> u32 {
    u32::try_from((added.0 / 1000).max(0)).unwrap_or(u32::MAX)
}

/// The content type of the MOBI books (EXTH 501) that a send writes to `kindle`: the
/// setting "Send Kindle books as" of `options`. "Books" (the default) writes `EBOK`, and the
/// Kindle lists the book under "Books". "Personal documents" writes `PDOC`, and the Kindle
/// lists the book under "Documents". Under both, the Kindle shows the cover image in the
/// file, because Readwyn writes no ASIN (no EXTH 504 and no EXTH 113). A computer cannot
/// write `system/thumbnails` over MTP, and Readwyn writes none over USB either. No device
/// confirmed the cover on its screen.
///
/// Each Kindle takes the setting, over USB and over MTP. A rule of a firmware line goes
/// here. A change of the setting does not change the books on the Kindle. The content type
/// changes only the four bytes of EXTH 501, so the next send of a book writes the file again
/// at its recorded path, because the bytes differ. The base name stays, so the files beside
/// the book stay. A send of a book whose record a fault took finds its file only by the same
/// bytes ([`Chosen::for_bytes`]): after a change of the setting, the old file has other
/// bytes, so the send writes the book at the next free path.
pub(crate) fn content_type_for(
    _kindle: &KindleDevice,
    options: &DeviceOptions,
) -> KindleContentType {
    options.kindle_content_type
}

/// The MOBI 6 book of the EPUB `path`. The header takes the title, the authors, and the
/// language from the library, not from the EPUB. So a send after "Edit details" writes a
/// new file with the new details, at the recorded path. The files of the reading state (the
/// `.sdr` folder) belong to the base name of the file, which stays, and the positions count
/// the bytes of the text, which the details do not change. A MOBI 6 book has no field for
/// the series; the send writes no publisher and no description.
fn mobi_of(
    path: &Path,
    detail: &ryn_api::BookDetail,
    content_type: KindleContentType,
) -> Result<Vec<u8>, String> {
    let row = &detail.row;
    let meta = ryn_convert::MobiMeta {
        title: row.title.clone(),
        authors: row.authors.clone(),
        language: row.languages.first().cloned(),
        uid: (row.id.0 & 0xFFFF_FFFF) as u32,
        created: mobi_created(row.date_added),
        asin: None,
        publisher: None,
        description: None,
        content_type,
    };
    // A blob that is a link, a pipe, or a device is not read (`crate::blobs`).
    let epub = crate::blobs::read(path).map_err(|e| e.message)?;
    ryn_convert::epub_bytes_to_mobi6(&epub, &meta)
        .map(|out| out.bytes)
        .map_err(|e| match e {
            // The EPUB is a file of the library on the Mac: a fault of it (a folder that is
            // gone, a disk that cannot read the file) gives the message of its fault
            // (`docs/storage.md`, "Faults of the computer").
            ryn_convert::ConvertError::Io(error) => ryn_api::fault::io_error(path, &error).message,
            other => ryn_host::convert::epub_error_message(&other),
        })
}

/// The MOBI 6 book of [`mobi_of`], or the reason that it failed. A panic of the
/// converter on a bad EPUB fails that book only (`docs/security.md`).
fn contained_mobi(
    path: &Path,
    detail: &ryn_api::BookDetail,
    content_type: KindleContentType,
) -> Result<Vec<u8>, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        mobi_of(path, detail, content_type)
    }))
    .unwrap_or_else(|_| Err(text!("core-kindle-converter-failed").to_owned()))
}

/// A book that "Send to device" writes, planned with the store held.
struct Planned {
    book: BookId,
    detail: ryn_api::BookDetail,
    epub: PathBuf,
    /// The path that the log records for the book on the device.
    recorded: Option<String>,
    /// The path that the book is written to, and the paths before it that only a file that
    /// no library records takes ([`crate::send_paths::Chosen`]).
    path: Chosen,
}

enum Step {
    Skip(BookId, String),
    Send(Box<Planned>),
}

impl DeviceSync<'_> {
    /// Sends books to a Kindle. A Kindle does not read EPUB over USB, so each book goes as
    /// a MOBI 6 book of its reading EPUB. A comic or a book without an EPUB is skipped with
    /// the reason, which the notice of the send gives. The device gets its ID at the first
    /// send, as a Kobo does. The store is held only to plan the sends and to record the
    /// paths: the MOBI 6 conversion and the writes run without it, so that a slow or bad
    /// EPUB does not block or poison the library (`docs/security.md`).
    pub(crate) fn send_to_kindle(
        &self,
        library: &LibraryId,
        books: &[BookId],
        kindle: &KindleDevice,
        device: &Ereader,
        options: &DeviceOptions,
    ) -> ApiResult<SendReport> {
        let content_type = content_type_for(kindle, options);
        let others = self.paths_of_other_libraries(library, device)?;
        let (key, steps) = ryn_host::with_store(self.host, library, |store| {
            let key = device_sync::identify(store, device)?;
            let mut steps = Vec::with_capacity(books.len());
            let mut paths = SendPaths::new(store, &key, device, others)?;
            for &book in books {
                let detail = self.host.detail(store, book)?;
                if detail.comic_file().is_some() {
                    steps.push(Step::Skip(book, text!("core-kindle-no-comics").to_owned()));
                    continue;
                }
                let Some(epub) = detail.reading_epub().map(|file| file.path.clone()) else {
                    steps.push(Step::Skip(book, text!("core-book-no-epub").to_owned()));
                    continue;
                };
                let recorded = store.cache().device_path(book, &key).map_err(store_error)?;
                // A recorded path that leaves the device (a `..` part, or a symbolic link
                // on the way) gives way to the default path (`docs/security.md`). So does
                // a path of another form than MOBI: the sync records the path of every book
                // that it matches, also a PDF, an AZW3, or a KFX file of the book, and the
                // write would replace that file. That file stays on the Kindle.
                let usable = recorded
                    .clone()
                    .filter(|p| device.is_safe_key(p) && crate::ereader::has_form(p, ".mobi"));
                let path = match usable {
                    Some(recorded) => {
                        paths.keep(&recorded);
                        Chosen {
                            path: recorded,
                            unknown: Vec::new(),
                        }
                    }
                    None => paths.free(
                        book,
                        ryn_kindle::device_path(&detail.row.title, &detail.row.authors),
                    )?,
                };
                if !device.is_safe_key(&path.path) {
                    steps.push(Step::Skip(book, text!("core-kindle-link-out").to_owned()));
                    continue;
                }
                steps.push(Step::Send(Box::new(Planned {
                    book,
                    detail,
                    epub,
                    recorded,
                    path,
                })));
            }
            Ok((key, steps))
        })?;
        let mut report = SendReport::default();
        let mut events = Vec::new();
        // One finder for the writes of all the books: each folder of the Kindle is read once,
        // and the finder learns each file that the send writes (`docs/security.md`).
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
            let written =
                contained_mobi(&planned.epub, &planned.detail, content_type).and_then(|bytes| {
                    let path = planned
                        .path
                        .clone()
                        .for_bytes(device, &bytes)
                        .map_err(|e| e.message)?;
                    kindle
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

#[cfg(test)]
#[path = "kindle_send_created_time_fits_the_header_tests.rs"]
mod kindle_send_created_time_fits_the_header_tests;
