use ryn_api::server::{download_size_done, download_size_label};
use ryn_api::{
    BookQueue, BookQueueControl, BookQueueFault, BookQueueLibrary, BookQueueState, BookQueueStop,
    Timestamp,
};
use ryn_text::{join_sentences, text};

use super::actions::QueueRequest;
use crate::format::grouped;
use crate::state::{Screen, ViewState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Running,
    /// "Stop" of the user, so it is no fault.
    Stopped,
    Fault,
    Unreachable,
    Failed,
    Offline,
    OldList,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeAction {
    Stop,
    Continue,
    CancelDownload,
    TryAgainFailed,
    TryAgainList,
    Show,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeButton {
    pub action: NoticeAction,
    pub label: &'static str,
    /// `None`: the label says all.
    pub spoken: Option<String>,
}

impl NoticeButton {
    fn new(action: NoticeAction, label: &'static str, spoken: Option<String>) -> NoticeButton {
        NoticeButton {
            action,
            label,
            spoken,
        }
    }

    fn stop() -> NoticeButton {
        let spoken = text!("book-sources-stop-spoken").to_owned();
        NoticeButton::new(NoticeAction::Stop, text!("book-sources-stop"), Some(spoken))
    }

    fn go_on() -> NoticeButton {
        let spoken = text!("book-sources-continue-spoken").to_owned();
        NoticeButton::new(
            NoticeAction::Continue,
            text!("book-sources-continue"),
            Some(spoken),
        )
    }

    fn cancel() -> NoticeButton {
        NoticeButton::new(
            NoticeAction::CancelDownload,
            text!("book-sources-cancel"),
            None,
        )
    }
}

/// The notice over the head of the page. One shows at a time: the queue goes before the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub kind: NoticeKind,
    pub title: String,
    /// The present book, in grey after the title.
    pub now: Option<String>,
    pub line: String,
    /// The part of the whole queue that is here, from 0 to 1.
    pub share: Option<f32>,
    pub buttons: Vec<NoticeButton>,
    pub dismiss: bool,
    pub spoken: String,
}

/// A title before a sentence of a screen reader.
pub(super) fn sentence(title: &str) -> String {
    text!("book-sources-sentence", title = title)
}

impl Notice {
    pub(super) fn of_list(title: &str, line: String, offline: bool) -> Notice {
        let again = NoticeButton::new(
            NoticeAction::TryAgainList,
            text!("book-sources-list-try-again"),
            None,
        );
        Notice {
            kind: if offline {
                NoticeKind::Offline
            } else {
                NoticeKind::OldList
            },
            title: title.to_owned(),
            now: None,
            spoken: join_sentences([sentence(title), line.clone()]),
            line,
            share: None,
            buttons: vec![again],
            dismiss: false,
        }
    }

    pub fn of_queue(&self) -> bool {
        !matches!(self.kind, NoticeKind::Offline | NoticeKind::OldList)
    }
}

/// The section of the downloads in the sidebar.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueCard {
    pub kind: NoticeKind,
    pub title: String,
    pub line: String,
    pub share: Option<f32>,
    pub buttons: Vec<NoticeButton>,
    /// The section is one button that opens the page. The text is its description.
    pub opens: Option<String>,
}

struct StopTexts {
    kind: NoticeKind,
    title: String,
    reason: Option<String>,
    step: Option<&'static str>,
}

