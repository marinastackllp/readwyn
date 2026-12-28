use super::*;
use crate::state::ViewState;
use ryn_api::{
    ReadingStatus, ServiceChangeLeftOut, ServiceInfo, ServiceLink, ServiceProgressSent,
    ServiceStateChange, ServiceSyncReport, Timestamp,
};

const DAY: i64 = 86_400_000;

fn library() -> LibraryId {
    LibraryId("lib".to_owned())
}

fn state(status: Option<ReadingStatus>, rating: Option<u8>) -> ServiceBookState {
    ServiceBookState {
        status,
        rating,
        ..ServiceBookState::default()
    }
}

fn to_service(
    book: u64,
    before: Option<ServiceBookState>,
    after: ServiceBookState,
) -> ServiceChange {
    ServiceChange {
        book: BookId(book),
        title: format!("Book {book}"),
        remote_id: format!("{book}00"),
        to_service: Some(ServiceStateChange { before, after }),
        from_service: None,
        remote_updated: None,
        links: Vec::new(),
        unpicked: Vec::new(),
        removed: false,
        cuts_review: false,
        leaves_reads: false,
    }
}

fn from_service(book: u64, before: ServiceBookState, after: ServiceBookState) -> ServiceChange {
    ServiceChange {
        book: BookId(book),
        title: format!("Book {book}"),
        remote_id: format!("{book}00"),
        to_service: None,
        from_service: Some(ServiceStateChange {
            before: Some(before),
            after,
        }),
        remote_updated: Some(Timestamp(20 * DAY + DAY / 2)),
        links: Vec::new(),
        unpicked: Vec::new(),
        removed: false,
        cuts_review: false,
        leaves_reads: false,
    }
}

fn view_with_goodreads() -> ViewState {
    let mut view = ViewState::default();
    view.sync.services = vec![ServiceInfo {
        id: "goodreads".to_owned(),
        name: "Goodreads".to_owned(),
        connected: true,
        unreadable: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Configured,
    }];
    view
}

fn preview(changes: Vec<ServiceChange>) -> ServiceSyncPreview {
    ServiceSyncPreview {
        changes,
        left_out: Vec::new(),
        progress: Vec::new(),
        unmatched: 0,
    }
}

#[test]
fn a_book_that_is_not_on_the_service_adds_each_field() {
    let after = ServiceBookState {
        status: Some(ReadingStatus::Read),
        shelves: vec!["games".to_owned()],
        rating: Some(16),
        read_at: Some(Timestamp(400 * DAY)),
        ..ServiceBookState::default()
    };
    let rows = rows(&to_service(1, None, after), ServiceTab::ToService);
    let kinds: Vec<_> = rows.iter().map(|r| (r.kind, r.field)).collect();
    assert_eq!(
        kinds,
        [
            (ChangeKind::Add, "Status"),
            (ChangeKind::Add, "Shelf"),
            (ChangeKind::Add, "Rating"),
            (ChangeKind::Add, "Date read"),
        ]
    );
    assert_eq!(
        rows[2].content,
        RowContent::Value {
            text: "★★★★☆".to_owned(),
            stars: true,
            struck: false
        }
    );
    assert_eq!(
        rows[3].content,
        RowContent::Value {
            text: "5\u{a0}Feb\u{a0}1971".to_owned(),
            stars: false,
            struck: false
        }
    );
    assert!(rows_of_other_tab_are_empty());
}

fn rows_of_other_tab_are_empty() -> bool {
    rows(
        &to_service(1, None, ServiceBookState::default()),
        ServiceTab::FromService,
    )
    .is_empty()
}

#[test]
fn a_changed_value_shows_the_old_and_the_new_value() {
    let change = to_service(
        1,
        Some(state(Some(ReadingStatus::CurrentlyReading), Some(6))),
        state(Some(ReadingStatus::Read), Some(6)),
    );
    let rows = rows(&change, ServiceTab::ToService);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, ChangeKind::Update);
    assert_eq!(
        rows[0].content,
        RowContent::Values {
            old: "Reading".to_owned(),
            new: "Read".to_owned(),
            stars: false
        }
    );
}

