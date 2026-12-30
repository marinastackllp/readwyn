//! Each step is safe to repeat: a download goes on with its partial file, and a library holds a
//! file only once. So the file of the queue needs no line for a step that began.

pub(crate) mod file;
pub(crate) mod libraries;
pub(crate) mod saved;

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use parking_lot::{Mutex, MutexGuard};
use ryn_api::fault::Fault;
use ryn_api::{
    ApiError, ApiResult, BookEntry, BookQueue, BookQueueControl, BookQueueFault, BookQueueState,
    BookQueueStop, DictionaryState, FileHash, LibraryId, MAX_BOOK_LIST_ENTRIES, QueuedBookState,
};
use ryn_host::downloads::{self, Cause, End, Job, Wanted, Words};
use ryn_http::HttpClient;
use ryn_text::text;

use crate::{BookSourcesHost, list, sources};
use file::{Opened, QueueFile, QueueFolder};
use libraries::{LibraryFault, LibraryPlace, QueueLibraries};
use saved::{Change, Saved, SavedBook, SavedBookState, Serial};

const SPEED_AFTER: Duration = Duration::from_secs(3);

const WORDS: Words = Words {
    // Not UI text: only for the log. The page has its own words for each reason.
    gone: || "the server does not have the file",
    what: "book",
    levels: 1,
};

#[derive(Default)]
pub(crate) struct QueueFields(Arc<Shared>);

#[derive(Default)]
struct Shared {
    /// `None`: no call read the file yet, or the queue is empty. The lock of the file goes with it.
    live: Mutex<Option<Live>>,
    libraries: Mutex<Option<Weak<dyn QueueLibraries>>>,
}

impl Drop for QueueFields {
    /// The thread of a worker without work can hold `Shared` a moment longer, and the lock with it.
    fn drop(&mut self) {
        let mut held = self.0.live.lock();
        if held.as_ref().is_some_and(|live| !live.works) {
            *held = None;
        }
    }
}

struct Live {
    file: QueueFile,
    folder: QueueFolder,
    saved: Saved,
    works: bool,
    present: Option<Present>,
    speed: Option<Speed>,
    library_was_away: bool,
}

struct Present {
    serial: Serial,
    book: SavedBook,
    job: Job,
    adding: bool,
}

struct Speed {
    since: Instant,
    from: u64,
}

struct Work {
    serial: Serial,
    book: SavedBook,
    at: LibraryPlace,
    job: Job,
}

enum Outcome {
    Added,
    Interrupted,
    Failed(BookQueueFault),
    Stopped(BookQueueStop),
    Library(LibraryFault),
}

impl Present {
    fn state(&self) -> QueuedBookState {
        if self.adding {
            return QueuedBookState::Adding;
        }
        let done = match &*self.job.state.lock() {
            DictionaryState::Downloading { done, .. } | DictionaryState::Finishing { done, .. } => {
                *done
            }
            _ => 0,
        };
        let total = self.book.epub.size;
        QueuedBookState::Downloading { done, total }
    }
}

impl Live {
    /// `None` also if the user took the book out, or asked for a corrected file: its number can be
    /// the one of another book now.
    fn held(&self) -> Option<&Present> {
        self.present.as_ref().filter(|present| {
            let book = self.saved.book(present.serial);
            book.is_some_and(|book| book.is_same_download(&present.book))
        })
    }

    fn shown(&self) -> BookQueue {
        let held = self.held().map(|held| (held.serial, held.state()));
        let present = held.or_else(|| {
            let stopped = matches!(self.saved.state(), BookQueueState::Stopped(_));
            let (serial, book) = self.saved.next().filter(|_| stopped)?;
            let state = QueuedBookState::Downloading {
                done: self.folder.arrived(book),
                total: book.epub.size,
            };
            Some((serial, state))
        });
        let mut queue = self.saved.shown(present);
        if queue.state == BookQueueState::Running {
            queue.seconds_left = self
                .speed
                .as_ref()
                .and_then(|speed| speed.seconds_left(queue.done, queue.total));
        }
        queue
    }

    /// A change counts also if its line does not reach the file: the next line writes the whole
    /// queue.
    fn change(&mut self, change: Change) -> ApiResult<()> {
        let written = self.file.write(&change, &self.saved);
        self.saved.apply(change);
        if self.saved.state() == BookQueueState::Idle {
            return self.file.remove();
        }
        written
    }

