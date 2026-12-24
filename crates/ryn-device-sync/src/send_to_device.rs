use ryn_text::text;
use std::collections::HashMap;
use std::path::PathBuf;

use ryn_api::{
    ApiError, ApiResult, BookId, DeviceBookInfo, DeviceContents, DeviceKind, DeviceOptions,
    ErrorKind, Format, LibraryId, SendReport,
};
use ryn_store::{Event, Store};

use crate::{DeviceSync, device_sync, devices, ereader, fault_probe, send_paths, store_error};

impl DeviceSync<'_> {
    pub fn send_to_device_at(
        &self,
        library: &LibraryId,
        books: &[BookId],
        mount: &std::path::Path,
        options: &DeviceOptions,
        replace_other: bool,
    ) -> ApiResult<SendReport> {
        let _turn = SendTurn::take(mount);
        let _mirror = self.mtp_write_turn(mount);
        let report = self.send_to_device_of(library, books, mount, options, replace_other);
        self.on_device(mount, self.after_device_write(mount, report))
            .map(|mut report| {
                for (_, message) in &mut report.skipped {
                    let error = ApiError::new(ErrorKind::Io, std::mem::take(message));
                    *message = fault_probe::refine_device(error, mount).message;
                }
                report
            })
    }

    fn send_to_device_of(
        &self,
        library: &LibraryId,
        books: &[BookId],
        mount: &std::path::Path,
        options: &DeviceOptions,
        replace_other: bool,
    ) -> ApiResult<SendReport> {
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        let kobo = match &device {
            ereader::Ereader::Kindle(kindle) => {
                return self.send_to_kindle(
                    library,
                    books,
                    kindle,
                    &device,
                    options,
                    replace_other,
                );
            }
            ereader::Ereader::Tolino(tolino) => {
                return self.send_to_tolino(library, books, tolino, &device);
            }
            ereader::Ereader::Kobo(kobo) => kobo,
        };
        let convert = options.convert_to_kepub;
        let backups = self.host.paths().app_support.join("kobo-backups");
        let others = self.paths_of_other_libraries(library, &device)?;
        let (key, steps) = ryn_host::with_store(self.host, library, |store| {
            let key = device_sync::identify(store, &device)?;
            let steps = plan_kobo(self.host, store, &key, &device, others, books, convert)?;
            Ok((key, steps))
        })?;
        let mut sent = ryn_kobo::send::SentFiles::default();
        let mut report = SendReport::default();
        let mut written = Vec::new();
        let mut outcomes: HashMap<BookId, Result<(), String>> = HashMap::new();
        for step in steps {
            let planned = match step {
                Step::Skip(book, reason) => {
                    outcomes.insert(book, Err(reason.clone()));
                    report.skipped.push((book, reason));
                    continue;
                }
                Step::Again(book) => {
                    match outcomes.get(&book) {
                        Some(Ok(())) => report.already_on_device.push(book),
                        Some(Err(reason)) => report.skipped.push((book, reason.clone())),
                        None => {}
                    }
                    continue;
                }
                Step::Send(planned) => planned,
            };
            #[cfg(any(test, feature = "test-support"))]
            pause_before_write(mount);
            let Planned {
                book,
                what,
                recorded,
                chosen,
            } = *planned;
            let copied = match what {
                What::Comic(file) => {
                    self.send_comic(library, &file, chosen, kobo, &device, &mut sent)
                }
                What::Book { epub, details } => {
                    let details = with_full_language(details, &epub);
                    ryn_kobo::kepubify::device_book(&epub, convert, &details)
                        .map_err(|e| ereader::device_error(ryn_kobo::KoboError::Invalid(e)))
                        .and_then(|bytes| {
                            let path = chosen.for_bytes(&device, &bytes)?;
                            let now = self.host.clock().now();
                            kobo.send_book(&bytes, &path, &details, &backups, now, &mut sent)
                                .map(|wrote| (wrote, path))
                                .map_err(ereader::device_error)
                        })
                }
            };
            let path = match copied {
                Ok((true, path)) => {
                    report.copied.push(book);
                    path
                }
                Ok((false, path)) => {
                    report.already_on_device.push(book);
                    path
                }
                Err(e) => {
                    outcomes.insert(book, Err(e.message.clone()));
                    report.skipped.push((book, e.message));
                    continue;
                }
            };
            outcomes.insert(book, Ok(()));
            if recorded.as_deref() != Some(path.as_str()) {
                written.push(Written {
                    book,
                    recorded,
                    path,
                });
            }
        }
        if !written.is_empty() {
            ryn_host::with_store(self.host, library, |store| {
                let events = still_to_record(store, &key, written)?;
                if events.is_empty() {
                    return Ok(());
                }
                ryn_host::store::append(store, events)
            })?;
        }
        Ok(report)
    }

    fn send_comic(
        &self,
        library: &LibraryId,
        file: &ryn_api::FileInfo,
        chosen: send_paths::Chosen,
        kobo: &ryn_kobo::KoboDevice,
        device: &ereader::Ereader,
        sent: &mut ryn_kobo::send::SentFiles,
    ) -> ApiResult<(bool, String)> {
        let cbz = self.host.comic_cbz(library, file)?;
        let path = chosen.for_file(device, &cbz)?;
        kobo.send_file(&cbz, &path, sent)
            .map(|wrote| (wrote, path))
            .map_err(ereader::device_error)
    }

    /// During an eject on Linux, the folder of the mount is for a moment a bare folder that only
    /// root can open, and a read there fails with EACCES. The probe of `on_device` gives
    /// `fault-device-gone` for it.
    pub(crate) fn books_on(
        &self,
        device: &ereader::Ereader,
    ) -> ApiResult<Vec<ryn_device::DeviceBook>> {
        self.on_device(device.mount(), device.list_books())
    }

    pub fn device_books_at(
        &self,
        library: &LibraryId,
        mount: &std::path::Path,
    ) -> ApiResult<DeviceContents> {
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        let device_books = self.books_on(&device)?;
        let calibre_books = device.calibre_books();
        let key = device.key();
        ryn_host::with_store(self.host, library, |store| {
            let library_books =
                device_sync::library_books(store, key.as_deref().unwrap_or_default())?;
            let matches =
                ryn_device::calibre::match_books(&device_books, &library_books, &calibre_books);
            let registered = match &key {
                Some(key) => store
                    .cache()
                    .registered_device(key)
                    .map_err(store_error)?
                    .map(|r| ryn_api::RegisteredDevice {
                        key: r.key,
                        model: r.model,
                        volume: r.volume,
                        first_seen: r.first_seen,
                    }),
                None => None,
            };
            let matched: std::collections::HashSet<String> =
                matches.iter().map(|(_, b)| b.key()).collect();
            let mut in_library: Vec<BookId> = matches.iter().map(|(id, _)| *id).collect();
            in_library.sort();
            in_library.dedup();
            let mut waiting: Vec<BookId> = matches
                .iter()
                .filter(|(_, b)| !b.in_database)
                .map(|(id, _)| *id)
                .collect();
            waiting.sort();
            waiting.dedup();
            let mut finder = ryn_device::files::FileFinder::new();
            let not_in_library = device_books
                .iter()
                .filter(|b| !matched.contains(&b.key()))
                .map(|b| DeviceBookInfo {
                    title: devices::book_title(&b.title, &b.path),
                    author: b
                        .attribution
                        .as_deref()
                        .and_then(ryn_parse::clean::clean_value),
                    path: b.path.clone(),
                    on_card: b.on_card,
                    percent_read: b.percent_read,
                    in_device_database: b.in_database,
                    size: device
                        .find_book_file(b, &mut finder)
                        .and_then(|f| std::fs::metadata(f).ok())
                        .map(|m| m.len()),
                })
                .collect();
            Ok(DeviceContents {
                in_library,
                not_in_library,
                registered,
                not_yet_added: waiting.len() as u32,
            })
        })
    }
}

