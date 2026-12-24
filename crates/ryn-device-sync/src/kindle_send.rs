use ryn_text::text;
use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, BookId, DeviceOptions, KindleContentType, LibraryId, SendReport};
use ryn_kindle::KindleDevice;
use ryn_store::Event;

use crate::ereader::Ereader;
use crate::send_paths::{Chosen, SendPaths};
use crate::{DeviceSync, device_sync, store_error};

fn mobi_created(added: ryn_api::Timestamp) -> u32 {
    u32::try_from((added.0 / 1000).max(0)).unwrap_or(u32::MAX)
}

/// With `EBOK` and with `PDOC`, the Kindle shows the cover image in the file, because Readwyn
/// writes no ASIN (no EXTH 504 and no EXTH 113).
pub(crate) fn content_type_for(
    _kindle: &KindleDevice,
    options: &DeviceOptions,
) -> KindleContentType {
    options.kindle_content_type
}

fn mobi_of(
    path: &Path,
    detail: &ryn_api::BookDetail,
    content_type: KindleContentType,
) -> Result<Vec<u8>, String> {
    let row = &detail.row;
    let meta = ryn_convert::MobiMeta {
        title: row.title.clone(),
        authors: row.authors.clone(),
        language: row
            .languages
            .first()
            .map(|code| ryn_formats::full_language(path, code)),
        uid: (row.id.0 & 0xFFFF_FFFF) as u32,
        created: mobi_created(row.date_added),
        asin: None,
        publisher: None,
        description: None,
        content_type,
    };
    let epub = crate::blobs::read(path).map_err(|e| e.message)?;
    ryn_convert::epub_bytes_to_mobi6(&epub, &meta)
        .map(|out| out.bytes)
        .map_err(|e| match e {
            ryn_convert::ConvertError::Io(error) => ryn_api::fault::io_error(path, &error).message,
            other => ryn_host::convert::epub_error_message(&other),
        })
}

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

struct Planned {
    book: BookId,
    detail: ryn_api::BookDetail,
    epub: PathBuf,
    recorded: Option<String>,
    path: Chosen,
}

enum Step {
    Skip(BookId, String),
    Send(Box<Planned>),
}

impl DeviceSync<'_> {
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
        let mut finder = ryn_device::files::FileFinder::new();
        for step in steps {
            let planned = match step {
                Step::Skip(book, reason) => {
                    report.skipped.push((book, reason));
                    continue;
                }
                Step::Send(planned) => planned,
            };
            #[cfg(any(test, feature = "test-support"))]
            crate::send_to_device::pause_before_write(device.mount());
            let book = planned.book;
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