    /// For a step that must not start if the next start of the app would not know it.
    fn change_if_written(&mut self, change: Change) -> ApiResult<()> {
        self.file.write(&change, &self.saved)?;
        self.saved.apply(change);
        Ok(())
    }

    fn log_change(&mut self, change: Change) {
        if let Err(e) = self.change(change) {
            log::warn!(
                "the queue of the book downloads is not saved: {}",
                e.message
            );
        }
    }

    fn interrupt(&self) {
        if let Some(present) = &self.present {
            present.job.stop.store(true, Ordering::SeqCst);
        }
    }

    /// The queue goes on by itself only after its library was away: a library that is in reach and
    /// fails would get one try after another.
    fn is_back(&mut self, app: &dyn QueueLibraries) -> bool {
        let waits = BookQueueState::Stopped(BookQueueStop::LibraryOutOfReach);
        let next = self.saved.next().filter(|_| self.saved.state() == waits);
        let place = next.and_then(|(_, book)| self.saved.place(&book.library));
        let in_reach = place.map(|at| app.in_reach(at));
        let was_away = std::mem::replace(&mut self.library_was_away, in_reach == Some(false));
        was_away && in_reach == Some(true)
    }

    fn sweep(&self) {
        let present = self.present.iter().map(|present| &present.book.epub.sha256);
        let kept: HashSet<&FileHash> = self
            .saved
            .files()
            .map(|file| &file.sha256)
            .chain(present)
            .collect();
        self.folder.remove_files_except(&kept);
    }

    fn remove_unneeded(&self, file: &FileHash) {
        let present = self.present.as_ref();
        let held = present.is_some_and(|p| p.book.epub.sha256 == *file);
        if !held && !self.saved.files().any(|needed| needed.sha256 == *file) {
            self.folder.remove_files(file);
        }
    }

    fn end(&mut self, work: &Work, outcome: Outcome) {
        let held = self.held().is_some();
        self.present = None;
        if held {
            match outcome {
                Outcome::Added => self.log_change(Change::Added(work.serial)),
                Outcome::Interrupted => {}
                Outcome::Failed(fault) => self.fail(vec![work.serial], fault),
                Outcome::Stopped(reason) => self.stop(reason),
                Outcome::Library(fault) => self.library_fault(work, fault),
            }
        }
        self.remove_unneeded(&work.book.epub.sha256);
        // Not in a later step: a user who sees the end can start the next download at once.
        if self.saved.state() != BookQueueState::Running {
            self.rest();
        }
    }

    /// The worker must not touch the queue after this: the next change can start another worker.
    fn rest(&mut self) {
        self.works = false;
        self.speed = None;
    }

    fn fail(&mut self, books: Vec<Serial>, fault: BookQueueFault) {
        self.log_change(Change::Failed { books, fault });
    }

    /// A stop of the user stays one: it also holds at the next start.
    fn stop(&mut self, reason: BookQueueStop) {
        if self.saved.state() == BookQueueState::Running {
            self.log_change(Change::Stopped(reason));
        }
    }

    fn library_fault(&mut self, work: &Work, fault: LibraryFault) {
        let (fault, reason) = match fault {
            LibraryFault::OutOfReach => return self.stop(BookQueueStop::LibraryOutOfReach),
            LibraryFault::DiskFull => return self.stop(BookQueueStop::DiskFull),
            LibraryFault::LibraryDiskFull => return self.stop(BookQueueStop::LibraryDiskFull),
            LibraryFault::Refused => {
                return self.fail(vec![work.serial], BookQueueFault::LibraryRefused);
            }
            LibraryFault::NotAllowed => (BookQueueFault::NotAllowed, BookQueueStop::NotAllowed),
            LibraryFault::Gone => (BookQueueFault::LibraryGone, BookQueueStop::LibraryGone),
        };
        let mut books = Vec::new();
        let mut others = false;
        for (serial, book) in self.saved.unfinished() {
            if book.library == work.book.library {
                books.push(serial);
            } else {
                others = true;
            }
        }
        if others {
            self.fail(books, fault);
        } else {
            self.stop(reason);
        }
    }
}

