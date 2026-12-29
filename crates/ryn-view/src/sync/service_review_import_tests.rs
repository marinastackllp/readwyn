use super::*;
use crate::state::ViewState;
use ryn_api::{ReadingStatus, ServiceStateChange};

fn library() -> LibraryId {
    LibraryId("lib".to_owned())
}

fn change(book: u64, before: ServiceBookState, after: ServiceBookState) -> ServiceChange {
    ServiceChange {
        book: BookId(book),
        title: format!("Book {book}"),
        remote_id: format!("{book}00"),
        to_service: None,
        from_service: Some(ServiceStateChange {
            before: Some(before),
            after,
        }),
        remote_updated: None,
        links: Vec::new(),
        unpicked: Vec::new(),
        removed: false,
        cuts_review: false,
        leaves_reads: false,
    }
}

fn read_with_rating(rating: u8) -> ServiceBookState {
    ServiceBookState {
        status: Some(ReadingStatus::Read),
        rating: Some(rating),
        ..ServiceBookState::default()
    }
}

fn chosen() -> (ViewState, GoodreadsPreviewRequest) {
    let mut view = ViewState::default();
    view.sync
        .open_goodreads_import(library(), "Home library".to_owned());
    let request = choose(&mut view);
    (view, request)
}

fn choose(view: &mut ViewState) -> GoodreadsPreviewRequest {
    view.sync
        .goodreads_preview_request(PathBuf::from("/d/goodreads_library_export.csv"))
        .unwrap()
}

fn planned(changes: Vec<ServiceChange>) -> (ViewState, GoodreadsPreviewRequest) {
    let mut view = ViewState::default();
    view.sync
        .open_goodreads_import(library(), "Home library".to_owned());
    let request = plan(&mut view, changes);
    (view, request)
}

fn plan(view: &mut ViewState, changes: Vec<ServiceChange>) -> GoodreadsPreviewRequest {
    let request = choose(view);
    let found_by = changes
        .iter()
        .map(|c| (c.book, ImportFoundBy::Isbn))
        .collect();
    view.apply_goodreads_preview(GoodreadsPreviewReply {
        seq: request.seq,
        outcome: Ok((
            Arc::from("Book Id,Title\n"),
            GoodreadsImportPreview {
                changes,
                found_by,
                not_imported: vec![
                    ImportNotImported {
                        title: "The Remains of the Day".to_owned(),
                        author: "Kazuo Ishiguro".to_owned(),
                        reason: ImportLeftReason::NotInLibrary,
                    },
                    ImportNotImported {
                        title: "Emma".to_owned(),
                        author: "Jane Austen".to_owned(),
                        reason: ImportLeftReason::SeveralBooks(2),
                    },
                ],
                same: 204,
            },
            Vec::new(),
        )),
    });
    request
}

#[test]
fn the_sheet_starts_before_a_file_and_reads_the_chosen_file() {
    let mut view = ViewState::default();
    view.sync
        .open_goodreads_import(library(), "Home library".to_owned());
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.phase, ServicePhase::Choosing);
    assert_eq!(review.title(), "Import from Goodreads");
    assert_eq!(
        review.head_line(),
        "Your shelves, ratings, reviews, and dates read, from a Goodreads export."
    );
    let (view, request) = chosen();
    assert_eq!(request.library, library());
    let review = view.sync.service_review.as_ref().unwrap();
    assert!(review.is_fetching());
    assert_eq!(review.head_line(), "goodreads_library_export.csv");
}

#[test]
fn a_file_that_is_no_export_goes_back_to_the_start_with_the_reason() {
    let (mut view, request) = chosen();
    view.apply_goodreads_preview(GoodreadsPreviewReply {
        seq: request.seq,
        outcome: Err("This file is not a Goodreads library export.".to_owned()),
    });
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.phase, ServicePhase::Choosing);
    let import = review.import.as_ref().unwrap();
    assert_eq!(
        import.error.as_deref(),
        Some("This file is not a Goodreads library export.")
    );
    assert_eq!(import.file_name, None);
    let other = view
        .sync
        .goodreads_preview_request(PathBuf::from("/d/other.csv"))
        .expect("the user can choose another file");
    let import = |view: &ViewState| view.sync.service_review.as_ref()?.import.clone();
    assert_eq!(import(&view).unwrap().error, None, "the reason goes");

    let nothing = |seq| GoodreadsPreviewReply {
        seq,
        outcome: Ok((
            Arc::from("Book Id,Title\n"),
            GoodreadsImportPreview::default(),
            Vec::new(),
        )),
    };
    view.apply_goodreads_preview(nothing(request.seq));
    assert_eq!(
        import(&view).unwrap().export,
        None,
        "a late reply of the first file"
    );
    view.apply_goodreads_preview(nothing(other.seq));
    assert!(import(&view).unwrap().export.is_some());
}

