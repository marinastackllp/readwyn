use std::collections::HashSet;

use ryn_api::{BookQueue, BookQueueState, QueuedBook, QueuedBookState};
use ryn_text::{join_sentences, text};

use super::queue::{Numbers, fault_text, stop_spoken};
use crate::format::grouped;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEnd {
    pub message: String,
    pub is_error: bool,
}

/// What the window does after a look at the queue.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueueApplied {
    pub changed: bool,
    /// The start, the stop, or the failed books, for a screen reader.
    pub said: Option<String>,
    /// The queue stopped by a fault now: the words for a window without the sidebar.
    pub fault: Option<String>,
    pub ends: Vec<QueueEnd>,
    /// Send `BookQueueControl::EndShown`.
    pub end_shown: bool,
    /// Books arrived in the library of the window.
    pub arrived: bool,
}

fn ends_of(queue: &BookQueue) -> Vec<QueueEnd> {
    let added = queue.libraries.iter().filter(|library| library.added > 0);
    added
        .map(|library| QueueEnd {
            message: text!(
                "book-sources-added",
                shown = grouped(u64::from(library.added)),
                count = library.added,
                library = library.name.as_str()
            ),
            is_error: false,
        })
        .collect()
}

fn end_with_fault(queue: &BookQueue) -> Option<QueueEnd> {
    let (first, fault) = queue.failed().next()?;
    let numbers = Numbers::of(queue);
    let library = queue.library(&first.library);
    let name = library.map_or("", |library| &library.name);
    let computer = library.and_then(|library| library.computer.as_deref());
    let one = numbers.count == 1;
    let mut sentences: Vec<String> = ends_of(queue).into_iter().map(|end| end.message).collect();
    sentences.push(if one {
        text!(
            "book-sources-added-one-failed",
            title = first.title.as_str()
        )
    } else if numbers.added == 0 {
        text!(
            "book-sources-added-none",
            shown = grouped(numbers.count as u64),
            count = numbers.count
        )
    } else {
        text!(
            "book-sources-added-failed",
            shown = grouped(numbers.failed as u64),
            count = numbers.failed
        )
    });
    let title = (!one).then_some(first.title.as_str());
    sentences.push(fault_text(fault, title, name, computer));
    Some(QueueEnd {
        message: join_sentences(sentences),
        is_error: true,
    })
}

impl ViewState {
    /// `covered`: a reader is over the window. The words and the toasts then wait until it closes.
    pub fn apply_book_queue(&mut self, seq: u64, queue: BookQueue, covered: bool) -> QueueApplied {
        if !self.book_sources.queue_asks.is_latest(seq) {
            return QueueApplied::default();
        }
        let before = std::mem::replace(&mut self.book_sources.queue, queue);
        let changed = before != self.book_sources.queue;
        let arrived = changed && self.take_arrived(&before);
        if changed {
            self.follow_source_states();
        }
        let mut applied = QueueApplied {
            changed,
            arrived,
            ..QueueApplied::default()
        };
        if !covered {
            self.tell_queue(&mut applied);
        }
        applied
    }

    fn tell_queue(&mut self, applied: &mut QueueApplied) {
        let queue = &self.book_sources.queue;
        let state = queue.state;
        let told = std::mem::replace(&mut self.book_sources.told, state);
        if told == state {
            return;
        }
        let queue = &self.book_sources.queue;
        match state {
            BookQueueState::Idle | BookQueueState::Ended { shown: true } => {}
            BookQueueState::Running => {
                applied.said = self.queue_notice().map(|notice| notice.spoken);
            }
            BookQueueState::Stopped(stop) => {
                let words = stop_spoken(queue, stop);
                applied.fault = self.queue_has_fault().then(|| words.clone());
                applied.said = Some(words);
            }
            BookQueueState::Ended { shown: false } => {
                applied.end_shown = true;
                match end_with_fault(queue) {
                    None => applied.ends = ends_of(queue),
                    Some(_) if self.shows_queue_notice() => {
                        applied.said = self.queue_notice().map(|notice| notice.spoken);
                    }
                    Some(end) => applied.ends = vec![end],
                }
            }
        }
    }

    /// A book that left the queue while its library got books keeps its full bar until the answer
    /// about the files: without this, "Download" would show for a moment.
    fn take_arrived(&mut self, before: &BookQueue) -> bool {
        let Some(library) = self.library.current.clone() else {
            return false;
        };
        let sources = &mut self.book_sources;
        let added = |queue: &BookQueue| queue.library(&library).map_or(0, |library| library.added);
        let (was, now) = (added(before), added(&sources.queue));
        if now == was || now == 0 {
            return false;
        }
        let here = |book: &&QueuedBook| book.library == library;
        let stay: HashSet<(&str, &str)> = sources
            .queue
            .books
            .iter()
            .filter(here)
            .map(|book| (book.source.as_str(), book.entry.as_str()))
            .collect();
        let left = before.books.iter().filter(here).filter(|book| {
            !matches!(book.state, QueuedBookState::Failed(_))
                && !stay.contains(&(book.source.as_str(), book.entry.as_str()))
        });
        let left: Vec<String> = left.map(|book| book.entry.clone()).collect();
        sources.arriving.extend(left);
        // An answer from before the arrival does not have these books.
        sources.files_asks.end_all();
        true
    }
}

#[cfg(test)]
#[path = "end_tests.rs"]
mod tests;