impl Speed {
    fn seconds_left(&self, done: u64, total: u64) -> Option<u64> {
        let time = self.since.elapsed();
        let got = done.saturating_sub(self.from);
        if time < SPEED_AFTER || got == 0 {
            return None;
        }
        let left = total.saturating_sub(done) as f64;
        Some((left * time.as_secs_f64() / got as f64).ceil() as u64)
    }
}

impl dyn BookSourcesHost + '_ {
    /// Only `ryn-app` causes this call: the background server and `readwyn-cli` must not run the
    /// queue.
    pub fn set_queue_libraries(&self, libraries: Weak<dyn QueueLibraries>) {
        *self.shared().libraries.lock() = Some(libraries);
    }

    fn shared(&self) -> &Arc<Shared> {
        &self.book_sources_fields().queue.0
    }

    fn libraries(&self) -> ApiResult<Arc<dyn QueueLibraries>> {
        self.shared().libraries().ok_or_else(|| {
            // Not UI text: an error for developers: only the window has a page with "Download".
            ApiError::other("only the app downloads books")
        })
    }

    fn live(&self, new: bool) -> ApiResult<(MutexGuard<'_, Option<Live>>, bool)> {
        let mut live = self.shared().live.lock();
        if live.is_some() {
            return Ok((live, false));
        }
        let folder = QueueFolder::of(self.paths());
        if !new && !folder.has_queue() {
            return Ok((live, false));
        }
        ryn_host::config::make_folder(folder.path())?;
        match QueueFile::open(&folder)? {
            Opened::Busy => Ok((live, true)),
            Opened::Queue(mut file, saved) => {
                // Without this, each look at the queue reads the file again.
                if saved.state() == BookQueueState::Idle {
                    file.remove()?;
                }
                let opened = Live {
                    file,
                    folder,
                    saved,
                    works: false,
                    present: None,
                    speed: None,
                    library_was_away: false,
                };
                opened.sweep();
                if new || opened.saved.state() != BookQueueState::Idle {
                    *live = Some(opened);
                }
                Ok((live, false))
            }
        }
    }

    pub fn start_downloads(
        &self,
        source: &str,
        books: &[BookEntry],
        library: &LibraryId,
    ) -> ApiResult<()> {
        let source = sources::find(source)?;
        if books.len() > MAX_BOOK_LIST_ENTRIES {
            // Not UI text: an error for developers: a book list has no more entries.
            return Err(ApiError::invalid("too many books in one download"));
        }
        let books = books
            .iter()
            .map(|entry| {
                // Not UI text: an error for developers: the window has the entry from `book_list`.
                let entry = list::check_entry(entry.clone())
                    .map_err(|fault| ApiError::invalid(fault.to_string()))?;
                Ok(SavedBook {
                    source: source.id().to_owned(),
                    entry: entry.id,
                    title: entry.title,
                    epub: entry.epub,
                    library: library.clone(),
                    state: SavedBookState::Waiting,
                })
            })
            .collect::<ApiResult<Vec<_>>>()?;
        if books.is_empty() {
            return Ok(());
        }
        let place = self.libraries()?.place(library)?.with_clean_names();
        let asked = Change::Asked { place, books };
        if !asked.is_valid() {
            // Not UI text: an error for developers: the next start could not read the line.
            return Err(ApiError::invalid("the ID of the library is not valid"));
        }
        let (mut held, busy) = self.live(true)?;
        let Some(live) = held.as_mut().filter(|_| !busy) else {
            return Err(ApiError::other(text!("core-download-cannot-start"))
                .marked(ryn_api::ErrorMark::SaysWhatFailed));
        };
        if !live.saved.takes_library(library) {
            // Not UI text: an error for developers: far more libraries than a person has.
            return Err(ApiError::invalid("too many libraries in one queue"));
        }
        let asked = live.change_if_written(asked);
        if live.held().is_none() {
            // A corrected file replaced the one that downloads now.
            live.interrupt();
        }
        if asked.is_err() && !live.works && live.saved.state() == BookQueueState::Idle {
            *held = None;
        }
        asked?;
        self.work(&mut held)
    }

    pub fn queue(&self) -> ApiResult<BookQueue> {
        let Some(app) = self.shared().libraries() else {
            return Ok(BookQueue::default());
        };
        let (mut live, _) = self.live(false)?;
        if let Some(live) = live.as_mut()
            && live.is_back(&*app)
        {
            live.log_change(Change::Continued);
        }
        // At the start of the app, the last process can still have had the queue.
        self.work(&mut live)?;
        Ok(live.as_ref().map(Live::shown).unwrap_or_default())
    }

    pub fn control_queue(&self, control: &BookQueueControl) -> ApiResult<()> {
        self.libraries()?;
        // The start also deletes what an end of the app left without a queue.
        let left = *control == BookQueueControl::AppStarted
            && QueueFolder::of(self.paths()).path().is_dir();
        let (mut held, _) = self.live(left)?;
        let Some(live) = held.as_mut() else {
            return Ok(());
        };
        let state = live.saved.state();
        let runs_on = |reason: BookQueueStop| {
            *control == BookQueueControl::Continue || reason != BookQueueStop::User
        };
        let changed = match control {
            BookQueueControl::Stop => {
                live.interrupt();
                match state {
                    BookQueueState::Running => live.change(Change::Stopped(BookQueueStop::User)),
                    _ => Ok(()),
                }
            }
            BookQueueControl::Continue | BookQueueControl::AppStarted => match state {
                BookQueueState::Stopped(reason) if runs_on(reason) => {
                    live.change(Change::Continued)
                }
                _ => Ok(()),
            },
            BookQueueControl::TryAgain(key) => {
                let failed = live.saved.serial(key).filter(|serial| {
                    let book = live.saved.book(*serial);
                    book.is_some_and(|book| matches!(book.state, SavedBookState::Failed(_)))
                });
                failed.map_or(Ok(()), |serial| live.change(Change::Again(vec![serial])))
            }
            BookQueueControl::TryAgainAll => match live.saved.failed() {
                failed if failed.is_empty() => Ok(()),
                failed => live.change(Change::Again(failed)),
            },
            BookQueueControl::Dismiss(key) => match live.saved.serial(key) {
                Some(serial) => live.take_out(serial),
                None => Ok(()),
            },
            BookQueueControl::DismissAll => {
                live.interrupt();
                let changed = live.change(Change::Whole(Saved::default()));
                live.sweep();
                changed
            }
            BookQueueControl::EndShown => match state {
                BookQueueState::Ended { .. } => live.change(Change::EndShown),
                _ => Ok(()),
            },
        };
        close_if_empty(&mut held);
        self.work(&mut held)?;
        changed
    }

    fn work(&self, held: &mut MutexGuard<'_, Option<Live>>) -> ApiResult<()> {
        let Some(live) = held.as_mut() else {
            return Ok(());
        };
        if live.works || live.saved.state() != BookQueueState::Running {
            return Ok(());
        }
        let worker = Worker {
            shared: self.shared().clone(),
            http: self.http(),
            folder: live.folder.clone(),
        };
        std::thread::Builder::new()
            .name("book-downloads".to_owned())
            .spawn(move || worker.run())
            .map_err(|_| {
                ApiError::other(text!("core-download-cannot-start"))
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            })?;
        live.works = true;
        Ok(())
    }
}

