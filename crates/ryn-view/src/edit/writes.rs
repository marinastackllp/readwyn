use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::task::{Poll, Waker};

use parking_lot::Mutex;
use ryn_api::{Backend, BookId, Job, JobId, JobKind, JobState};

use crate::book::{BookTarget, DetailRequest};
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub enum Written {
    /// The same number can be a book of another library too: that book loads once more.
    Books(Vec<BookId>),
    AnyBook,
}

#[derive(Debug, Default)]
struct Record {
    clock: u64,
    running: HashMap<BookId, u32>,
    any_running: u32,
    /// The imports that run in the background, with the time of the start.
    imports: HashMap<JobId, u64>,
    ended: HashMap<BookId, u64>,
    any_ended: u64,
    wakers: Vec<Waker>,
}

impl Record {
    fn tick(&mut self) -> u64 {
        self.clock += 1;
        self.clock
    }
}

/// The writes of this app that can change a field of the sheet "Edit details". A sheet that opens
/// with details from before such a write sends the old values back.
#[derive(Debug, Clone, Default)]
pub struct DetailWrites(Arc<Mutex<Record>>);

/// The write ends when this value drops.
#[derive(Debug)]
pub struct Writing {
    writes: DetailWrites,
    written: Written,
}

impl DetailWrites {
    pub fn now(&self) -> u64 {
        self.0.lock().clock
    }

    /// The time of a request: only a later load is not older than it.
    pub fn ask(&self) -> u64 {
        self.0.lock().tick()
    }

    pub fn begin(&self, written: Written) -> Writing {
        let mut record = self.0.lock();
        match &written {
            Written::Books(books) => {
                for book in books {
                    *record.running.entry(*book).or_default() += 1;
                }
            }
            Written::AnyBook => record.any_running += 1,
        }
        drop(record);
        Writing {
            writes: self.clone(),
            written,
        }
    }

    pub fn runs(&self, book: BookId) -> bool {
        self.0.lock().running.contains_key(&book)
    }

    pub async fn ended(&self, book: BookId) {
        std::future::poll_fn(|cx| {
            let mut record = self.0.lock();
            if !record.running.contains_key(&book) {
                return Poll::Ready(());
            }
            record.wakers.push(cx.waker().clone());
            Poll::Pending
        })
        .await
    }

    /// `loaded`: when the load of the details began. A write that can change any book can run for
    /// long, so one load after `asked` is new enough while it runs.
    pub fn is_old(&self, book: BookId, loaded: u64, asked: u64) -> bool {
        let record = self.0.lock();
        let any_runs = record.any_running > 0 || !record.imports.is_empty();
        record.running.contains_key(&book)
            || record.ended.get(&book).is_some_and(|ended| loaded < *ended)
            || loaded < record.any_ended
            || (any_runs && loaded < asked)
    }

    pub(super) fn import_began(&self, job: JobId) {
        let mut record = self.0.lock();
        let now = record.tick();
        record.imports.entry(job).or_insert(now);
    }

    /// `asked`: when the call that gave all jobs began.
    pub(super) fn jobs_listed(&self, asked: u64, jobs: &[Job]) {
        let imports = jobs.iter().filter(|job| job.kind == JobKind::Import);
        let running = imports.filter(|job| job.state == JobState::Running);
        let running: HashSet<JobId> = running.map(|job| job.id).collect();
        let mut record = self.0.lock();
        let before = record.imports.len();
        record
            .imports
            .retain(|job, began| running.contains(job) || asked < *began);
        if record.imports.len() < before {
            record.any_ended = record.tick();
        }
        for job in running {
            record.imports.entry(job).or_insert(asked);
        }
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        let mut record = self.writes.0.lock();
        let now = record.tick();
        match &self.written {
            Written::Books(books) => {
                for book in books {
                    record.ended.insert(*book, now);
                    if let Some(running) = record.running.get_mut(book) {
                        *running -= 1;
                        if *running == 0 {
                            record.running.remove(book);
                        }
                    }
                }
            }
            Written::AnyBook => {
                record.any_running -= 1;
                record.any_ended = now;
            }
        }
        let wakers = std::mem::take(&mut record.wakers);
        drop(record);
        wakers.into_iter().for_each(Waker::wake);
    }
}

impl ViewState {
    /// The time of the details that a load brought. The offline copy is as old as the last answer
    /// of the library itself.
    pub fn time_of_details(&mut self, of: &BookTarget, began: u64, only_a_copy: bool) -> u64 {
        let of = (of.library.clone(), of.book);
        if only_a_copy {
            return self.book.details_read.get(&of).copied().unwrap_or(0);
        }
        self.book.details_read.insert(of, began);
        began
    }

    /// Call it when the page took the details of a load.
    pub fn page_took_details(&mut self, asked: &DetailRequest, only_a_copy: bool) {
        self.book.detail_loaded = self.time_of_details(&asked.target, asked.began, only_a_copy);
    }

    /// `asked`: when the user asked for the sheet.
    pub fn shows_old_details(&self, book: BookId, asked: u64) -> bool {
        self.held_menu_detail(book).is_none()
            || (self.book.detail_writes).is_old(book, self.book.detail_loaded, asked)
    }
}

/// If the other computer is away, an answer comes from the offline copy, which does not have the
/// last writes. The text says why.
pub fn why_only_a_copy(backend: &dyn Backend) -> Option<String> {
    let connection = backend.connection().ok()?;
    connection
        .is_unreachable()
        .then(|| connection.message.unwrap_or_default())
}

#[cfg(test)]
#[path = "writes_tests.rs"]
mod tests;
