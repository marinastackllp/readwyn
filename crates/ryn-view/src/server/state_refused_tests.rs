//! The changes from offline that the other Mac refused for good: the check of the server
//! takes the books after the check of the connection, shows one error toast that names
//! them, and reloads the books of the current library (`docs/features.md`, "Optimistic
//! changes").

use std::collections::BTreeMap;

use parking_lot::Mutex;
use ryn_api::{
    ApiResult, BookDetail, BookId, BookOrigin, BookRow, BookVoice, Connection, Format, LibraryId,
    LinkState, PartialBackend, RefusedBook, SeriesGroup, Target, Timestamp,
};

use super::{PollRequest, VersionStep};
use crate::server::actions::poll_server;
use crate::state::{Screen, ViewState};

const NAME: &str = "Sid’s iMac";

fn another_mac() -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "host:1".to_owned(),
        },
        state: LinkState::Connected,
        ..Connection::this_mac(NAME)
    }
}

fn main_library() -> LibraryId {
    LibraryId("main".to_owned())
}

fn refused(library: &str, book: u64, title: Option<&str>) -> RefusedBook {
    RefusedBook {
        library: LibraryId(library.to_owned()),
        book: BookId(book),
        title: title.map(str::to_owned),
    }
}

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.to_owned(),
        authors: vec![],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        series_group: None,
    }
}

fn detail(row: BookRow) -> BookDetail {
    BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        row,
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: BTreeMap::new(),
        genres: vec![],
        tags: vec![],
        page_count: None,
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: BookVoice {
            automatic: None,
            source: None,
            chosen: None,
        },
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: BookOrigin::Added,
        time_left_seconds: None,
        comic: None,
        section: Default::default(),
    }
}

/// The window shows the library "main" of another Mac that is connected. The list has
/// Middlemarch, and the series Barsetshire with Persuasion.
fn remote_state() -> ViewState {
    let mut state = ViewState::default();
    state.server.connection = another_mac();
    state.library.current = Some(main_library());
    let mut series = row(10, "The Warden");
    series.series_group = Some(Box::new(SeriesGroup {
        name: "Barsetshire".to_owned(),
        rows: vec![row(10, "The Warden"), row(2, "Persuasion")],
        size: None,
        read: None,
    }));
    state.library.rows = vec![row(1, "Middlemarch"), series];
    state
}

/// Another Mac that is connected, and the books whose changes it refused. The calls go to
/// `log` in their order.
struct Refusing {
    refused: Mutex<Vec<RefusedBook>>,
    log: Mutex<Vec<&'static str>>,
}

impl Refusing {
    fn new(refused: Vec<RefusedBook>) -> Refusing {
        Refusing {
            refused: Mutex::new(refused),
            log: Mutex::new(Vec::new()),
        }
    }
}

impl PartialBackend for Refusing {
    fn connection(&self) -> ApiResult<Connection> {
        self.log.lock().push("connection");
        Ok(another_mac())
    }

    fn check_connection(&self) -> ApiResult<Connection> {
        self.log.lock().push("check");
        Ok(another_mac())
    }

    fn take_refused_books(&self) -> ApiResult<Vec<RefusedBook>> {
        self.log.lock().push("take");
        Ok(std::mem::take(&mut *self.refused.lock()))
    }
}

/// One check of the server and its apply, as `watch_server` runs them.
fn check(state: &mut ViewState, backend: &Refusing) -> super::PollFollowUp {
    let request = state.poll_request(1, 2);
    let poll = poll_server(backend, request);
    state.apply_poll(poll, false, Timestamp(0))
}

fn toast_text(state: &ViewState) -> String {
    let Some(toast) = state.toast() else {
        panic!("no toast");
    };
    assert!(toast.error, "the toast of refused changes is an error");
    toast.text
}

#[test]
fn a_refused_book_of_the_library_shows_one_error_toast_and_reloads_the_list_and_the_book() {
    let mut state = remote_state();
    state.screen = Screen::Book;
    state.book.selected = Some(BookId(1));
    let backend = Refusing::new(vec![refused("main", 1, Some("Middlemarch"))]);

    let follow_up = check(&mut state, &backend);

    assert_eq!(
        toast_text(&state),
        "Sid’s iMac did not take your offline changes to Middlemarch. It shows what Sid’s iMac has."
    );
    assert_eq!(state.notices.given, 1, "one toast");
    assert_eq!(
        follow_up.version,
        VersionStep::Reload {
            load_detail: Some(BookId(1))
        }
    );

    // The next check has no refused book: no toast, and no reload.
    state.notices.message = None;
    let next = check(&mut state, &backend);
    assert_eq!(state.toast(), None);
    assert_eq!(next.version, VersionStep::Ignore);
}