impl Live {
    fn take_out(&mut self, serial: Serial) -> ApiResult<()> {
        let present = self.held().filter(|p| p.serial == serial);
        // Its library has it in a moment.
        if present.is_some_and(|present| present.adding) {
            return Ok(());
        }
        if let Some(present) = present {
            present.job.stop.store(true, Ordering::SeqCst);
        }
        let file = self.saved.book(serial).map(|book| book.epub.sha256.clone());
        let changed = self.change(Change::TakenOut(serial));
        if let Some(file) = file {
            self.remove_unneeded(&file);
        }
        changed
    }
}

impl Shared {
    fn libraries(&self) -> Option<Arc<dyn QueueLibraries>> {
        self.libraries.lock().as_ref()?.upgrade()
    }
}

fn close_if_empty(held: &mut Option<Live>) {
    let empty = |live: &Live| !live.works && live.saved.state() == BookQueueState::Idle;
    if held.as_ref().is_some_and(empty) {
        *held = None;
    }
}

struct Worker {
    shared: Arc<Shared>,
    http: Arc<dyn HttpClient>,
    folder: QueueFolder,
}

impl Worker {
    fn run(&self) {
        while let Some(work) = self.next() {
            // A file that breaks a parser must not stop the other books.
            let outcome = ryn_host::contained(|| self.bring(&work))
                .unwrap_or(Outcome::Failed(BookQueueFault::LibraryRefused));
            let mut held = self.shared.live.lock();
            let Some(live) = held.as_mut() else {
                return;
            };
            live.end(&work, outcome);
            if !live.works {
                close_if_empty(&mut held);
                return;
            }
        }
    }