#[test]
fn the_review_names_how_each_book_was_found_and_the_books_not_imported() {
    let (view, _) = planned(vec![change(
        1,
        ServiceBookState::default(),
        read_with_rating(16),
    )]);
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.tab, ServiceTab::FromService);
    assert_eq!(
        review.head_line(),
        "goodreads_library_export.csv · tick the changes to import. Nothing changes until you import."
    );
    let change = review.tab_changes()[0].clone();
    assert_eq!(
        review.group_summary(&change, Timestamp(0)),
        "2 changes · found by ISBN"
    );
    assert_eq!(review.sync_label(), "Import 2 changes");
    assert_eq!(review.link_note(), "These come in together.");
    assert_eq!(
        review.not_imported(),
        vec![
            (
                "The Remains of the Day".to_owned(),
                "Kazuo Ishiguro".to_owned(),
                "Not in Home library".to_owned()
            ),
            (
                "Emma".to_owned(),
                "Jane Austen".to_owned(),
                "Matches 2 books in Home library".to_owned()
            ),
        ]
    );
    assert_eq!(review.not_imported_tail(), " · 2 books of the export");
    assert_eq!(
        review.same_line().as_deref(),
        Some("204 other books of the export are the same in Home library.")
    );
}

#[test]
fn the_whole_review_of_a_cut_review_shows_alone_with_its_note() {
    let whole = format!("{} and the end.", "word ".repeat(70).trim());
    let start: String = whole.chars().take(300).collect();
    let before = ServiceBookState {
        review: Some(start),
        ..ServiceBookState::default()
    };
    let after = ServiceBookState {
        review: Some(whole.clone()),
        ..ServiceBookState::default()
    };
    let (view, _) = planned(vec![change(1, before, after)]);
    let review = view.sync.service_review.as_ref().unwrap();
    let change = review.tab_changes()[0].clone();
    let rows = review.change_rows(&change, ServiceTab::FromService, true);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, ChangeKind::Update);
    assert_eq!(
        rows[0].content,
        RowContent::WholeReview {
            text: whole.clone(),
            note: format!(
                "The whole review, {} characters. Home library has its first 300: a sync with \
                 Goodreads gives no more.",
                whole.chars().count()
            ),
        }
    );
    let rows = review.change_rows(&change, ServiceTab::FromService, false);
    assert_eq!(
        rows[0].content,
        RowContent::Review {
            old: None,
            new: Some(whole),
        }
    );
}

#[test]
fn a_short_review_that_is_longer_in_the_export_shows_beside_the_new_one() {
    let review = |text: &str| ServiceBookState {
        review: Some(text.to_owned()),
        ..ServiceBookState::default()
    };
    let (old, new) = ("Loved it.", "Loved it. The end was weak.");
    let mut short = change(1, review(old), review(new));
    short.unpicked = vec![(ServiceDirection::FromService, ServiceField::Review)];
    let (view, _) = planned(vec![short]);
    let review = view.sync.service_review.as_ref().unwrap();
    let change = review.tab_changes()[0].clone();
    let rows = review.change_rows(&change, ServiceTab::FromService, true);
    assert_eq!(
        rows[0].content,
        RowContent::Review {
            old: Some(old.to_owned()),
            new: Some(new.to_owned()),
        }
    );
}

