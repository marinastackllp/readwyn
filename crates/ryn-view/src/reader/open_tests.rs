use super::*;
use ryn_api::{
    BookDetail, BookId, BookRow, Format, Level, LibraryId, LinkState, Target, Timestamp,
};
use std::collections::BTreeMap;

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn target() -> BookTarget {
    BookTarget {
        library: library(),
        book: BookId(1),
    }
}

fn selected() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.book.selected = Some(BookId(1));
    state
}

fn detail(title: &str) -> BookDetail {
    BookDetail {
        row: BookRow {
            id: BookId(1),
            title: title.into(),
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
        },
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
        voice: Default::default(),
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        section: Default::default(),
        comic: None,
        spine: None,
        file_spine: false,
        narrated: false,
    }
}

#[test]
fn opening_the_reader_needs_a_library_and_a_book() {
    let mut state = ViewState::default();
    state.book.selected = Some(BookId(1));
    assert_eq!(state.begin_open_reader(false), OpenReaderStart::NoBook);

    let mut state = ViewState::default();
    state.library.current = Some(library());
    assert_eq!(state.begin_open_reader(false), OpenReaderStart::NoBook);
    assert_eq!(state.notices.message, None);
}

#[test]
fn a_book_away_names_its_title_and_does_not_open() {
    let mut state = selected();
    state.book.detail = Some(detail("Middlemarch"));
    state.book.private_reading = true;
    state.server.connection.state = LinkState::Unreachable;
    assert_eq!(state.begin_open_reader(false), OpenReaderStart::Away);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Middlemarch is not available offline. It opens when its library is back.")
    );
    assert!(!state.notices.is_error);
    assert!(state.book.private_reading);
}

#[test]
fn a_book_away_without_its_detail_is_this_book() {
    let mut state = selected();
    state.server.connection.state = LinkState::Unreachable;
    assert_eq!(state.begin_open_reader(false), OpenReaderStart::Away);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("This book is not available offline. It opens when its library is back.")
    );
}

#[test]
fn the_reader_opens_with_the_private_choice() {
    let mut state = selected();
    assert_eq!(
        state.begin_open_reader(true),
        OpenReaderStart::Open {
            target: target(),
            private: true,
        }
    );
    assert!(state.book.private_reading);
    assert_eq!(
        state.begin_open_reader(false),
        OpenReaderStart::Open {
            target: target(),
            private: false,
        }
    );
    assert!(!state.book.private_reading);
}

#[test]
fn a_guest_mac_always_opens_a_private_reading() {
    let mut state = selected();
    state.server.connection.target = Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    state.server.connection.state = LinkState::Connected;
    state.server.connection.level = Some(Level::Guest);
    assert!(state.reads_privately());
    assert_eq!(
        state.begin_open_reader(false),
        OpenReaderStart::Open {
            target: target(),
            private: true,
        }
    );
    assert!(state.book.private_reading);
}

#[test]
fn a_closed_reader_loads_the_detail_of_the_selected_book_again() {
    let mut state = selected();
    assert_eq!(
        state.close_reader(),
        ReaderClosed {
            back_to_3d: false,
            detail: Some(BookId(1)),
        }
    );
    state.book.selected = None;
    state.screen = Screen::Library3d;
    assert_eq!(
        state.close_reader(),
        ReaderClosed {
            back_to_3d: true,
            detail: None,
        }
    );
}

#[test]
fn a_closed_reader_ends_the_review_of_its_file() {
    let review = |file| {
        Some(crate::health::AddReview::new(
            Vec::new(),
            0,
            library(),
            file,
        ))
    };
    let mut state = selected();
    state.health.review = review(false);
    state.close_reader();
    assert_eq!(state.health.review, review(false));
    state.health.review = review(true);
    state.close_reader();
    assert_eq!(state.health.review, None);
}

#[test]
fn a_reader_that_shows_takes_the_private_choice_of_its_own_open() {
    let mut state = selected();
    // "Read privately", then "Read" before the first book opened.
    let first = state.begin_open_reader(true);
    let second = state.begin_open_reader(false);
    let (
        OpenReaderStart::Open { private: first, .. },
        OpenReaderStart::Open {
            private: second, ..
        },
    ) = (first, second)
    else {
        panic!("both open the book");
    };
    assert!(state.apply_prepared_reader(first));
    assert!(state.book.private_reading);
    assert!(!state.apply_prepared_reader(second));
    assert!(!state.book.private_reading);
}

/// A backend with one EPUB book that is open at its third chapter. The read of a chapter
/// fails if `fail` is true.
struct OneBook {
    fail: bool,
}

impl ryn_api::PartialBackend for OneBook {
    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        Ok(detail("A book"))
    }

    fn open_reader(&self, _: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        Ok(ReaderBook {
            opened_from_device: None,
            book,
            title: "A book".into(),
            chapters: vec!["a".into(), "b".into(), "c".into()],
            chapter_lengths: vec![10, 10, 10],
            toc: vec![],
            position: Some(ryn_api::ReadingPosition {
                chapter: "c".into(),
                offset: 4,
            }),
            language: None,
            bookmarks: vec![],
        })
    }

    fn reader_chapter(&self, _: &LibraryId, _: BookId, index: u32) -> ApiResult<RenderChapter> {
        if self.fail {
            return Err(ryn_api::ApiError::new(
                ryn_api::ErrorKind::Io,
                "Unreadable.",
            ));
        }
        Ok(RenderChapter {
            index,
            length: 10,
            ..Default::default()
        })
    }

    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        Ok(ReaderSettings::default())
    }
}

#[test]
fn the_open_of_a_book_reads_the_chapter_of_its_place() {
    let (opened, _) = open_reader_with(&OneBook { fail: false }, &target()).unwrap();
    let Opened::Book(_, Some(first)) = opened else {
        panic!("a book with its first chapter");
    };
    assert_eq!((first.index, first.chapter.index), (2, 2));
}

#[test]
fn a_failed_read_of_the_first_chapter_still_opens_the_book() {
    let (opened, _) = open_reader_with(&OneBook { fail: true }, &target()).unwrap();
    assert!(matches!(opened, Opened::Book(_, None)));
}