#[test]
fn a_shelf_that_goes_is_struck_through() {
    let before = ServiceBookState {
        shelves: vec!["owned".to_owned(), "re-read".to_owned()],
        ..ServiceBookState::default()
    };
    let after = ServiceBookState {
        shelves: vec!["owned".to_owned()],
        ..ServiceBookState::default()
    };
    let rows = rows(&to_service(1, Some(before), after), ServiceTab::ToService);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, ChangeKind::Delete);
    assert_eq!(
        rows[0].content,
        RowContent::Value {
            text: "re-read".to_owned(),
            stars: false,
            struck: true
        }
    );
}

#[test]
fn a_new_review_shows_its_text_and_no_change_of_its_spoiler_flag() {
    let after = ServiceBookState {
        review: Some("A slow, generous novel.".to_owned()),
        ..ServiceBookState::default()
    };
    let rows = rows(
        &to_service(1, Some(ServiceBookState::default()), after),
        ServiceTab::ToService,
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, ChangeKind::Add);
    assert_eq!(
        rows[0].content,
        RowContent::Review {
            old: None,
            new: Some("A slow, generous novel.".to_owned())
        }
    );
}

#[test]
fn the_review_waits_for_its_preview_and_ignores_an_older_one() {
    let mut view = view_with_goodreads();
    let first = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    let second = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    let review = view.sync.service_review.as_ref().unwrap();
    assert!(review.is_fetching());
    assert_eq!(review.name, "Goodreads");
    assert_eq!(
        review.subtitle(),
        "Goodreads · tick the changes to sync. Nothing is sent until you sync."
    );
    view.apply_service_preview(ServicePreviewReply {
        seq: first.seq,
        outcome: Ok((
            preview(vec![to_service(
                1,
                None,
                state(Some(ReadingStatus::Read), None),
            )]),
            Vec::new(),
        )),
    });
    assert!(view.sync.service_review.as_ref().unwrap().is_fetching());
    view.apply_service_preview(ServicePreviewReply {
        seq: second.seq,
        outcome: Ok((preview(Vec::new()), Vec::new())),
    });
    let review = view.sync.service_review.as_ref().unwrap();
    assert!(!review.is_fetching());
    assert!(review.has_nothing());
}

#[test]
fn a_preview_after_cancel_does_not_open_the_sheet_again() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    assert!(view.sync.close_service_review());
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((preview(Vec::new()), Vec::new())),
    });
    assert!(view.sync.service_review.is_none());
}

#[test]
fn an_error_of_the_preview_closes_the_sheet_and_shows_the_error() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Err("Goodreads refused the access.".to_owned()),
    });
    assert!(view.sync.service_review.is_none());
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Goodreads refused the access.")
    );
    assert!(view.notices.is_error);
}

#[test]
fn the_sync_takes_only_the_ticked_books() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    assert!(view.sync.service_sync_request().is_none());
    let one = to_service(1, None, state(Some(ReadingStatus::Read), None));
    let two = from_service(2, state(None, Some(6)), state(None, Some(8)));
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((preview(vec![one.clone(), two.clone()]), Vec::new())),
    });
    let review = view.sync.service_review.as_mut().unwrap();
    assert_eq!(review.tab, ServiceTab::ToService);
    assert_eq!(review.tab_count(ServiceTab::ToService), 1);
    assert_eq!(review.tab_count(ServiceTab::FromService), 1);
    assert_eq!(review.ticked_summary(), "1 of 1 change ticked");
    review.tab = ServiceTab::FromService;
    review.toggle_book(BookId(2));
    assert_eq!(review.ticked_summary(), "0 of 1 change ticked");
    assert_eq!(
        review.group_summary(&two, Timestamp(30 * DAY)),
        "1 change · changed on Goodreads on 21\u{a0}Jan · not ticked"
    );
    review.tab = ServiceTab::ToService;
    assert_eq!(review.sync_label(), "Sync 1 change");
    let sync = view.sync.service_sync_request().unwrap();
    assert_eq!(sync.changes, [one]);
    assert_eq!(sync.service, "goodreads");
    assert!(view.sync.service_review.as_ref().unwrap().is_syncing());
}