impl StopTexts {
    fn new(stop: BookQueueStop, library: Option<&BookQueueLibrary>) -> StopTexts {
        let name = library.map_or("", |library| &library.name);
        let far = library.and_then(|library| library.computer.as_deref());
        let computer = far.unwrap_or(name);
        let (title, reason) = match (stop, far) {
            (BookQueueStop::User, _) => (text!("book-sources-stopped").to_owned(), None),
            (BookQueueStop::DiskFull, _) | (BookQueueStop::LibraryDiskFull, None) => (
                text!("book-sources-stopped-disk-full").to_owned(),
                Some(text!("book-sources-reason-disk-full").to_owned()),
            ),
            (BookQueueStop::DiskError, _) => (
                text!("book-sources-stopped-disk-error").to_owned(),
                Some(text!("book-sources-reason-disk-error").to_owned()),
            ),
            (BookQueueStop::NoNetwork, _) => (
                text!("book-sources-stopped-network").to_owned(),
                Some(text!("book-sources-reason-network").to_owned()),
            ),
            (BookQueueStop::LibraryOutOfReach, Some(computer)) => (
                text!("book-sources-stopped-library", computer = computer),
                Some(text!("book-sources-reason-library", computer = computer)),
            ),
            (BookQueueStop::LibraryOutOfReach, None) => (
                text!("book-sources-stopped-library-here", library = name),
                Some(text!("book-sources-reason-library-here", library = name)),
            ),
            (BookQueueStop::LibraryDiskFull, Some(computer)) => (
                text!("book-sources-stopped-library-full", computer = computer),
                Some(text!(
                    "book-sources-reason-library-full",
                    computer = computer
                )),
            ),
            (BookQueueStop::NotAllowed, _) => (
                text!("book-sources-stopped-access", computer = computer),
                Some(text!("book-sources-reason-access", computer = computer)),
            ),
            (BookQueueStop::LibraryGone, _) => (
                text!("book-sources-stopped-gone", library = name),
                Some(text!("book-sources-reason-gone", library = name)),
            ),
        };
        let step = match (stop, far) {
            (BookQueueStop::DiskFull, _) | (BookQueueStop::LibraryDiskFull, None) => {
                Some(text!("book-sources-step-space"))
            }
            (BookQueueStop::LibraryDiskFull, Some(_)) => {
                Some(text!("book-sources-step-space-there"))
            }
            _ => None,
        };
        let kind = match stop {
            BookQueueStop::User => NoticeKind::Stopped,
            BookQueueStop::NoNetwork | BookQueueStop::LibraryOutOfReach => NoticeKind::Unreachable,
            _ => NoticeKind::Fault,
        };
        StopTexts {
            kind,
            title,
            reason,
            step,
        }
    }
}

/// The reason of one book, after its title or alone.
pub(super) fn fault_text(
    fault: BookQueueFault,
    title: Option<&str>,
    library: &str,
    computer: Option<&str>,
) -> String {
    let computer = computer.unwrap_or(library);
    match (fault, title) {
        (BookQueueFault::DamagedFile, Some(title)) => {
            text!("book-sources-fault-damaged", title = title)
        }
        (BookQueueFault::DamagedFile, None) => text!("book-sources-fault-alone-damaged").to_owned(),
        (BookQueueFault::NotOnServer, Some(title)) => {
            text!("book-sources-fault-missing", title = title)
        }
        (BookQueueFault::NotOnServer, None) => text!("book-sources-fault-alone-missing").to_owned(),
        (BookQueueFault::LibraryRefused, Some(title)) => {
            text!(
                "book-sources-fault-refused",
                title = title,
                library = library
            )
        }
        (BookQueueFault::LibraryRefused, None) => {
            text!("book-sources-fault-alone-refused", library = library)
        }
        (BookQueueFault::LibraryGone, Some(title)) => {
            text!("book-sources-fault-gone", title = title, library = library)
        }
        (BookQueueFault::LibraryGone, None) => {
            text!("book-sources-fault-alone-gone", library = library)
        }
        (BookQueueFault::NotAllowed, Some(title)) => {
            text!(
                "book-sources-fault-access",
                title = title,
                computer = computer
            )
        }
        (BookQueueFault::NotAllowed, None) => {
            text!("book-sources-fault-alone-access", computer = computer)
        }
    }
}

/// The numbers of a queue: "Downloading 4 of 12 books" has the place 4 and the count 12.
pub(super) struct Numbers {
    pub added: usize,
    pub failed: usize,
    pub count: usize,
}

impl Numbers {
    pub(super) fn of(queue: &BookQueue) -> Numbers {
        let added = queue.added() as usize;
        Numbers {
            added,
            failed: queue.failed().count(),
            count: added + queue.books.len(),
        }
    }

    fn place(&self) -> usize {
        (self.added + self.failed + 1).min(self.count)
    }

    fn waiting(&self) -> usize {
        self.count - self.added - self.failed
    }
}

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;

enum Left {
    Minutes(u64),
    Hours(u64),
}

impl Left {
    fn of(seconds: u64) -> Left {
        let minutes = seconds.div_ceil(MINUTE).max(1);
        if minutes < 60 {
            Left::Minutes(minutes)
        } else {
            Left::Hours((seconds + HOUR / 2) / HOUR)
        }
    }

    fn after_a_line(seconds: u64) -> String {
        match Left::of(seconds) {
            Left::Minutes(minutes) => {
                text!("book-sources-left-minutes", minutes = grouped(minutes))
            }
            Left::Hours(hours) => text!("book-sources-left-hours", hours = grouped(hours)),
        }
    }