    fn next(&self) -> Option<Work> {
        let app = self.shared.libraries();
        let mut held = self.shared.live.lock();
        let live = held.as_mut()?;
        let next = live
            .saved
            .next()
            .filter(|_| app.is_some() && live.saved.state() == BookQueueState::Running)
            .and_then(|(serial, book)| {
                Some(Work {
                    serial,
                    book: book.clone(),
                    at: live.saved.place(&book.library)?.clone(),
                    job: Job {
                        stop: Arc::new(AtomicBool::new(false)),
                        state: Arc::new(Mutex::new(DictionaryState::NotDownloaded)),
                    },
                })
            });
        let Some(work) = next else {
            live.rest();
            close_if_empty(&mut held);
            return None;
        };
        live.present = Some(Present {
            serial: work.serial,
            book: work.book.clone(),
            job: work.job.clone(),
            adding: false,
        });
        Some(work)
    }

    fn bring(&self, work: &Work) -> Outcome {
        match self.download(work) {
            Ok(End::Done) => {}
            Ok(End::Stopped) => return Outcome::Interrupted,
            Err(outcome) => return outcome,
        }
        let Some(libraries) = self.shared.libraries() else {
            return Outcome::Interrupted;
        };
        {
            let mut held = self.shared.live.lock();
            let present = held.as_mut().and_then(|live| live.present.as_mut());
            match present {
                Some(present) if !work.job.stop.load(Ordering::SeqCst) => present.adding = true,
                _ => return Outcome::Interrupted,
            }
        }
        let file = self.folder.path().join(self.folder.book(&work.book));
        match libraries.add_new_book(&work.at, &file) {
            Ok(()) => Outcome::Added,
            Err(fault) => Outcome::Library(fault),
        }
    }

    fn download(&self, work: &Work) -> Result<End, Outcome> {
        let Ok(source) = sources::find(&work.book.source) else {
            return Err(Outcome::Failed(BookQueueFault::NotOnServer));
        };
        let file = Wanted {
            name: self.folder.book(&work.book),
            url: source.file_url(&work.book.epub.sha256),
            size: work.book.epub.size,
            sha256: work.book.epub.sha256.as_str().to_owned(),
        };
        let http = ryn_host::network::client_for(self.http.clone(), &file.url);
        let part = downloads::part_of(&self.folder.path().join(&file.name));
        let mut went_on = downloads::file_len(&part) > 0;
        loop {
            self.start_speed(self.folder.arrived(&work.book));
            let end = downloads::transfer_or_cause(
                http.as_ref(),
                std::slice::from_ref(&file),
                self.folder.path(),
                &work.job,
                &WORDS,
            );
            let failure = match end {
                Ok(end) => return Ok(end),
                Err(failure) => failure,
            };
            log::warn!("a book did not download: {}", failure.message);
            return Err(match failure.cause {
                // The old part can be the damaged one.
                Cause::OtherFile if went_on => {
                    went_on = false;
                    let _ = ryn_api::fs_retry::remove_file(&part);
                    continue;
                }
                Cause::OtherFile => {
                    let _ = ryn_api::fs_retry::remove_file(&part);
                    Outcome::Failed(BookQueueFault::DamagedFile)
                }
                Cause::Gone => Outcome::Failed(BookQueueFault::NotOnServer),
                Cause::Network => Outcome::Stopped(BookQueueStop::NoNetwork),
                Cause::Disk(Some(Fault::DiskFull)) => Outcome::Stopped(BookQueueStop::DiskFull),
                Cause::Disk(_) => Outcome::Stopped(BookQueueStop::DiskError),
            });
        }
    }

    /// The `kept` bytes of the first book did not come now.
    fn start_speed(&self, kept: u64) {
        if let Some(live) = self.shared.live.lock().as_mut()
            && live.speed.is_none()
        {
            live.speed = Some(Speed {
                since: Instant::now(),
                from: live.shown().done.saturating_add(kept),
            });
        }
    }
}

#[cfg(test)]
#[path = "book_queue_tests.rs"]
mod tests;