#[test]
fn no_ticked_book_is_no_sync() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((
            preview(vec![to_service(
                1,
                None,
                state(Some(ReadingStatus::Read), None),
            )]),
            Vec::new(),
        )),
    });
    view.sync
        .service_review
        .as_mut()
        .unwrap()
        .toggle_book(BookId(1));
    assert!(view.sync.service_sync_request().is_none());
    assert!(view.sync.service_review.is_some());
}

#[test]
fn a_review_with_only_changes_from_the_service_opens_on_their_tab() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((
            preview(vec![from_service(
                2,
                state(None, Some(6)),
                state(None, Some(8)),
            )]),
            Vec::new(),
        )),
    });
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.tab, ServiceTab::FromService);
    assert_eq!(
        review.tab_title(ServiceTab::FromService),
        "Goodreads → Readwyn"
    );
}

#[test]
fn a_changed_review_that_cuts_the_long_review_of_goodreads_has_a_warning() {
    let with_review = |review: &str| ServiceBookState {
        review: Some(review.to_owned()),
        ..state(Some(ReadingStatus::Read), None)
    };
    let mut change = to_service(1, Some(with_review("The start")), with_review("A start"));
    change.to_service.as_mut().unwrap().after.rating = Some(16);
    let warnings = |change: &ServiceChange, tab, note| {
        let review = ServiceReview::new(library(), "goodreads".into(), "Goodreads".into(), 1);
        let rows = review.change_rows(change, tab, note);
        rows.into_iter()
            .filter_map(|r| Some((r.key, r.warning?)))
            .collect::<Vec<_>>()
    };
    assert_eq!(warnings(&change, ServiceTab::ToService, true), []);
    change.cuts_review = true;
    let warning = "Goodreads has more of this review than Readwyn. If you send this change, the \
                   rest of the review on Goodreads will be lost. “Import from Goodreads” brings \
                   the full text.";
    assert_eq!(
        warnings(&change, ServiceTab::ToService, true),
        [(ServiceField::Review, warning.to_owned())]
    );
    assert_eq!(warnings(&change, ServiceTab::ToService, false), []);
    change.from_service = change.to_service.clone();
    assert_eq!(warnings(&change, ServiceTab::FromService, true), []);
}

#[test]
fn the_note_of_the_review_date_shows_only_for_a_review_that_goes_out() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    let with_review = to_service(
        1,
        None,
        ServiceBookState {
            review: Some("Good.".to_owned()),
            ..ServiceBookState::default()
        },
    );
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((preview(vec![with_review]), Vec::new())),
    });
    let review = view.sync.service_review.as_mut().unwrap();
    assert!(review.review_date_note().is_some());
    review.toggle_book(BookId(1));
    assert!(review.review_date_note().is_none());
}

#[test]
fn a_sync_names_the_books_that_changed_after_the_review() {
    let mut view = view_with_goodreads();
    view.apply_service_sync(
        1,
        ServiceSyncReport {
            pushed: vec![BookId(1)],
            left_out: vec![ServiceChangeLeftOut {
                change: to_service(2, None, state(Some(ReadingStatus::Read), None)),
                reason: ServiceLeftReason::Changed,
            }],
            ..ServiceSyncReport::default()
        },
    );
    assert_eq!(
        view.notices.message.as_deref(),
        Some(
            "Sent 1 books, received 0 books. 1 book changed after the review and stayed out: \
             sync again to see it."
        )
    );
}

#[test]
fn services_that_another_window_changed_replace_the_list_and_end_a_finished_connection() {
    let mut view = view_with_goodreads();
    view.sync.services[0].connected = false;
    view.sync.connecting = Some("goodreads".to_owned());
    let mut connected = view.sync.services.clone();
    connected[0].connected = true;
    view.sync.apply_services(connected.clone());
    assert_eq!(view.sync.services, connected);
    assert_eq!(view.sync.connecting, None);
    assert_eq!(
        view.sync
            .service_request("goodreads".to_owned(), Some(library())),
        Some(crate::sync::ServiceRequest::Sync {
            library: library(),
            service: "goodreads".to_owned()
        })
    );
}

#[test]
fn a_connection_that_waits_for_the_browser_stays_while_the_service_is_not_connected() {
    let mut view = view_with_goodreads();
    view.sync.services[0].connected = false;
    view.sync.connecting = Some("goodreads".to_owned());
    view.sync.apply_services(view.sync.services.clone());
    assert_eq!(view.sync.connecting.as_deref(), Some("goodreads"));
}

