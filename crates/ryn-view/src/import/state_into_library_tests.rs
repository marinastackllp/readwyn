use std::path::PathBuf;

use ryn_api::{ApiError, CalibreBook};

use super::*;

fn book(id: u64, title: &str, seconds: f64) -> CalibreBook {
    CalibreBook {
        id: BookId(id),
        title: title.into(),
        authors: vec!["Frank Herbert".into(), "Brian Herbert".into()],
        language: None,
        identifiers: Default::default(),
        series: None,
        comic: false,
        uuid: None,
        seconds,
    }
}

fn info(id: &str, name: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::from("/data"),
    }
}

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn form() -> ImportForm {
    let mut form = ImportForm::new(false);
    form.scan = Some(CalibreScan {
        source: PathBuf::from("/Users/sid/Calibre Library"),
        books: 3,
        bytes: 0,
        seconds: 9,
        list: vec![
            book(1, "Dune", 2.5),
            book(2, "Emma", 1.0),
            book(3, "Walden", 0.2),
        ],
    });
    form.apply_libraries(vec![
        (info("home", "Home"), Some(412)),
        (info("kids", "Kids"), Some(36)),
    ]);
    form
}

fn titles(form: &ImportForm) -> Vec<(String, bool, bool)> {
    form.rows()
        .into_iter()
        .map(|r| (r.title, r.have, r.ticked))
        .collect()
}

#[test]
fn a_library_with_books_lists_the_new_books_first_and_ticked() {
    let mut form = form();
    let request = form
        .choose_library(Some(home()))
        .expect("a library with books compares the books");
    assert_eq!(request.library, home());
    assert_eq!(request.books.len(), 3);
    assert!(form.lists_books());
    assert!(form.comparing());
    assert_eq!(form.start_request("ignored"), None);
    assert_eq!(form.start_label(), "Import");

    assert!(form.apply_compare(request.asked, Ok(vec![false, true, false])));
    assert!(!form.comparing());
    assert_eq!(
        titles(&form),
        [
            ("Dune".to_owned(), false, true),
            ("Walden".to_owned(), false, true),
            ("Emma".to_owned(), true, false),
        ]
    );
    assert_eq!(form.rows()[0].authors, "Frank Herbert, Brian Herbert");
    assert_eq!(form.have_count(), 1);
    assert_eq!(form.into_name(), Some("Home"));
    assert_eq!(form.taken(), (2, 3));
    assert_eq!(form.start_label(), "Import 2 books");
    assert_eq!(
        form.start_request("ignored"),
        Some(ImportRequest {
            source: PathBuf::from("/Users/sid/Calibre Library"),
            into: ImportInto::Library(home()),
            skip: vec![BookId(2)],
        })
    );
    assert!(form.can_start("ignored", &[info("home", "Home")]));
}

#[test]
fn the_user_can_import_a_book_that_the_library_has_and_leave_out_a_new_one() {
    let mut form = form();
    let request = form.choose_library(Some(home())).unwrap();
    form.apply_compare(request.asked, Ok(vec![false, true, false]));

    form.toggle(BookId(2));
    form.toggle(BookId(1));
    assert_eq!(
        titles(&form),
        [
            ("Dune".to_owned(), false, false),
            ("Walden".to_owned(), false, true),
            ("Emma".to_owned(), true, true),
        ]
    );
    assert_eq!(form.taken().0, 2);
    assert_eq!(
        form.start_request("").map(|r| r.skip),
        Some(vec![BookId(1)])
    );

    form.toggle(BookId(2));
    form.toggle(BookId(3));
    assert_eq!(form.taken(), (0, 0));
    assert_eq!(form.start_label(), "Import");
    assert_eq!(form.start_request(""), None);
    assert!(!form.can_start("", &[info("home", "Home")]));
}

#[test]
fn a_stale_comparison_changes_nothing_and_a_new_choice_clears_the_ticks() {
    let mut form = form();
    let first = form.choose_library(Some(home())).unwrap();
    form.toggle(BookId(1));
    let second = form.choose_library(Some(LibraryId("kids".into()))).unwrap();
    assert!(form.toggled.is_empty());
    assert!(!form.apply_compare(first.asked, Ok(vec![true, true, true])));
    assert_eq!(form.matches, None);
    assert!(form.apply_compare(second.asked, Ok(vec![true, true, true])));
    assert_eq!(form.taken(), (0, 0));

    assert_eq!(form.choose_library(None), None);
    assert!(!form.lists_books());
    assert!(form.rows().is_empty());
    assert_eq!(form.taken(), (3, 9));
    assert_eq!(form.start_label(), "Import 3 books");
}

#[test]
fn a_failed_comparison_shows_its_error() {
    let mut form = form();
    let request = form.choose_library(Some(home())).unwrap();
    assert!(form.apply_compare(request.asked, Err(ApiError::other("The disk is full."))));
    assert_eq!(form.compare_error.as_deref(), Some("The disk is full."));
    assert!(!form.comparing(), "nothing runs");
    assert_eq!(form.start_request(""), None);
}

#[test]
fn a_new_choice_clears_the_error_of_a_failed_comparison() {
    for next in [None, Some(LibraryId("kids".into())), Some(home())] {
        let mut form = form();
        let request = form.choose_library(Some(home())).unwrap();
        form.apply_compare(request.asked, Err(ApiError::other("The disk is full.")));
        let again = form.choose_library(next.clone());
        assert_eq!(again.is_some(), next.is_some(), "{next:?}");
        assert_eq!(form.compare_error.as_deref(), None, "{next:?}");
        assert_eq!(form.error, None, "{next:?}");
        if let Some(again) = again {
            assert!(form.comparing());
            form.apply_compare(again.asked, Ok(vec![false, false, false]));
        }
        assert!(form.start_request("New").is_some(), "{next:?}");
    }
}

#[test]
fn the_error_of_a_failed_scan_stays_after_the_count_of_the_libraries() {
    let mut form = form();
    form.begin_scan(None);
    form.apply_scan(Err(ApiError::invalid("Not a calibre library")), None);
    form.apply_libraries(vec![(info("home", "Home"), Some(412))]);
    assert_eq!(form.compare_request(), None);
    assert_eq!(form.error.as_deref(), Some("Not a calibre library"));
}

#[test]
fn a_new_scan_compares_again_and_clears_the_ticks() {
    let mut form = form();
    let request = form.choose_library(Some(home())).unwrap();
    form.apply_compare(request.asked, Ok(vec![false, false, false]));
    form.toggle(BookId(3));

    let mut scan = form.scan.clone().unwrap();
    form.begin_scan(Some(PathBuf::from("/Volumes/Old")));
    scan.source = PathBuf::from("/Volumes/Old");
    form.apply_scan(Ok(scan), Some(std::path::Path::new("/Volumes/Old")));
    assert!(form.toggled.is_empty());
    let again = form.compare_request().expect("the new scan is compared");
    assert!(again.asked > request.asked);
    assert!(form.comparing());
}

#[test]
fn a_scan_of_another_folder_shows_that_folder_and_no_books_of_the_earlier_one() {
    let mut form = form();
    let request = form.choose_library(Some(home())).unwrap();

    form.begin_scan(Some(PathBuf::from("/Volumes/Old")));
    assert_eq!(form.source_path(), PathBuf::from("/Volumes/Old"));
    assert_eq!(form.start_label(), "Import");
    assert!(!form.lists_books());

    form.apply_compare(request.asked, Err(ApiError::other("The disk is full.")));
    assert_eq!(
        (form.error.as_deref(), form.compare_error.as_deref()),
        (None, None),
        "the error is about the earlier folder"
    );
}
