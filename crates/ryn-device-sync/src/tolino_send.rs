//! A Tolino reads EPUB, PDF, and TXT, but no MOBI, no KEPUB, and no comic archive.

use ryn_text::text;
use std::path::PathBuf;

use ryn_api::{ApiResult, BookId, Format, LibraryId, SendReport};
use ryn_device::android_tolino::{self, AndroidTolino};
use ryn_store::Event;

use crate::ereader::Ereader;
use crate::send_paths::{Chosen, SendPaths};
use crate::{DeviceSync, device_sync, store_error};

enum Source {
    Epub {
        path: PathBuf,
        details: Box<ryn_formats::PackageDetails>,
    },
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
            Source::Epub { path, details } => std::panic::catch_unwind(|| {
                let details = crate::send_to_device::with_full_language((**details).clone(), path);
                ryn_kobo::kepubify::device_book(path, false, &details)
            })
            .unwrap_or_else(|_| Err(text!("core-kindle-converter-failed").to_owned())),
            Source::Pdf(path) => crate::blobs::read(path).map_err(|e| e.message),
        }
    }
}

struct Planned {
    book: BookId,
    source: Source,
    recorded: Option<String>,
    path: Chosen,
}

enum Step {
    Skip(BookId, String),
    Send(Box<Planned>),
}

/// Every firmware finds a book in `Books/`. An old firmware would show a book in a folder only in
/// the list of its files.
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
    /// A book stays at its recorded path, also if its shelves changed: the device loses the reading
    /// state of a book whose file moves.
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