fn reviewed_three() -> ViewState {
    let mut view = view_with_goodreads();
    review_three(&mut view, library());
    view
}

fn review_three(view: &mut ViewState, library: LibraryId) {
    let request = view
        .sync
        .open_service_review(library, "goodreads".to_owned());
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((
            preview(vec![
                to_service(1, None, state(Some(ReadingStatus::Read), Some(8))),
                to_service(2, None, state(Some(ReadingStatus::ToRead), None)),
                from_service(3, state(None, Some(6)), state(None, Some(8))),
            ]),
            Vec::new(),
        )),
    });
    view.sync
        .service_review
        .as_mut()
        .unwrap()
        .toggle_book(BookId(2));
}

fn two_syncs_that_run() -> (ViewState, ServiceSyncRequest, ServiceSyncRequest) {
    let mut view = reviewed_three();
    let first = view.sync.service_sync_request().unwrap();
    let other = LibraryId("other".to_owned());
    view.select_library(other.clone());
    review_three(&mut view, other);
    let second = view.sync.service_sync_request().unwrap();
    (view, first, second)
}

#[test]
fn while_the_sync_runs_the_sheet_stays_and_says_what_it_sends() {
    let mut view = reviewed_three();
    let request = view.sync.service_sync_request().unwrap();
    assert_eq!(request.changes.len(), 1);
    let review = view.sync.service_review.as_ref().expect("the sheet stays");
    assert!(review.is_syncing());
    assert_eq!(review.title(), "Syncing with Goodreads…");
    assert_eq!(
        review.head_line(),
        "2 changes ticked · nothing else changes."
    );
    assert_eq!(review.syncing_line(), "Sending 1 book");
    assert!(!view.sync.close_service_review());
    assert!(view.sync.service_sync_request().is_none());
    assert!(view.sync.service_review.is_some());
}

#[test]
fn the_end_of_the_sync_shows_its_summary_instead_of_a_notice() {
    let mut view = reviewed_three();
    let request = view.sync.service_sync_request().unwrap();
    view.apply_service_sync(
        request.seq,
        ServiceSyncReport {
            pushed: vec![BookId(1)],
            done: request.changes,
            ..ServiceSyncReport::default()
        },
    );
    assert_eq!(view.notices.message, None);
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.title(), "Synced with Goodreads");
    assert_eq!(review.head_line(), "Sent 1 book");
    let ServicePhase::Done(summary) = &review.phase else {
        panic!("no summary: {:?}", review.phase);
    };
    assert_eq!(
        summary.sent.iter().map(|c| c.book).collect::<Vec<_>>(),
        [BookId(1)]
    );
    assert!(summary.received.is_empty());
    assert_eq!(
        summary.left_out,
        [SummaryLeftOut {
            title: "Book 2".to_owned(),
            reason: "Not ticked. The next review shows it again.".to_owned(),
            failed: false,
            change: Some(to_service(
                2,
                None,
                state(Some(ReadingStatus::ToRead), None)
            )),
        }]
    );
    assert!(view.sync.close_service_review());
}

#[test]
fn the_summary_names_a_changed_book_a_failed_book_and_a_failed_search() {
    let mut view = reviewed_three();
    let request = view.sync.service_sync_request().unwrap();
    view.apply_service_sync(
        request.seq,
        ServiceSyncReport {
            left_out: vec![
                ServiceChangeLeftOut {
                    change: to_service(1, None, state(Some(ReadingStatus::Read), Some(8))),
                    reason: ServiceLeftReason::Failed(
                        "the service answered with status 500: down".to_owned(),
                    ),
                },
                ServiceChangeLeftOut {
                    change: from_service(3, state(None, Some(6)), state(None, Some(8))),
                    reason: ServiceLeftReason::Changed,
                },
            ],
            failed: vec![
                ServiceLeftOut {
                    book: BookId(1),
                    title: "Book 1".to_owned(),
                    reason: "the service answered with status 500: down".to_owned(),
                },
                ServiceLeftOut {
                    book: BookId(9),
                    title: "Book 9".to_owned(),
                    reason: "network error: timeout".to_owned(),
                },
            ],
            errors: vec!["book 1: …".to_owned(), "book 9: …".to_owned()],
            ..ServiceSyncReport::default()
        },
    );
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.head_line(), "Nothing was sent or received.");
    let ServicePhase::Done(summary) = &review.phase else {
        panic!("no summary");
    };
    let left: Vec<(&str, bool)> = summary
        .left_out
        .iter()
        .map(|l| (l.title.as_str(), l.failed))
        .collect();
    assert_eq!(
        left,
        [
            ("Book 1", true),
            ("Book 2", false),
            ("Book 3", false),
            ("Book 9", true)
        ]
    );
    assert_eq!(
        summary.left_out[2].reason,
        "Changed after the review. Sync again to see the change."
    );
}