    fn alone(seconds: u64) -> String {
        match Left::of(seconds) {
            Left::Minutes(minutes) => {
                text!(
                    "book-sources-left-alone-minutes",
                    minutes = grouped(minutes)
                )
            }
            Left::Hours(hours) => text!("book-sources-left-alone-hours", hours = grouped(hours)),
        }
    }
}

fn with_time_left(line: String, seconds: Option<u64>) -> String {
    match seconds {
        Some(seconds) => text!(
            "book-sources-line-left",
            line = line,
            left = Left::after_a_line(seconds)
        ),
        None => line,
    }
}

pub(super) fn share(done: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (done as f64 / total as f64).clamp(0.0, 1.0) as f32
    }
}

pub(super) fn bytes_line(done: u64, total: u64) -> String {
    text!(
        "book-sources-bytes",
        done = download_size_done(done, total),
        size = download_size_label(total)
    )
}

/// "3 of 12 books are in Home library."
fn arrived_line(queue: &BookQueue, numbers: &Numbers) -> String {
    let library = queue.libraries.first().map_or("", |library| &library.name);
    if let ([book], 1) = (queue.books.as_slice(), numbers.count) {
        return text!(
            "book-sources-arrived-one",
            title = book.title.as_str(),
            library = library
        );
    }
    let (added, shown) = (grouped(numbers.added as u64), grouped(numbers.count as u64));
    if queue.libraries.len() > 1 {
        text!(
            "book-sources-arrived-somewhere",
            added = added,
            shown = shown,
            count = numbers.count
        )
    } else {
        text!(
            "book-sources-arrived",
            added = added,
            shown = shown,
            count = numbers.count,
            library = library
        )
    }
}

fn wait_line(waiting: usize) -> String {
    text!(
        "book-sources-wait",
        shown = grouped(waiting as u64),
        count = waiting
    )
}

fn lost_line(waiting: usize) -> String {
    text!(
        "book-sources-lost",
        shown = grouped(waiting as u64),
        count = waiting
    )
}

fn present_library(queue: &BookQueue) -> Option<&BookQueueLibrary> {
    queue.library(&queue.present()?.library)
}

/// What stands beside "Continue" on the page of a book.
pub(super) fn stop_words(queue: &BookQueue, stop: BookQueueStop) -> Option<String> {
    let texts = StopTexts::new(stop, present_library(queue));
    match texts.reason {
        Some(reason) => Some(join_sentences(
            [Some(reason), texts.step.map(str::to_owned)]
                .into_iter()
                .flatten(),
        )),
        None => {
            let waiting = Numbers::of(queue).waiting();
            (waiting > 1).then(|| wait_line(waiting))
        }
    }
}

/// After "Stop" or a fault: the title and the line of the notice.
pub(super) fn stop_spoken(queue: &BookQueue, stop: BookQueueStop) -> String {
    let notice = stopped_notice(queue, stop);
    notice.spoken
}

fn stopped_notice(queue: &BookQueue, stop: BookQueueStop) -> Notice {
    let texts = StopTexts::new(stop, present_library(queue));
    let numbers = Numbers::of(queue);
    let line = match stop {
        BookQueueStop::LibraryGone => lost_line(numbers.waiting()),
        BookQueueStop::User if numbers.count > 1 => {
            join_sentences([arrived_line(queue, &numbers), wait_line(numbers.waiting())])
        }
        _ => join_sentences(
            [
                texts.step.map(str::to_owned),
                Some(arrived_line(queue, &numbers)),
            ]
            .into_iter()
            .flatten(),
        ),
    };
    let title = match texts.kind {
        NoticeKind::Stopped => sentence(&texts.title),
        _ => texts.title.clone(),
    };
    Notice {
        kind: texts.kind,
        title: texts.title,
        now: None,
        spoken: join_sentences([title, line.clone()]),
        line,
        share: None,
        buttons: match stop {
            BookQueueStop::LibraryGone => vec![NoticeButton::cancel()],
            _ => vec![NoticeButton::go_on(), NoticeButton::cancel()],
        },
        dismiss: false,
    }
}

