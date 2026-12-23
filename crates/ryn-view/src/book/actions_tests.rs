use ryn_api::{ApiError, BookAccessibility, ErrorKind, LibraryId, PartialBackend};

use super::*;

/// A backend whose call `book_accessibility` gives `answer`.
struct Claims {
    answer: fn() -> ApiResult<BookAccessibility>,
}

impl PartialBackend for Claims {
    fn book_accessibility(&self, _: &LibraryId, _: BookId) -> ApiResult<BookAccessibility> {
        (self.answer)()
    }
}

fn target() -> BookTarget {
    BookTarget {
        library: LibraryId("a".into()),
        book: BookId(1),
    }
}

#[test]
fn a_file_that_does_not_read_gives_no_accessibility_metadata_and_a_network_error_stays() {
    let claims = || {
        Ok(BookAccessibility {
            hazards: vec!["none".into()],
            ..BookAccessibility::default()
        })
    };
    assert_eq!(
        load_accessibility(&Claims { answer: claims }, &target()).map(|a| a.hazards),
        Ok(vec!["none".to_owned()])
    );
    for error in [
        || Err(ApiError::invalid("not a ZIP file")),
        || Err(ApiError::not_found("no such book")),
        || Err(ApiError::new(ErrorKind::Io, "the file is gone")),
    ] {
        assert_eq!(
            load_accessibility(&Claims { answer: error }, &target()),
            Ok(BookAccessibility::default())
        );
    }
    let network = || {
        Err(ApiError::new(
            ErrorKind::Network,
            "the server cannot be reached",
        ))
    };
    assert!(load_accessibility(&Claims { answer: network }, &target()).is_err());
}

#[test]
fn a_changed_field_of_a_fetch_shows_in_words() {
    assert_eq!(field_words("title"), "title");
    assert_eq!(field_words("page count"), "page count");
    assert_eq!(field_words("isbn identifier"), "isbn identifier");
    // A field that the view does not know shows as the core names it.
    assert_eq!(field_words("rating"), "rating");
}

#[test]
fn the_toast_of_a_fetch_names_each_changed_field_in_words() {
    struct Fetched;
    impl PartialBackend for Fetched {
        fn fetch_metadata(&self, _: &LibraryId, _: BookId) -> ApiResult<ryn_api::FetchReport> {
            Ok(ryn_api::FetchReport {
                changed_fields: vec!["page count".into(), "isbn identifier".into()],
                ..Default::default()
            })
        }
    }
    assert_eq!(
        fetch_metadata(&Fetched, &target()).unwrap(),
        "Updated page count, isbn identifier."
    );
}

/// A backend that removes the book "Middlemarch" and records the order of the calls.
#[derive(Default)]
struct Removes {
    calls: std::sync::Mutex<Vec<&'static str>>,
}

impl PartialBackend for Removes {
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push("book");
        }
        Ok(titled(book, "Middlemarch"))
    }
    fn remove_book(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push("remove_book");
        }
        Ok(())
    }
}

fn titled(book: BookId, title: &str) -> BookDetail {
    BookDetail {
        row: ryn_api::BookRow {
            id: book,
            title: title.into(),
            authors: vec![],
            series: None,
            status: None,
            shelves: vec![],
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: ryn_api::Timestamp(0),
            languages: vec![],
            formats: vec![ryn_api::Format::Epub],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            reviewed: false,
            series_group: None,
        },
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: std::collections::BTreeMap::new(),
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
        extra: std::collections::BTreeMap::new(),
        voice: Default::default(),
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: vec![],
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

/// The removal is the change of a held toast: it only removes. The toast took the title
/// from the state when it showed, so the removal reads nothing first.
#[test]
fn the_removal_of_a_held_toast_only_removes_the_book() {
    let removes = Removes::default();
    assert_eq!(remove_book(&removes, &target()), Ok(()));
    let calls = removes.calls.lock().map(|c| c.clone()).unwrap_or_default();
    assert_eq!(calls, vec!["remove_book"]);
}

/// A backend whose call `reader_page_starts` gives `answer`.
struct Kept {
    answer: fn() -> ApiResult<Option<ryn_api::PageStarts>>,
}

impl PartialBackend for Kept {
    fn reader_page_starts(
        &self,
        _: &LibraryId,
        _: BookId,
    ) -> ApiResult<Option<ryn_api::PageStarts>> {
        (self.answer)()
    }
}

/// The Highlights tab reads the pages that the reader kept. An error gives none, so that
/// the tab says no error.
#[test]
fn the_kept_pages_load_and_an_error_gives_none() {
    let kept = || {
        Ok(Some(ryn_api::PageStarts {
            lengths: vec![10],
            chapters: vec![Some(vec![0])],
        }))
    };
    assert_eq!(
        load_page_starts(&Kept { answer: kept }, &target())
            .unwrap()
            .map(|s| s.lengths),
        Some(vec![10])
    );
    let error = || Err(ApiError::other("an older server"));
    assert_eq!(
        load_page_starts(&Kept { answer: error }, &target()).unwrap(),
        None
    );
}