#[test]
fn without_the_sheet_the_end_of_the_sync_is_a_notice() {
    let mut view = reviewed_three();
    let request = view.sync.service_sync_request().unwrap();
    view.sync.service_review = None;
    view.apply_service_sync(
        request.seq,
        ServiceSyncReport {
            pushed: vec![BookId(1)],
            ..ServiceSyncReport::default()
        },
    );
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Sent 1 books, received 0 books.")
    );
}

#[test]
fn the_end_of_the_sync_of_another_library_is_a_notice_and_the_sheet_waits_for_its_own_end() {
    let (mut view, first, second) = two_syncs_that_run();
    view.apply_service_sync(
        first.seq,
        ServiceSyncReport {
            pushed: vec![BookId(1), BookId(2)],
            ..ServiceSyncReport::default()
        },
    );
    assert!(view.sync.service_review.as_ref().unwrap().is_syncing());
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Sent 2 books, received 0 books.")
    );
    view.apply_service_sync(
        second.seq,
        ServiceSyncReport {
            pushed: vec![BookId(1)],
            done: second.changes,
            ..ServiceSyncReport::default()
        },
    );
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.library, LibraryId("other".to_owned()));
    assert_eq!(review.head_line(), "Sent 1 book");
}

#[test]
fn the_failure_of_the_sync_of_another_library_leaves_the_sheet_syncing() {
    let (mut view, first, _) = two_syncs_that_run();
    view.apply_service_sync_failed(first.seq, "Goodreads refused the access.".to_owned());
    assert!(view.sync.service_review.as_ref().unwrap().is_syncing());
    assert!(view.sync.service_sync_request().is_none());
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Goodreads refused the access.")
    );
    assert!(view.notices.is_error);
}

#[test]
fn a_sync_that_fails_returns_to_the_review_with_the_error() {
    let mut view = reviewed_three();
    let request = view.sync.service_sync_request().unwrap();
    view.apply_service_sync_failed(request.seq, "Goodreads refused the access.".to_owned());
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(review.phase, ServicePhase::Reviewing);
    assert_eq!(
        review.book_tick(BookId(2)),
        BookTick::None,
        "the ticks stay"
    );
    assert_eq!(
        view.notices.message.as_deref(),
        Some("Goodreads refused the access.")
    );
    assert!(view.notices.is_error);
}

#[test]
fn the_note_of_nothing_to_sync_speaks_only_of_the_other_books_when_a_book_is_left_out() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((preview(Vec::new()), Vec::new())),
    });
    let review = view.sync.service_review.as_ref().unwrap();
    assert_eq!(
        review.nothing_note(),
        ryn_text::text!("sync-service-review-nothing-note", service = "Goodreads")
    );

    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    let left_out = ryn_api::ServiceLeftOut {
        book: BookId(3),
        title: "Dune".to_owned(),
        reason: ryn_text::text!("fault-network-lost").to_owned(),
    };
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((
            ServiceSyncPreview {
                changes: Vec::new(),
                left_out: vec![left_out.clone()],
                progress: Vec::new(),
                unmatched: 0,
            },
            Vec::new(),
        )),
    });
    let review = view.sync.service_review.as_ref().unwrap();
    assert!(review.has_nothing());
    assert_eq!(review.left_out(), [left_out]);
    assert_eq!(
        review.nothing_note(),
        ryn_text::text!(
            "sync-service-review-nothing-left-out-note",
            service = "Goodreads"
        )
    );
}