fn failed_notice(queue: &BookQueue) -> Option<Notice> {
    let (first, fault) = queue.failed().next()?;
    let numbers = Numbers::of(queue);
    let library = queue.library(&first.library);
    let name = library.map_or("", |library| &library.name);
    let computer = library.and_then(|library| library.computer.as_deref());
    let shown = grouped(numbers.count as u64);
    let title = if numbers.count == 1 {
        text!("book-sources-failed-one", title = first.title.as_str())
    } else if numbers.added == 0 {
        text!(
            "book-sources-failed-all",
            shown = shown,
            count = numbers.count
        )
    } else {
        text!(
            "book-sources-failed",
            failed = grouped(numbers.failed as u64),
            shown = shown,
            count = numbers.count
        )
    };
    let reason = fault_text(
        fault,
        (numbers.count > 1).then_some(first.title.as_str()),
        name,
        computer,
    );
    let others = (numbers.added > 0).then(|| {
        let shown = grouped(numbers.added as u64);
        if queue.libraries.len() > 1 {
            text!(
                "book-sources-others-somewhere",
                shown = shown,
                count = numbers.added
            )
        } else {
            text!(
                "book-sources-others",
                shown = shown,
                count = numbers.added,
                library = name
            )
        }
    });
    let line = join_sentences([Some(reason), others].into_iter().flatten());
    let again = if numbers.failed == 1 {
        text!(
            "book-sources-try-again-spoken",
            title = first.title.as_str()
        )
    } else {
        text!(
            "book-sources-try-again-many-spoken",
            shown = grouped(numbers.failed as u64),
            count = numbers.failed
        )
    };
    Some(Notice {
        kind: NoticeKind::Failed,
        spoken: join_sentences([sentence(&title), line.clone()]),
        title,
        now: None,
        line,
        share: None,
        buttons: vec![NoticeButton::new(
            NoticeAction::TryAgainFailed,
            text!("book-sources-try-again"),
            Some(again),
        )],
        dismiss: true,
    })
}

impl ViewState {
    pub fn queue_runs(&self) -> bool {
        self.book_sources.queue.state == BookQueueState::Running
    }

    /// The queue stopped, and not by the user.
    pub fn queue_has_fault(&self) -> bool {
        matches!(self.book_sources.queue.state,
            BookQueueState::Stopped(stop) if stop != BookQueueStop::User)
    }

    /// The page with the grid has the notice. Each other page has the section of the sidebar.
    pub fn shows_queue_notice(&self) -> bool {
        self.screen == Screen::BookSources && self.book_sources.open.is_none() && self.is_admin()
    }

    /// The library of the present book is not the one of the window.
    fn queue_elsewhere(&self) -> bool {
        self.book_sources
            .queue
            .present()
            .is_some_and(|book| Some(&book.library) != self.window_library())
    }

    pub fn source_notice(&self, now: Timestamp) -> Option<Notice> {
        self.queue_notice()
            .or_else(|| self.book_sources.list_notice(now))
    }

    pub(super) fn queue_notice(&self) -> Option<Notice> {
        let queue = &self.book_sources.queue;
        match queue.state {
            BookQueueState::Idle => None,
            BookQueueState::Running => self.running_notice(),
            BookQueueState::Stopped(stop) => Some(stopped_notice(queue, stop)),
            BookQueueState::Ended { .. } => failed_notice(queue),
        }
    }

    fn running_notice(&self) -> Option<Notice> {
        let queue = &self.book_sources.queue;
        let numbers = Numbers::of(queue);
        let present = queue.present()?;
        let place = grouped(numbers.place() as u64);
        let shown = grouped(numbers.count as u64);
        let (title, now) = if numbers.count == 1 {
            let title = text!("book-sources-running-one", title = present.title.as_str());
            (title, None)
        } else {
            let title = match present_library(queue).filter(|_| self.queue_elsewhere()) {
                Some(library) => text!(
                    "book-sources-running-to",
                    place = place,
                    shown = shown,
                    count = numbers.count,
                    library = library.name.as_str()
                ),
                None => text!(
                    "book-sources-running",
                    place = place,
                    shown = shown,
                    count = numbers.count
                ),
            };
            let now = text!("book-sources-running-now", title = present.title.as_str());
            (title, Some(now))
        };
        let bytes = bytes_line(queue.done, queue.total);
        let line = if numbers.failed == 0 {
            bytes
        } else {
            text!(
                "book-sources-bytes-failed",
                shown = grouped(numbers.failed as u64),
                count = numbers.failed,
                line = bytes
            )
        };
        Some(Notice {
            kind: NoticeKind::Running,
            spoken: title.clone(),
            title,
            now,
            line: with_time_left(line, queue.seconds_left),
            share: Some(share(queue.done, queue.total)),
            buttons: vec![NoticeButton::stop()],
            dismiss: false,
        })
    }