pub(crate) fn package_details(detail: &ryn_api::BookDetail) -> ryn_formats::PackageDetails {
    let row = &detail.row;
    ryn_formats::PackageDetails {
        title: row.title.clone(),
        authors: row.authors.clone(),
        series: row.series.clone(),
        publisher: detail.publisher.clone().filter(|p| !p.trim().is_empty()),
        language: row
            .languages
            .first()
            .map(|code| ryn_api::voice::language_tag(code)),
        description: detail.description.clone().filter(|d| !d.trim().is_empty()),
    }
}

pub(crate) fn with_full_language(
    mut details: ryn_formats::PackageDetails,
    epub: &std::path::Path,
) -> ryn_formats::PackageDetails {
    details.language = details
        .language
        .map(|language| ryn_formats::full_language(epub, &language));
    details
}

#[cfg(any(test, feature = "test-support"))]
pub type WritePause = std::sync::Arc<dyn Fn(&std::path::Path) + Send + Sync>;

#[cfg(any(test, feature = "test-support"))]
pub static WRITE_PAUSE: parking_lot::Mutex<Option<WritePause>> = parking_lot::const_mutex(None);

#[cfg(any(test, feature = "test-support"))]
pub(crate) fn pause_before_write(mount: &std::path::Path) {
    let pause = WRITE_PAUSE.lock().clone();
    if let Some(pause) = pause {
        pause(mount);
    }
}

static SENDING: parking_lot::Mutex<Vec<PathBuf>> = parking_lot::const_mutex(Vec::new());

static SEND_ENDED: parking_lot::Condvar = parking_lot::Condvar::new();

/// A send plans its paths before its writes and records them after. A second send to the same
/// device that planned in the meantime would give the same free path to another book.
struct SendTurn {
    mount: PathBuf,
}

