use ryn_api::test_book_rows::book_row as row;
use std::collections::BTreeMap;

use parking_lot::Mutex;
use ryn_api::{
    ApiResult, BookDetail, BookId, BookOrigin, BookRow, BookVoice, Connection, LibraryId,
    LinkState, PartialBackend, RefusedBook, RefusedNote, SeriesGroup, Target, Timestamp,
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
        only_notes: false,
    }
}

fn detail(row: BookRow) -> BookDetail {
    BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        guest_sees: None,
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

    state.notices.message = None;
    let next = check(&mut state, &backend);
    assert_eq!(state.toast(), None);
    assert_eq!(next.version, VersionStep::Ignore);
}

#[test]
fn two_refused_books_give_one_toast_with_the_count_of_the_other_book() {
    let mut state = remote_state();
    state.book.selected = Some(BookId(2));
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
    let backend = Refusing::new(vec![refused("main", 1, Some("Middlemarch"))]);
    let poll = poll_server(
        &backend,
        PollRequest {
            check: true,
            remote: true,
            away: false,
            asks: false,
            words: false,
            library: Some(main_library()),
        },
    );
    assert_eq!(*backend.log.lock(), vec!["check", "take"]);
    assert_eq!(poll.refused, vec![refused("main", 1, Some("Middlemarch"))]);
}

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

#[test]
fn a_book_with_only_refused_notes_reloads_without_a_second_message() {
    let mut state = remote_state();
    state.screen = Screen::Book;
    state.book.selected = Some(BookId(1));
    let only_notes = RefusedBook {
        only_notes: true,
        ..refused("main", 1, Some("Middlemarch"))
    };
    let follow_up = check(&mut state, &Refusing::new(vec![only_notes]));
    assert_eq!(state.toast(), None);
    assert_eq!(
        follow_up.version,
        VersionStep::Reload {
            load_detail: Some(BookId(1))
        }
    );
}

#[test]
fn the_check_of_this_mac_shows_a_refused_note_and_keeps_it_when_the_read_fails() {
    struct Keeps(bool);
    impl PartialBackend for Keeps {
        fn refused_notes(&self) -> ApiResult<Vec<RefusedNote>> {
            if self.0 {
                return Err(ryn_api::ApiError::other("the file is not readable"));
            }
            Ok(vec![RefusedNote {
                id: "a".to_owned(),
                server_id: "imac".to_owned(),
                server_name: NAME.to_owned(),
                library: main_library(),
                book: BookId(1),
                title: None,
                text: "My plan.".to_owned(),
                highlight: None,
            }])
        }
    }
    let mut state = ViewState::default();
    for fails in [false, true] {
        let request = state.poll_request(1, 2);
        assert!(!request.remote);
        let follow_up = state.apply_poll(poll_server(&Keeps(fails), request), false, Timestamp(0));
        assert_eq!(follow_up.redraw, !fails);
        let shown = state.server.refused_notes.shown();
        assert_eq!(
            shown.map(|shown| shown.texts),
            Some(vec!["My plan.".to_owned()])
        );
    }
}