    /// `None` on the page with the notice, and if no download runs or waits.
    pub fn queue_card(&self) -> Option<QueueCard> {
        if self.shows_queue_notice() {
            return None;
        }
        let queue = &self.book_sources.queue;
        let elsewhere = self.queue_elsewhere();
        let can_show = !elsewhere && self.can_open_book_source();
        let numbers = Numbers::of(queue);
        let library = present_library(queue);
        match queue.state {
            BookQueueState::Idle | BookQueueState::Ended { .. } => None,
            BookQueueState::Running => {
                queue.present()?;
                let one = numbers.count == 1;
                let line = if one {
                    queue.seconds_left.map(Left::alone).unwrap_or_default()
                } else {
                    let place = grouped(numbers.place() as u64);
                    let count = grouped(numbers.count as u64);
                    let place = match library.filter(|_| elsewhere) {
                        Some(library) => text!(
                            "book-sources-card-place-to",
                            place = place,
                            count = count,
                            library = library.name.as_str()
                        ),
                        None => text!("book-sources-card-place", place = place, count = count),
                    };
                    with_time_left(place, queue.seconds_left)
                };
                Some(QueueCard {
                    kind: NoticeKind::Running,
                    title: if one {
                        text!("book-sources-card-one").to_owned()
                    } else {
                        text!("book-sources-card").to_owned()
                    },
                    line,
                    share: Some(share(queue.done, queue.total)),
                    buttons: if can_show {
                        Vec::new()
                    } else {
                        vec![NoticeButton::stop()]
                    },
                    opens: can_show.then(|| {
                        text!(
                            "book-sources-card-opens",
                            source = self.book_sources.source_name()
                        )
                    }),
                })
            }
            BookQueueState::Stopped(stop) => {
                let texts = StopTexts::new(stop, library);
                let waiting = numbers.waiting();
                let gone = stop == BookQueueStop::LibraryGone;
                let wait = match library.filter(|_| elsewhere) {
                    _ if gone => lost_line(waiting),
                    Some(library) => text!(
                        "book-sources-wait-for",
                        shown = grouped(waiting as u64),
                        count = waiting,
                        library = library.name.as_str()
                    ),
                    None => wait_line(waiting),
                };
                let show = NoticeButton::new(
                    NoticeAction::Show,
                    text!("book-sources-show"),
                    Some(text!(
                        "book-sources-show-spoken",
                        source = self.book_sources.source_name()
                    )),
                );
                Some(QueueCard {
                    kind: texts.kind,
                    title: text!("book-sources-stopped").to_owned(),
                    line: join_sentences([texts.reason, Some(wait)].into_iter().flatten()),
                    share: None,
                    buttons: if gone {
                        vec![NoticeButton::cancel()]
                    } else if can_show {
                        vec![show, NoticeButton::go_on()]
                    } else {
                        vec![NoticeButton::go_on(), NoticeButton::cancel()]
                    },
                    opens: None,
                })
            }
        }
    }

    /// The request of a button of the notice or of the sidebar. `None`: it asks nothing of the
    /// queue.
    pub fn notice_request(&mut self, action: NoticeAction) -> Option<QueueRequest> {
        let control = match action {
            NoticeAction::Stop => BookQueueControl::Stop,
            NoticeAction::Continue => BookQueueControl::Continue,
            NoticeAction::CancelDownload => return Some(self.dismiss_queue()),
            NoticeAction::TryAgainFailed => BookQueueControl::TryAgainAll,
            NoticeAction::TryAgainList | NoticeAction::Show => return None,
        };
        Some(QueueRequest::Control(control))
    }

    /// "Dismiss" and "Cancel download". The queue forgets the failed books, so the page keeps
    /// their marks.
    pub fn dismiss_queue(&mut self) -> QueueRequest {
        let library = self.library.current.clone();
        let sources = &mut self.book_sources;
        let failed: Vec<(String, BookQueueFault)> = sources
            .queue
            .failed()
            .filter(|(book, _)| Some(&book.library) == library.as_ref())
            .map(|(book, fault)| (book.entry.clone(), fault))
            .collect();
        if self.screen == Screen::BookSources {
            sources.marks.extend(failed);
        }
        QueueRequest::Control(BookQueueControl::DismissAll)
    }
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