impl SendTurn {
    fn take(mount: &std::path::Path) -> SendTurn {
        let mut sending = SENDING.lock();
        while sending.iter().any(|m| m == mount) {
            SEND_ENDED.wait(&mut sending);
        }
        sending.push(mount.to_owned());
        SendTurn {
            mount: mount.to_owned(),
        }
    }
}

impl Drop for SendTurn {
    fn drop(&mut self) {
        let mut sending = SENDING.lock();
        if let Some(at) = sending.iter().position(|m| *m == self.mount) {
            sending.swap_remove(at);
        }
        SEND_ENDED.notify_all();
    }
}

struct Planned {
    book: BookId,
    what: What,
    recorded: Option<String>,
    chosen: send_paths::Chosen,
}

enum What {
    Comic(ryn_api::FileInfo),
    Book {
        epub: PathBuf,
        details: ryn_formats::PackageDetails,
    },
}

enum Step {
    Skip(BookId, String),
    Again(BookId),
    Send(Box<Planned>),
}

struct Written {
    book: BookId,
    recorded: Option<String>,
    path: String,
}

fn plan_kobo(
    host: &dyn ryn_host::Host,
    store: &Store,
    key: &str,
    device: &ereader::Ereader,
    others: std::collections::HashSet<String>,
    books: &[BookId],
    convert: bool,
) -> ApiResult<Vec<Step>> {
    let mut paths = send_paths::SendPaths::new(store, key, device, others)?;
    let mut steps = Vec::with_capacity(books.len());
    let mut seen = std::collections::HashSet::new();
    for &book in books {
        if !seen.insert(book) {
            steps.push(Step::Again(book));
            continue;
        }
        let detail = host.detail(store, book)?;
        if let Some(file) = detail.comic_file() {
            if let Err(e) = crate::blobs::check(&file.path) {
                steps.push(Step::Skip(book, e.message));
                continue;
            }
            let recorded = store.cache().device_path(book, key).map_err(store_error)?;
            let usable = recorded.clone().filter(|p| {
                DeviceKind::Kobo.send_replaces(Format::Cbz, convert, p)
                    && ryn_device::files::is_device_path(p)
                    && device.checked_path(p).is_some()
            });
            let chosen = match usable {
                Some(recorded) => {
                    paths.keep(&recorded);
                    send_paths::Chosen {
                        path: recorded,
                        unknown: Vec::new(),
                    }
                }
                None => paths.free(
                    book,
                    ryn_kobo::comic_device_path(&detail.row.title, &detail.row.authors),
                )?,
            };
            steps.push(Step::Send(Box::new(Planned {
                book,
                what: What::Comic(file.clone()),
                recorded,
                chosen,
            })));
            continue;
        }
        let Some(file) = detail.reading_epub() else {
            steps.push(Step::Skip(book, text!("core-book-no-epub").to_owned()));
            continue;
        };
        if let Err(e) = crate::blobs::check(&file.path) {
            steps.push(Step::Skip(book, e.message));
            continue;
        }
        let recorded = store.cache().device_path(book, key).map_err(store_error)?;
        let usable = recorded.clone().filter(|p| {
            DeviceKind::Kobo.send_replaces(Format::Epub, convert, p)
                && ryn_device::files::is_device_path(p)
                && device.checked_path(p).is_some()
        });
        let chosen = match usable {
            Some(recorded) => {
                paths.keep(&recorded);
                send_paths::Chosen {
                    path: recorded,
                    unknown: Vec::new(),
                }
            }
            None => paths.free(
                book,
                ryn_kobo::device_path(&detail.row.title, &detail.row.authors, convert),
            )?,
        };
        steps.push(Step::Send(Box::new(Planned {
            book,
            what: What::Book {
                epub: file.path.clone(),
                details: package_details(&detail),
            },
            recorded,
            chosen,
        })));
    }
    Ok(steps)
}

/// The library answered other calls while the send wrote, so the state is checked again. If another
/// call recorded another path for the book, that record stays.
fn still_to_record(store: &Store, key: &str, written: Vec<Written>) -> ApiResult<Vec<Event>> {
    let cache = store.cache();
    if cache.registered_device(key).map_err(store_error)?.is_none() {
        return Ok(Vec::new());
    }
    let mut events = Vec::with_capacity(written.len());
    for Written {
        book,
        recorded,
        path,
    } in written
    {
        if !cache.book_exists(book).map_err(store_error)? {
            continue;
        }
        if cache.device_path(book, key).map_err(store_error)? != recorded {
            continue;
        }
        events.push(Event::DevicePathSet {
            book,
            device: key.to_owned(),
            path: Some(path),
        });
    }
    Ok(events)
}

#[cfg(all(test, unix))]
#[path = "send_to_device_books_at_an_eject_tests.rs"]
mod books_at_an_eject_tests;