#[test]
fn nothing_to_sync_counts_the_books_without_a_match_and_claims_only_the_other_books() {
    let review_of = |changes: Vec<ServiceChange>, unmatched: u32| {
        let mut review = ServiceReview::new(library(), "goodreads".into(), "Goodreads".into(), 1);
        let preview = ServiceSyncPreview {
            unmatched,
            ..preview(changes)
        };
        review.show(preview, Vec::new());
        review
    };
    let same = "Your shelves, ratings, reviews and dates read are the same in Readwyn and on \
                Goodreads.";
    let others = "The other books are the same in Readwyn and on Goodreads.";
    let one = "1 book could not be matched on Goodreads.";
    let twelve = "12 books could not be matched on Goodreads.";
    for (unmatched, line, note) in [
        (0, None, same.to_owned()),
        (1, Some(one.to_owned()), format!("{one} {others}")),
        (12, Some(twelve.to_owned()), format!("{twelve} {others}")),
    ] {
        let review = review_of(Vec::new(), unmatched);
        assert_eq!(review.nothing_note(), note);
        assert_eq!(review.unmatched_line(), line);
    }
    let change = to_service(1, None, state(None, Some(8)));
    let review = review_of(vec![change], 12);
    assert_eq!(review.unmatched_line().as_deref(), Some(twelve));
}

fn reviewed_parts() -> ViewState {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    let reading = state(Some(ReadingStatus::CurrentlyReading), None);
    let owned = to_service(
        1,
        Some(reading.clone()),
        ServiceBookState {
            shelves: vec!["owned".to_owned()],
            rating: Some(8),
            ..reading.clone()
        },
    );
    let mut finished = to_service(
        2,
        Some(reading),
        ServiceBookState {
            status: Some(ReadingStatus::Read),
            shelves: vec!["owned".to_owned()],
            read_at: Some(Timestamp(400 * DAY)),
            ..ServiceBookState::default()
        },
    );
    finished.links = vec![ServiceLink {
        direction: ServiceDirection::ToService,
        fields: vec![ServiceField::Status, ServiceField::DateRead],
    }];
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((preview(vec![owned, finished]), Vec::new())),
    });
    view
}

#[test]
fn one_change_of_a_book_goes_without_the_others() {
    let mut view = reviewed_parts();
    let review = view.sync.service_review.as_mut().unwrap();
    let owned = ServiceField::Shelf("owned".to_owned());
    assert_eq!(review.book_tick(BookId(1)), BookTick::All);
    review.toggle_change(BookId(1), &ServiceField::Rating);
    assert_eq!(review.book_tick(BookId(1)), BookTick::Some);
    let book = review.tab_changes()[0].clone();
    assert_eq!(
        review.group_summary(&book, Timestamp(30 * DAY)),
        "2 changes · 1 ticked"
    );
    assert_eq!(review.ticked_summary(), "4 of 5 changes ticked");
    let request = view.sync.service_sync_request().unwrap();
    let first = &request.changes[0];
    assert_eq!(first.fields(ServiceDirection::ToService), [owned]);
    assert_eq!(first.to_service.as_ref().unwrap().after.rating, None);
    view.apply_service_sync(
        request.seq,
        ServiceSyncReport {
            pushed: vec![BookId(1), BookId(2)],
            done: request.changes.clone(),
            ..ServiceSyncReport::default()
        },
    );
    let ServicePhase::Done(summary) = &view.sync.service_review.as_ref().unwrap().phase else {
        panic!("no summary");
    };
    assert_eq!(summary.left_out.len(), 1);
    let left = summary.left_out[0].change.as_ref().unwrap();
    assert_eq!(
        left.fields(ServiceDirection::ToService),
        [ServiceField::Rating]
    );
}

#[test]
fn the_tick_of_a_book_ticks_all_its_changes_or_none() {
    let mut view = reviewed_parts();
    let review = view.sync.service_review.as_mut().unwrap();
    review.toggle_change(BookId(1), &ServiceField::Rating);
    review.toggle_book(BookId(1));
    assert_eq!(review.book_tick(BookId(1)), BookTick::All);
    review.toggle_book(BookId(1));
    assert_eq!(review.book_tick(BookId(1)), BookTick::None);
    assert_eq!(
        review.ticked_summary(),
        "3 of 5 changes ticked",
        "book 2 keeps its ticks"
    );
}

