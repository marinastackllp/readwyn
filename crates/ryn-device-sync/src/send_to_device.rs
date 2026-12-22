//! "Send to device" and the books of a device for `Core`: at a mounted device, or at a
//! copy of a device that another Mac uploaded to the server.

use ryn_text::text;
use std::collections::HashMap;
use std::path::PathBuf;

use ryn_api::{
    ApiError, ApiResult, BookId, DeviceBookInfo, DeviceContents, DeviceOptions, ErrorKind,
    LibraryId, SendReport,
};
use ryn_store::{Event, Store};

use crate::{DeviceSync, device_sync, devices, ereader, fault_probe, send_paths, store_error};

impl DeviceSync<'_> {
    /// Sends books to the device at `mount`, with the device options of the Mac that the
    /// device is connected to. `mount` is a mounted device, or a copy of a device that
    /// another Mac uploaded to the server.
    pub fn send_to_device_at(
        &self,
        library: &LibraryId,
        books: &[BookId],
        mount: &std::path::Path,
        options: &DeviceOptions,
    ) -> ApiResult<SendReport> {
        // An error of the e-reader, also the message of a book that the send skipped,
        // names the fault that a probe of the e-reader finds.
        let report = self.send_to_device_of(library, books, mount, options);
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
    ) -> ApiResult<SendReport> {
        // One send at a time writes to a device ([`SendTurn`]).
        let _turn = SendTurn::take(mount);
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        let kobo = match &device {
            ereader::Ereader::Kindle(kindle) => {
                return self.send_to_kindle(library, books, kindle, &device, options);
            }
            ereader::Ereader::Tolino(tolino) => {
                return self.send_to_tolino(library, books, tolino, &device);
            }
            ereader::Ereader::Kobo(kobo) => kobo,
        };
        let convert = options.convert_to_kepub;
        let backups = self.host.paths().app_support.join("kobo-backups");
        let others = self.paths_of_other_libraries(library, &device)?;
        // The store is held only to plan the sends and to record the paths, as for a
        // Kindle (`Core::send_to_kindle`): the copy of a comic, the conversion, and the
        // writes run without it, so that a slow book or a slow e-reader does not block the
        // calls of the library. Under the store, the plan identifies the device, reads the
        // details and the recorded path of each book, and chooses each path. After the
        // writes, one append records all the paths ([`still_to_record`]). If the plan
        // fails, the send writes no book.
        let (key, steps) = ryn_host::with_store(self.host, library, |store| {
            let key = device_sync::identify(store, &device)?;
            let steps = plan_kobo(self.host, store, &key, &device, others, books, convert)?;
            Ok((key, steps))
        })?;
        // The files that this send writes for new books do not stop the update of a book
        // that the Kobo has added (`docs/devices/kobo.md`, "The details of a sent book").
        let mut sent = ryn_kobo::send::SentFiles::default();
        let mut report = SendReport::default();
        let mut written = Vec::new();
        // The outcome of each book that the send wrote or skipped: a book that comes again
        // in the list gets the outcome of its first write.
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
            {
                let pause = WRITE_PAUSE.lock().clone();
                if let Some(pause) = pause {
                    pause(mount);
                }
            }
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
                // The file carries the details of the library. A book that the Kobo has
                // added gets them in its row too, with the size of the new file, so that it
                // keeps its reading state (`docs/devices/kobo.md`, "The details of a sent book"). A
                // file that no library records, with the bytes that the send writes, is the
                // file of the book that an earlier send wrote: the send writes nothing there
                // and records the path (`send_paths::Chosen::for_bytes`).
                What::Book { epub, details } => {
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

    /// Copies the comic `file` to the Kobo, at the path `chosen`. A comic goes as a CBZ:
    /// the original, or the reading copy of a CB7 or a CBT with the same page images. True
    /// with the path if the send wrote the file, false with the path if the file was there.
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
        // A file that no library records, with the bytes of the CBZ, is the file that an
        // earlier send wrote (`send_paths::Chosen::for_file`).
        let path = chosen.for_file(device, &cbz)?;
        kobo.send_file(&cbz, &path, sent)
            .map(|wrote| (wrote, path))
            .map_err(ereader::device_error)
    }

    /// The books on `device`, with the fault that a probe of the e-reader finds
    /// ([`DeviceSync::on_device`]). The file manager can eject the e-reader while the app
    /// lists it: on Linux, the folder of the mount is then for a moment a bare folder that
    /// only root can open, and a read there fails with EACCES. The probe gives
    /// `fault-device-gone` for it, which the app does not show, and keeps
    /// `fault-device-read-only` for an e-reader that is still there.
    pub(crate) fn books_on(
        &self,
        device: &ereader::Ereader,
    ) -> ApiResult<Vec<ryn_device::DeviceBook>> {
        self.on_device(device.mount(), device.list_books())
    }

    /// What the device at `mount` holds, matched to the books of `library`.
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
            // One finder for the list: each folder of the device is read once, also for
            // many book rows whose file is missing (`docs/security.md`).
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

/// The details of the library that "Send to device" gives a Kobo: in the package
/// document of the file, and in the row of a book that the Kobo has added (`docs/devices/kobo.md`,
/// "The details of a sent book"). The language is the BCP 47 tag of the first language
/// of the book ("eng" gives "en"); a book without a language keeps the languages of
/// its file.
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

/// Runs before the write of each book of a send to a Kobo, with the mount of the device,
/// for the tests of the locks.
#[cfg(any(test, feature = "test-support"))]
pub type WritePause = std::sync::Arc<dyn Fn(&std::path::Path) + Send + Sync>;

#[cfg(any(test, feature = "test-support"))]
pub static WRITE_PAUSE: parking_lot::Mutex<Option<WritePause>> = parking_lot::const_mutex(None);

/// The mounts of the devices that a send writes to now ([`SendTurn`]).
static SENDING: parking_lot::Mutex<Vec<PathBuf>> = parking_lot::const_mutex(Vec::new());

/// Wakes the sends that wait for their turn when a send ends.
static SEND_ENDED: parking_lot::Condvar = parking_lot::Condvar::new();

/// The turn of one send at one device. A send plans its paths from the files of the
/// device and the records of the libraries before its writes, and records the paths after
/// them (`crate::send_paths`). A second send to the same device that planned in the
/// meantime would give the same free path to another book, and write over the file of the
/// first one. So the sends to one device wait for each other, from one library or from
/// two. The turn is not the lock of a library: the calls of the libraries and the sends to
/// other devices go on while a send writes.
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

/// A book that "Send to device" writes to a Kobo, planned with the store held.
struct Planned {
    book: BookId,
    what: What,
    /// The path that the log recorded for the book on the device when the send planned it.
    recorded: Option<String>,
    /// The path that the book is written to, and the paths before it that only a file that
    /// no library records takes ([`send_paths::Chosen`]).
    chosen: send_paths::Chosen,
}

/// The file that the send writes for a book.
enum What {
    /// A comic archive: it goes as a CBZ (`Core::send_comic`).
    Comic(ryn_api::FileInfo),
    /// The reading EPUB of the book, with the details of the library that the file on the
    /// Kobo carries.
    Book {
        epub: PathBuf,
        details: ryn_formats::PackageDetails,
    },
}

enum Step {
    Skip(BookId, String),
    /// A book that comes again in the list: the send writes it once.
    Again(BookId),
    Send(Box<Planned>),
}

/// A path that the send wrote a book to, before the library records it.
struct Written {
    book: BookId,
    /// The path that the log recorded for the book when the send planned it.
    recorded: Option<String>,
    path: String,
}

/// Plans a send of `books` to the Kobo `device` with key `key`, with the store held: the
/// details of each book, its recorded path, and the path that the send writes it to
/// ([`send_paths::SendPaths`]). `others` holds the paths of the other libraries
/// (`Core::paths_of_other_libraries`). A book that the send cannot write is skipped
/// with the reason.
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
            // A blob that is a link, a pipe, or a device is not read (`crate::blobs`).
            if let Err(e) = crate::blobs::check(&file.path) {
                steps.push(Step::Skip(book, e.message));
                continue;
            }
            let recorded = store.cache().device_path(book, key).map_err(store_error)?;
            // A recorded path comes from the device database: one that is not a path
            // inside the device, or that goes through a symbolic link on the device, gives
            // way to the default path (`docs/security.md`). A path on the card
            // (`card:<path>`) stays on the card; it gives way too while the card is not
            // mounted (`Ereader::checked_path`). The copy refuses a default path through a
            // link itself. A recorded path that is no CBZ gives way too: the copy would
            // replace that file.
            let usable = recorded.clone().filter(|p| {
                ereader::has_form(p, ".cbz")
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
        // A blob that is a link, a pipe, or a device is not read (`crate::blobs`).
        if let Err(e) = crate::blobs::check(&file.path) {
            steps.push(Step::Skip(book, e.message));
            continue;
        }
        let recorded = store.cache().device_path(book, key).map_err(store_error)?;
        // A recorded path of the other form of the option "Convert EPUB to KEPUB when
        // sending" (`.kepub.epub`, or `.epub` without `.kepub`) gives way to the default
        // path, and a recorded path that is no EPUB (a PDF or a MOBI of the book that a sync
        // matched) gives way too: the copy would replace that file, so that file stays on
        // the Kobo. A recorded path comes from the device database: one that is not a path
        // inside the device, or that goes through a symbolic link on the device, gives way
        // too (`ryn_device::files::is_device_path`, `Ereader::checked_path`). A path on the
        // card (`card:<path>`) goes to that path on the card, not to a folder `card:` of the
        // main storage, and gives way while the card is not mounted. The write and the copy
        // refuse a default path through a link themselves.
        let usable = recorded.clone().filter(|p| {
            ereader::has_form(p, ".kepub.epub") == convert
                && ereader::has_form(p, ".epub")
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

/// The records of the paths that a send wrote, checked again with the store held: the
/// library answered other calls while the send wrote. A path is recorded only if the book
/// is still in the library, the device is still registered (no "Forget" of the device
/// came), and the log still records the path that the send planned from. If another call
/// recorded another path for the book in the meantime, that call won and its record stays.
/// A file without its record stays on the device, and a later send finds it by its bytes
/// ([`send_paths::Chosen`]).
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