#[test]
fn two_refused_books_give_one_toast_with_the_count_of_the_other_book() {
    // Persuasion is in a series group of the list, and the reply has no title for it.
    // Walden is a book of another library: it counts for the toast, not for the reload.
    let mut state = remote_state();
    let backend = Refusing::new(vec![
        refused("main", 2, None),
        refused("other", 9, Some("Walden")),
    ]);

    let follow_up = check(&mut state, &backend);

    assert_eq!(
        toast_text(&state),
        "Sid’s iMac did not take your offline changes to Persuasion and 1 more book. They show \
         what Sid’s iMac has."
    );
    assert_eq!(state.notices.given, 1, "one toast for the whole check");
    // The library screen shows: the list loads again, and no detail.
    assert_eq!(follow_up.version, VersionStep::Reload { load_detail: None });
}

#[test]
fn a_refused_book_of_another_library_shows_the_toast_and_reloads_nothing() {
    let mut state = remote_state();
    state.screen = Screen::Book;
    state.book.selected = Some(BookId(9));
    let backend = Refusing::new(vec![refused("other", 9, Some("Walden"))]);

    let follow_up = check(&mut state, &backend);

    assert_eq!(
        toast_text(&state),
        "Sid’s iMac did not take your offline changes to Walden. It shows what Sid’s iMac has."
    );
    assert!(
        !matches!(follow_up.version, VersionStep::Reload { .. }),
        "{:?}",
        follow_up.version
    );
}

#[test]
fn a_book_without_a_known_title_counts_but_is_not_named() {
    // Book 7 of another library has no title. Book 5 is not in the list (a filter hides
    // it), but the book screen shows it: its title comes from the detail.
    let mut state = remote_state();
    state.screen = Screen::Book;
    state.book.selected = Some(BookId(5));
    state.book.detail = Some(detail(row(5, "Jane Eyre")));
    let backend = Refusing::new(vec![
        refused("other", 7, None),
        refused("main", 5, None),
        refused("main", 1, None),
    ]);

    let follow_up = check(&mut state, &backend);

    assert_eq!(
        toast_text(&state),
        "Sid’s iMac did not take your offline changes to Jane Eyre and 2 more books. They show \
         what Sid’s iMac has."
    );
    assert_eq!(
        follow_up.version,
        VersionStep::Reload {
            load_detail: Some(BookId(5))
        }
    );
}

#[test]
fn refused_books_without_any_known_title_give_a_toast_with_their_count() {
    let mut state = remote_state();
    let backend = Refusing::new(vec![refused("main", 4, None), refused("other", 7, None)]);

    let follow_up = check(&mut state, &backend);

    let toast = state.toast().expect("a toast");
    assert!(toast.error);
    assert_eq!(
        toast.text,
        "Sid’s iMac did not take your offline changes to 2 books. They show what Sid’s iMac has."
    );
    assert_eq!(follow_up.version, VersionStep::Reload { load_detail: None });
}

#[test]
fn the_check_takes_the_refused_books_after_the_check_of_the_connection() {
    // The check of the connection can send the queue: the server refuses a change then.
    let backend = Refusing::new(vec![refused("main", 1, Some("Middlemarch"))]);
    let poll = poll_server(
        &backend,
        PollRequest {
            check: true,
            remote: true,
            away: false,
            asks: false,
            library: Some(main_library()),
        },
    );
    assert_eq!(*backend.log.lock(), vec!["check", "take"]);
    assert_eq!(poll.refused, vec![refused("main", 1, Some("Middlemarch"))]);
}

/// The libraries of this Mac: the check never asks for refused books.
struct ThisMac;

impl PartialBackend for ThisMac {
    fn take_refused_books(&self) -> ApiResult<Vec<RefusedBook>> {
        panic!("the check of this Mac asks for refused books");
    }
}

#[test]
fn a_check_of_this_mac_does_not_ask_for_refused_books() {
    let mut state = ViewState::default();
    state.library.current = Some(main_library());
    let request = state.poll_request(15, 2);
    assert!(!request.remote);
    let poll = poll_server(&ThisMac, request);
    assert!(poll.refused.is_empty());
    let follow_up = state.apply_poll(poll, false, Timestamp(0));
    assert_eq!(state.toast(), None);
    assert!(!matches!(follow_up.version, VersionStep::Reload { .. }));
}

#[test]
fn a_failed_take_gives_no_refused_book() {
    struct Failing;
    impl PartialBackend for Failing {
        fn connection(&self) -> ApiResult<Connection> {
            Ok(another_mac())
        }

        fn take_refused_books(&self) -> ApiResult<Vec<RefusedBook>> {
            Err(ryn_api::ApiError::other("the queue is not readable"))
        }
    }
    let mut state = remote_state();
    let poll = poll_server(&Failing, state.poll_request(1, 2));
    assert!(poll.refused.is_empty());
    state.apply_poll(poll, false, Timestamp(0));
    assert_eq!(state.toast(), None);
}
