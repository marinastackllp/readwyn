use ryn_api::{ApiError, BookAccessibility, ErrorKind, LibraryId, PartialBackend};

use super::*;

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
fn the_toast_of_a_fetch_names_each_changed_field_in_words() {
    struct Fetched;
    impl PartialBackend for Fetched {
        fn fetch_metadata(&self, _: &LibraryId, _: BookId) -> ApiResult<ryn_api::FetchReport> {
            Ok(ryn_api::FetchReport {
                changed_fields: vec![
                    "title".into(),
                    "page count".into(),
                    "isbn identifier".into(),
                    "rating".into(),
                ],
                ..Default::default()
            })
        }
    }
    assert_eq!(
        fetch_metadata(&Fetched, &target()).unwrap(),
        "Updated title, page count, isbn identifier, rating."
    );
}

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

#[test]
fn the_kept_pages_load_and_an_error_gives_none() {
    let kept = || {
        Ok(Some(ryn_api::PageStarts {
            paths: vec!["c0.xhtml".into()],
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

struct NoReply(ErrorKind);

impl PartialBackend for NoReply {
    fn device_files(&self, _: &LibraryId, _: BookId) -> ApiResult<Vec<DeviceFile>> {
        Err(ApiError::new(self.0, "no reply"))
    }
}

#[test]
fn a_computer_that_does_not_answer_shows_no_error_for_the_copies_on_the_device() {
    let load = |kind, remote| {
        let target = target();
        load_device_files(&NoReply(kind), &DeviceFilesRequest { target, remote })
    };
    assert_eq!(load(ErrorKind::Network, true), Ok(Vec::new()));
    assert!(load(ErrorKind::Network, false).is_err());
    assert!(load(ErrorKind::Io, true).is_err());
}