#[test]
fn linked_changes_tick_together_and_stand_together() {
    let mut view = reviewed_parts();
    let review = view.sync.service_review.as_mut().unwrap();
    let book = review.tab_changes()[1].clone();
    let rows = rows(&book, ServiceTab::ToService);
    let places: Vec<_> = rows.iter().map(|r| (r.key.clone(), r.link)).collect();
    assert_eq!(
        places,
        [
            (ServiceField::Status, LinkPlace::First),
            (ServiceField::DateRead, LinkPlace::Last),
            (ServiceField::Shelf("owned".to_owned()), LinkPlace::Alone),
        ]
    );
    assert_eq!(review.link_note(), "Goodreads changes these together.");
    review.toggle_change(BookId(2), &ServiceField::DateRead);
    assert!(!review.is_change_ticked(
        BookId(2),
        ServiceDirection::ToService,
        &ServiceField::Status
    ));
    assert!(!review.is_change_ticked(
        BookId(2),
        ServiceDirection::ToService,
        &ServiceField::DateRead
    ));
    assert_eq!(review.book_tick(BookId(2)), BookTick::Some);
    review.toggle_change(BookId(2), &ServiceField::Status);
    assert_eq!(review.book_tick(BookId(2)), BookTick::All);
}

#[test]
fn the_progress_group_names_each_book_with_its_last_progress_sent() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    let sent = ServiceProgressSent {
        percent: 30,
        at: Timestamp(27 * DAY),
    };
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((
            ServiceSyncPreview {
                changes: Vec::new(),
                left_out: Vec::new(),
                progress: vec![
                    ServiceProgressNote {
                        book: BookId(4),
                        title: "Piranesi".to_owned(),
                        percent: 43,
                        last_sent: Some(sent),
                    },
                    ServiceProgressNote {
                        book: BookId(5),
                        title: "Dune".to_owned(),
                        percent: 12,
                        last_sent: None,
                    },
                ],
                unmatched: 0,
            },
            Vec::new(),
        )),
    });
    let review = view.sync.service_review.as_ref().unwrap();
    assert!(review.has_nothing(), "progress is no change of the sync");
    let now = Timestamp(30 * DAY);
    let lines: Vec<String> = review
        .progress()
        .iter()
        .map(|p| review.progress_line(p, now))
        .collect();
    assert_eq!(
        lines,
        ["43% · last sent 30% on 28\u{a0}Jan", "12% · never sent"]
    );
    assert_eq!(
        review.progress_note(),
        "The sync does not send progress. To send the progress of a book, use “Send progress \
         to Goodreads” in the menu of the book."
    );
}

#[test]
fn each_change_stands_in_both_tabs_and_only_the_picked_direction_starts_ticked() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    let mut both = from_service(1, state(None, Some(6)), state(None, Some(8)));
    both.to_service = Some(ServiceStateChange {
        before: Some(state(None, Some(8))),
        after: state(None, Some(6)),
    });
    both.unpicked = vec![(ServiceDirection::ToService, ServiceField::Rating)];
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((preview(vec![both.clone()]), Vec::new())),
    });
    let review = view.sync.service_review.as_mut().unwrap();
    assert_eq!(review.tab, ServiceTab::FromService);
    assert_eq!(review.tab_count(ServiceTab::ToService), 1);
    assert_eq!(review.ticked_summary(), "1 of 1 change ticked");
    review.tab = ServiceTab::ToService;
    assert_eq!(review.ticked_summary(), "0 of 1 change ticked");
    review.toggle_book(BookId(1));
    let sync = view.sync.service_sync_request().unwrap();
    assert_eq!(sync.changes.len(), 1);
    assert!(sync.changes[0].from_service.is_none());
    assert_eq!(
        sync.changes[0].to_service.as_ref().unwrap().after.rating,
        Some(6)
    );
}