#[test]
fn import_sends_the_export_with_the_ticked_changes_and_shows_the_summary() {
    let (mut view, _) = planned(vec![
        change(1, ServiceBookState::default(), read_with_rating(16)),
        change(2, read_with_rating(8), read_with_rating(12)),
    ]);
    let review = view.sync.service_review.as_mut().unwrap();
    review.toggle_book(BookId(2));
    assert!(view.sync.service_sync_request().is_none());
    let request = view.sync.goodreads_import_request().unwrap();
    assert_eq!(&*request.export, "Book Id,Title\n");
    assert_eq!(
        request.changes.iter().map(|c| c.book).collect::<Vec<_>>(),
        vec![BookId(1)]
    );
    let review = view.sync.service_review.as_ref().unwrap();
    assert!(review.is_syncing());
    assert!(view.sync.goodreads_import_request().is_none());
    let report = ServiceSyncReport {
        pulled: vec![BookId(1)],
        done: request.changes.clone(),
        unticked: 1,
        ..ServiceSyncReport::default()
    };
    assert!(view.apply_goodreads_import(request.seq, report).refresh);
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.title(), "Imported from Goodreads");
    assert_eq!(review.head_line(), "Changed 1 book in Home library");
    let ServicePhase::Done(summary) = &review.phase else {
        panic!("no summary");
    };
    assert_eq!(summary.received.len(), 1);
    assert_eq!(summary.left_out.len(), 1);
    assert_eq!(summary.left_out[0].reason, "Not ticked.");
}

#[test]
fn nothing_to_import_says_which_books_are_the_same() {
    let (view, _) = planned(Vec::new());
    let review = view.sync.service_review.as_ref().unwrap();
    assert!(review.has_nothing());
    assert_eq!(
        review.nothing_note(),
        "The other 204 books of the export are the same in Home library."
    );
}

#[test]
fn nothing_to_import_says_that_no_book_is_in_the_library_only_if_this_is_the_reason_of_each() {
    let note = |reasons: &[ImportLeftReason]| {
        let (mut view, request) = chosen();
        let not_imported = reasons
            .iter()
            .map(|reason| ImportNotImported {
                title: "Emma".to_owned(),
                author: "Jane Austen".to_owned(),
                reason: *reason,
            })
            .collect();
        view.apply_goodreads_preview(GoodreadsPreviewReply {
            seq: request.seq,
            outcome: Ok((
                Arc::from("Book Id,Title\n"),
                GoodreadsImportPreview {
                    not_imported,
                    ..GoodreadsImportPreview::default()
                },
                Vec::new(),
            )),
        });
        let review = view.sync.service_review.as_ref().unwrap();
        assert!(review.has_nothing());
        review.nothing_note()
    };
    let none = "No book of the export is in Home library.";
    let (absent, several) = (
        ImportLeftReason::NotInLibrary,
        ImportLeftReason::SeveralBooks(2),
    );
    assert_eq!(note(&[absent, absent]), none);
    assert_ne!(note(&[several]), none);
    assert_ne!(note(&[absent, several]), none);
}

#[test]
fn without_the_sheet_the_end_of_the_import_is_a_notice() {
    let (mut view, _) = planned(vec![change(
        1,
        ServiceBookState::default(),
        read_with_rating(16),
    )]);
    let request = view.sync.goodreads_import_request().unwrap();
    view.sync.service_review = None;
    view.apply_goodreads_import(
        request.seq,
        ServiceSyncReport {
            pulled: vec![BookId(1)],
            ..ServiceSyncReport::default()
        },
    );
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Imported the changes of 1 book from Goodreads.")
    );
}

#[test]
fn the_end_of_the_import_of_another_library_is_a_notice_and_the_sheet_waits_for_its_own_end() {
    let rated = || change(1, ServiceBookState::default(), read_with_rating(16));
    let (mut view, _) = planned(vec![rated()]);
    let first = view.sync.goodreads_import_request().unwrap();
    let other = LibraryId("other".to_owned());
    view.select_library(other.clone());
    view.sync
        .open_goodreads_import(other, "Other library".to_owned());
    plan(&mut view, vec![rated()]);
    view.sync.goodreads_import_request().unwrap();
    view.apply_goodreads_import(
        first.seq,
        ServiceSyncReport {
            pulled: vec![BookId(1)],
            ..ServiceSyncReport::default()
        },
    );
    assert!(view.sync.service_review.as_ref().unwrap().is_syncing());
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Imported the changes of 1 book from Goodreads.")
    );
    view.apply_service_sync_failed(first.seq, "The import failed.".to_owned());
    assert!(view.sync.service_review.as_ref().unwrap().is_syncing());
}