#[test]
fn a_book_removed_on_the_service_starts_unticked_in_both_tabs() {
    let mut view = view_with_goodreads();
    let request = view
        .sync
        .open_service_review(library(), "goodreads".to_owned());
    let read = state(Some(ReadingStatus::Read), None);
    let mut removed = from_service(1, read.clone(), ServiceBookState::default());
    removed.to_service = Some(ServiceStateChange {
        before: None,
        after: read,
    });
    removed.remote_updated = None;
    removed.removed = true;
    removed.unpicked = vec![
        (ServiceDirection::ToService, ServiceField::Status),
        (ServiceDirection::FromService, ServiceField::Status),
    ];
    view.apply_service_preview(ServicePreviewReply {
        seq: request.seq,
        outcome: Ok((preview(vec![removed.clone()]), Vec::new())),
    });
    let review = view.sync.service_review.as_mut().unwrap();
    assert_eq!(review.tab, ServiceTab::ToService);
    assert_eq!(
        review.group_summary(&removed, Timestamp(30 * DAY)),
        "Removed from Goodreads · 1 change · not ticked"
    );
    review.tab = ServiceTab::FromService;
    assert_eq!(
        review.group_summary(&removed, Timestamp(30 * DAY)),
        "Removed from Goodreads · 1 change · not ticked"
    );
    assert!(view.sync.service_sync_request().is_none());
}

fn switch_of(old: (&str, Option<&str>), new: (&str, Option<&str>)) -> ServiceChange {
    let with = |id: &str, (title, isbn): (&str, Option<&str>)| ServiceBookState {
        edition: Some(ryn_api::ServiceEdition {
            id: id.to_owned(),
            title: title.to_owned(),
            isbn: isbn.map(str::to_owned),
        }),
        ..state(Some(ReadingStatus::ToRead), None)
    };
    ServiceChange {
        book: BookId(1),
        title: "Dune".to_owned(),
        remote_id: "200".to_owned(),
        to_service: Some(ServiceStateChange {
            before: Some(with("100", old)),
            after: with("200", new),
        }),
        from_service: None,
        remote_updated: None,
        links: Vec::new(),
        unpicked: Vec::new(),
        removed: false,
        cuts_review: false,
        leaves_reads: true,
    }
}

#[test]
fn a_switch_of_the_edition_names_both_editions() {
    let names = |old, new| {
        let rows = rows(&switch_of(old, new), ServiceTab::ToService);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].kind, ChangeKind::Update);
        match rows[0].content.clone() {
            RowContent::Values { old, new, .. } => (old, new),
            other => panic!("{other:?}"),
        }
    };
    let pair = |old: &str, new: &str| (old.to_owned(), new.to_owned());
    assert_eq!(
        names(("Dune", None), ("Dune: Deluxe", None)),
        pair("Dune", "Dune: Deluxe")
    );
    assert_eq!(
        names(("Dune", Some("9780340839935")), ("Dune", None)),
        pair("Dune · ISBN 9780340839935", "Dune · ID 200")
    );
    assert_eq!(
        names(("Dune", None), ("Dune", None)),
        pair("Dune · ID 100", "Dune · ID 200")
    );
}

#[test]
fn a_switch_that_leaves_reads_behind_warns_in_the_review() {
    let change = switch_of(("Dune", None), ("Dune: Deluxe", None));
    let mut review = ServiceReview::new(
        LibraryId("home".to_owned()),
        "goodreads".to_owned(),
        "Goodreads".to_owned(),
        1,
    );
    review.show(
        ServiceSyncPreview {
            changes: vec![change.clone()],
            ..ServiceSyncPreview::default()
        },
        Vec::new(),
    );
    let warning = |change: &ServiceChange| {
        let rows = review.change_rows(change, ServiceTab::ToService, true);
        rows[0].warning.clone()
    };
    let words = ryn_text::text!("sync-service-review-leaves-reads", service = "Goodreads");
    assert_eq!(warning(&change), Some(words));
    let quiet = ServiceChange {
        leaves_reads: false,
        ..change.clone()
    };
    assert_eq!(warning(&quiet), None);
    let line = review.group_summary(&change, Timestamp(0));
    let other = ryn_text::text!("sync-service-review-other-edition", service = "Goodreads");
    assert!(line.starts_with(&other), "{line}");
}
