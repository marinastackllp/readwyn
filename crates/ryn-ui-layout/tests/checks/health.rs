//! Library health (`HealthDuplicates.dc.html`, `HealthChecks.dc.html`): the place in the
//! sidebar, the duplicate groups with their books side by side, the list of checks, the
//! findings, and the review of "Add books" (`ImportDuplicates.dc.html`).

use crate::common;

use common::*;
use gpui::TestAppContext;
use ryn_api::health::*;
use ryn_api::*;
use ryn_view::health::{EditFrom, HealthTab};
use ryn_view::state::Screen;

fn panel() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Middlemarch", &["Eliot, George"])),
        detail(row(3, "MIDDLEMARCH", &["George Eliot"])),
    ]);
    let book = |id: u64, author: &str| DuplicateBook {
        row: row(id, "Middlemarch", &[author]),
        size: 1_800_000,
    };
    let counts = Check::ALL
        .iter()
        .map(|check| CheckCount {
            check: *check,
            count: u32::from(*check == Check::Case),
            ignored: 0,
        })
        .collect();
    fake.health = Some(LibraryHealth {
        duplicates: vec![DuplicateGroup {
            strength: MatchStrength::SameEdition,
            reason: "ISBN 9780141439549".into(),
            books: vec![book(1, "George Eliot"), book(2, "Eliot, George")],
        }],
        duplicate_count: 1,
        checks: counts,
        fields: DetailField::DEFAULT.to_vec(),
        unchecked: 0,
    });
    fake.findings = vec![Findings {
        check: Check::Case,
        findings: vec![Finding {
            row: row(3, "MIDDLEMARCH", &["George Eliot"]),
            detail: "Title in capitals".into(),
        }],
        total: 1,
        ignored: 0,
        settled: 0,
        ignored_findings: Vec::new(),
    }];
    fake
}

#[test]
fn the_panel_shows_each_duplicate_group_with_its_books_side_by_side() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, panel(), Appearance::default(), 1280., 800.);
    let nav = bounds(vcx, "nav-health");
    assert!(f(nav.size.height) > 0.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    let header = bounds(vcx, "health-header");
    assert_eq!(f(header.size.height), 52.);
    let group = bounds(vcx, "health-group 0");
    let column = bounds(vcx, "health-duplicates-column");
    // The groups sit 28 px from the edge of the page, in a column at most 1000 px wide.
    assert_eq!(f(column.left()), 236.);
    assert_eq!(f(group.left()), 236. + 28.);
    assert!(f(group.size.width) <= 1000. - 56. + 0.5, "{group:?}");
    view.read_with(vcx, |v, _| assert_eq!(v.state.health.total(), Some(2)));
}

#[test]
fn a_check_lists_its_findings_and_ignore_for_this_book_reaches_the_backend() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let ignored = fake.ignored.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
    });
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.health.shown_check(), Check::Case)
    });
    let list = bounds(vcx, "health-check-list");
    assert_eq!(f(list.size.width), 268.);
    let finding = bounds(vcx, "health-finding 3");
    assert!(
        f(finding.left()) >= f(list.right()) + 32. - 0.5,
        "{finding:?}"
    );
    assert!(vcx.debug_bounds("health-check case").is_some());
    update(&view, vcx, |v, _, cx| {
        v.ignore_finding(BookId(3), Check::Case, cx)
    });
    assert_eq!(*ignored.lock().unwrap(), vec![(BookId(3), Check::Case)]);
}

#[test]
fn the_review_of_add_books_shows_each_file_with_its_choices() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, panel(), Appearance::default(), 1280., 800.);
    let matched = |can_add_to| AddMatch {
        path: "/in/Middlemarch.epub".into(),
        title: "Middlemarch".into(),
        authors: vec!["George Eliot".into()],
        format: Format::Epub,
        book: row(1, "Middlemarch", &["George Eliot"]),
        strength: MatchStrength::SameEdition,
        can_add_to,
    };
    let report = AddReport {
        review: vec![matched(true), matched(false)],
        ..AddReport::default()
    };
    update(&view, vcx, |v, _, cx| v.open_add_review(&report, cx));
    let sheet = bounds(vcx, "add-review-sheet");
    assert_eq!(f(sheet.size.width), 640.);
    assert!(vcx.debug_bounds("add-review 0").is_some());
    assert!(vcx.debug_bounds("add-review 1").is_some());
    assert!(vcx.debug_bounds("add-choice 0 2").is_some());
    assert!(vcx.debug_bounds("add-choice 1 2").is_none());
    // A title in Latin quotation marks keeps the gap of 4 px before "· EPUB" (AE2).
    let title = bounds(vcx, "add-review-title 0");
    let format = bounds(vcx, "add-review-format 0");
    assert!(
        (f(format.left()) - f(title.right()) - 4.).abs() < 0.5,
        "{title:?} {format:?}"
    );
    // The note stands 4 px under the choices (`ImportDuplicates.dc.html`).
    let (choice, note) = (
        bounds(vcx, "add-choice 1 0"),
        bounds(vcx, "add-review-note 1"),
    );
    assert_eq!(
        f(note.top()) - f(choice.bottom()),
        4.,
        "{note:?} under {choice:?}"
    );
    update(&view, vcx, |v, _, cx| v.skip_all(cx));
    // A debug bound can stay from an earlier frame: the view state proves the sheet is gone.
    view.read_with(vcx, |v, _| assert!(v.state.health.review.is_none()));
}

pub fn small_cover() -> Fake {
    let mut fake = panel();
    fake.findings = vec![Findings {
        check: Check::SmallCover,
        findings: vec![Finding {
            row: row(1, "Middlemarch", &["George Eliot"]),
            detail: "The cover is 500 pixels high".into(),
        }],
        total: 1,
        ignored: 0,
        settled: 2,
        ignored_findings: Vec::new(),
    }];
    fake
}

#[test]
fn fetch_a_cover_without_a_taller_cover_says_so_and_loads_the_findings_again() {
    let mut cx = TestAppContext::single();
    let fake = small_cover();
    let asked = fake.taller_cover_asked.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
        v.select_check(Check::SmallCover, cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.edit_from_health(BookId(1), EditFrom::FetchCover, window, cx)
    });
    assert_eq!(*asked.lock().unwrap(), vec![BookId(1)]);
    view.read_with(vcx, |v, _| {
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some(ryn_view::health::no_taller_cover())
        );
        assert!(!v.edit_open());
        assert_eq!(v.state.screen, Screen::Health);
    });
}

#[test]
fn fetch_a_cover_with_a_taller_cover_opens_edit_details_with_it() {
    let mut cx = TestAppContext::single();
    let mut fake = small_cover();
    fake.taller_cover = Some(CoverImage {
        bytes: Vec::new(),
        extension: "jpg".into(),
        width: 800,
        height: 1200,
        origin: CoverOrigin::Fetched("google".into()),
        replaces: Some(CoverSize {
            width: 330,
            height: 500,
        }),
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.edit_from_health(BookId(1), EditFrom::FetchCover, window, cx)
    });
    // The sheet opens when the book has loaded.
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(100));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open());
        let form = v.edit_form().unwrap();
        assert_eq!(form.book, BookId(1));
        assert_eq!(
            form.cover_line().as_deref(),
            Some("New cover · Google\u{a0}Books")
        );
    });
}

pub fn missing_details() -> Fake {
    let mut fake = panel();
    let mut counts = fake.health.clone().unwrap();
    for count in &mut counts.checks {
        count.count = u32::from(count.check == Check::MissingDetails) * 2;
    }
    fake.health = Some(counts);
    fake.findings = vec![Findings {
        check: Check::MissingDetails,
        findings: vec![
            Finding {
                row: row(1, "Middlemarch", &["George Eliot"]),
                detail: "No description, ISBN".into(),
            },
            Finding {
                row: row(2, "Middlemarch", &["Eliot, George"]),
                detail: "No cover".into(),
            },
        ],
        total: 2,
        ignored: 0,
        settled: 0,
        ignored_findings: Vec::new(),
    }];
    fake
}

pub fn checks_of(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut gpui::VisualTestContext,
    check: Check,
) {
    update(view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
        v.select_check(check, cx);
    });
}

#[test]
fn a_fix_from_the_panel_opens_edit_details_over_the_panel() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        missing_details(),
        Appearance::default(),
        1280.,
        800.,
    );
    checks_of(&view, vcx, Check::MissingDetails);

    update(&view, vcx, |v, window, cx| {
        v.edit_from_health(BookId(1), EditFrom::Plain, window, cx)
    });
    settle(vcx);

    view.read_with(vcx, |v, _| {
        assert!(v.edit_open());
        assert_eq!(v.edit_form().unwrap().book, BookId(1));
        assert_eq!(v.state.screen, Screen::Health);
        assert_eq!(v.state.health.tab, HealthTab::Checks);
        assert_eq!(v.state.health.shown_check(), Check::MissingDetails);
        assert_eq!(v.state.book.selected, None);
    });
    assert!(vcx.debug_bounds("health-finding 2").is_some());
}

#[test]
fn saving_or_cancelling_edit_details_returns_to_the_same_check_with_its_findings_loaded_again() {
    let mut cx = TestAppContext::single();
    let fake = missing_details();
    let loads = fake.health_loads.clone();
    let edits = fake.edits.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    checks_of(&view, vcx, Check::MissingDetails);
    let edit = |vcx: &mut gpui::VisualTestContext| {
        update(&view, vcx, |v, window, cx| {
            v.edit_from_health(BookId(1), EditFrom::Plain, window, cx)
        });
        settle(vcx);
    };

    edit(vcx);
    let before = *loads.lock().unwrap();
    update(&view, vcx, |v, _, cx| {
        v.edit_form_mut().unwrap().values.title = "Middlemarch: A Study".into();
        v.edit_changed(cx);
    });
    update(&view, vcx, |v, window, cx| v.save_edit(window, cx));
    settle(vcx);
    assert_eq!(edits.lock().unwrap().len(), 1);
    assert!(*loads.lock().unwrap() > before, "the findings load again");
    view.read_with(vcx, |v, _| {
        assert!(!v.edit_open());
        assert_eq!(v.state.screen, Screen::Health);
        assert_eq!(v.state.health.shown_check(), Check::MissingDetails);
        assert!(v.state.health.findings.is_some());
    });

    edit(vcx);
    let before = *loads.lock().unwrap();
    update(&view, vcx, |v, window, cx| v.cancel_edit(window, cx));
    settle(vcx);
    assert!(*loads.lock().unwrap() > before);
    view.read_with(vcx, |v, _| {
        assert!(!v.edit_open());
        assert_eq!(v.state.screen, Screen::Health);
        assert_eq!(v.state.health.shown_check(), Check::MissingDetails);
    });
    assert_eq!(edits.lock().unwrap().len(), 1, "cancel saves nothing");
}

#[test]
fn the_heads_of_missing_details_and_small_cover_have_their_bulk_fetch() {
    let mut cx = TestAppContext::single();
    let fake = missing_details();
    let fetches = fake.health_fetches.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    checks_of(&view, vcx, Check::MissingDetails);
    let button = bounds(vcx, "health-fetch-details");
    let findings = bounds(vcx, "health-findings-column");
    assert!(f(button.right()) <= f(findings.right()) + 0.5, "{button:?}");

    update(&view, vcx, |v, _, cx| {
        v.start_health_fetch(Check::MissingDetails, cx)
    });
    settle(vcx);
    assert_eq!(*fetches.lock().unwrap(), vec![Check::MissingDetails]);

    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, panel(), Appearance::default(), 1280., 800.);
    checks_of(&view, vcx, Check::Case);
    assert!(vcx.debug_bounds("health-fetch-details").is_none());
    assert!(vcx.debug_bounds("health-fetch-covers").is_none());

    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, small_cover(), Appearance::default(), 1280., 800.);
    checks_of(&view, vcx, Check::SmallCover);
    assert!(vcx.debug_bounds("health-fetch-covers").is_some());
}

pub fn found_details() -> ryn_view::health::fetch::FetchDetails {
    ryn_view::health::fetch::FetchDetails {
        job: Some(JobId(7)),
        library: Some(LibraryId("home".into())),
        found: Some(FoundDetails {
            job: Some(JobId(7)),
            books: 2,
            changes: vec![DetailsChange {
                book: BookId(1),
                title: "Middlemarch".into(),
                authors: vec!["George Eliot".into()],
                thumb: None,
                fields: vec![
                    FoundField {
                        field: DetailField::Description,
                        value: FoundValue::Text("A study of provincial life.".into()),
                        source: "openlibrary".into(),
                        source_name: "Open Library".into(),
                    },
                    FoundField {
                        field: DetailField::Isbn,
                        value: FoundValue::Text("9780141439549".into()),
                        source: "openlibrary".into(),
                        source_name: "Open Library".into(),
                    },
                ],
            }],
            kept: vec![KeptDetails {
                book: BookId(2),
                title: "Middlemarch".into(),
                reason: DetailsKept::NotFound,
            }],
        }),
        reviewing: false,
        unticked: Default::default(),
    }
}

#[test]
fn the_found_details_show_in_the_panel_and_their_review_ticks_each_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        missing_details(),
        Appearance::default(),
        1280.,
        800.,
    );
    checks_of(&view, vcx, Check::MissingDetails);
    update(&view, vcx, |v, window, cx| {
        v.set_fetch_details(found_details(), window, cx)
    });
    let notice = bounds(vcx, "details-found-notice");
    let head = bounds(vcx, "health-fetch-details");
    assert!(
        f(notice.bottom()) <= f(head.top()),
        "the notice is over the head"
    );

    let mut run = found_details();
    run.reviewing = true;
    update(&view, vcx, |v, window, cx| {
        v.set_fetch_details(run, window, cx)
    });
    let sheet = bounds(vcx, "details-sheet");
    assert_eq!(f(sheet.size.width), 680.);
    assert!(vcx.debug_bounds("details-field 1 description").is_some());
    assert!(vcx.debug_bounds("details-field 1 ISBN").is_some());
    view.read_with(vcx, |v, _| {
        assert_eq!(v.fetch_details().ticked().len(), 2);
        assert_eq!(v.state.screen, Screen::Health);
    });
}

/// While the app reads the files, the counts of the checks still change. The note
/// "Reading the files of the library: N left." stands at the head of the list of checks,
/// also beside a check that is not of the group Files (`HealthChecksReading.dc.html`).
#[test]
fn the_note_of_the_files_read_stands_at_the_head_of_the_list_of_checks() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    if let Some(health) = fake.health.as_mut() {
        health.unchecked = 66;
    }
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
    });
    update(&view, vcx, |v, _, cx| {
        v.state.health.checking_files = true;
        cx.notify();
    });
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.health.shown_check(), Check::Case)
    });
    let list = bounds(vcx, "health-check-list");
    let note = bounds(vcx, "health-reading-note");
    let first = bounds(vcx, "health-check missing-details");
    assert!(
        f(note.left()) >= f(list.left()) && f(note.right()) <= f(list.right()) + 0.5,
        "{note:?} in {list:?}"
    );
    assert!(
        f(note.bottom()) <= f(first.top()) + 0.5,
        "{note:?} {first:?}"
    );
}

/// With Larger text at 150 % (a layout of 853 px), the list of checks (268 px) and the
/// findings (420 px at least) do not fit side by side: the list takes the whole width,
/// with its groups in columns, and the findings come under it
/// (`HealthChecksLarger150.dc.html`). Without it, an author showed one letter on each line.
#[test]
fn with_larger_text_at_150_the_list_of_checks_stacks_over_the_findings() {
    let mut cx = TestAppContext::single();
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent150;
    let (view, vcx) = open(&mut cx, panel(), appearance, 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
    });
    let list = bounds(vcx, "health-check-list");
    let finding = bounds(vcx, "health-finding 3");
    assert!(f(list.size.width) > 268. + 300., "{list:?}");
    assert!(f(finding.top()) >= f(list.bottom()), "{finding:?} {list:?}");
    assert!(f(finding.size.width) >= 420. - 64., "{finding:?}");
    // The groups stand side by side: Series starts beside Details, not under it.
    let details = bounds(vcx, "health-check missing-details");
    let series = bounds(vcx, "health-check series-gap");
    assert!(
        f(series.left()) > f(details.left()),
        "{details:?} {series:?}"
    );
}

/// At 125 % (a layout of 1024 px) the list and the findings still fit side by side.
#[test]
fn with_larger_text_at_125_the_list_of_checks_stays_beside_the_findings() {
    let mut cx = TestAppContext::single();
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent125;
    let (view, vcx) = open(&mut cx, panel(), appearance, 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
    });
    let list = bounds(vcx, "health-check-list");
    assert_eq!(f(list.size.width), 268.);
    let finding = bounds(vcx, "health-finding 3");
    assert!(f(finding.left()) >= f(list.right()), "{finding:?}");
}

/// The facts of a book (`dl.facts`) keep the margin of 1em that the browser gives a `dl`
/// under it: `.facts` sets only its top margin (`HealthDuplicates.dc.html`). Under the
/// facts of a group are 12.5 px of that margin, the padding of 18 px, and the border.
#[test]
fn the_facts_of_a_duplicate_keep_the_margin_of_the_board_under_them() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, panel(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    let group = bounds(vcx, "health-group 0");
    let facts = bounds(vcx, "health-facts 0 0");
    assert_eq!(
        f(group.bottom()) - f(facts.bottom()),
        12.5 + 18. + 1.,
        "{facts:?} in {group:?}"
    );
}

/// The merge sheet (`HealthMerge.dc.html`): the line of a format that both books have
/// ends 2 px under its text (`padding: 8px 0 2px`), and "The kept book gets" is a list
/// of rows 20 px high, 2 px apart (`.facts`, `gap: 2px`).
#[test]
fn the_merge_sheet_keeps_the_spacing_of_the_board() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    let file = |id: u64| MergeFile {
        book: BookId(id),
        size: 1_800_000,
        added: None,
    };
    fake.merge_plan = Some(MergePlan {
        keep: BookId(1),
        formats: vec![MergeFormat {
            format: Format::Epub,
            files: vec![file(1), file(2)],
        }],
        shelves: vec!["Victorian".into()],
        reads: 1,
        highlights: 3,
        identifiers: vec!["goodreads".into()],
        reading: Vec::new(),
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.open_duplicate_merge(0, cx));
    settle(vcx);
    let line = bounds(vcx, "merge-format EPUB");
    assert_eq!(f(line.size.height), 8. + 17. + 2., "{line:?}");
    let first = bounds(vcx, "merge-gets 0");
    let second = bounds(vcx, "merge-gets 1");
    assert_eq!(
        f(second.top()) - f(first.top()),
        22.,
        "{first:?} {second:?}"
    );
}

/// `HealthMerge.dc.html`: the foot `.sh-f` has the note, an empty `.grow`, and the buttons,
/// 10 px apart. The note wraps, so that "Combine" keeps the 24 px at the right of the sheet,
/// and it ends 20 px before "Cancel". In the seventh check the note stayed on one line and
/// pushed "Combine" past the right edge of the sheet.
#[test]
fn the_note_of_the_merge_sheet_wraps_and_combine_keeps_24_px_at_the_right() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    let file = |id: u64| MergeFile {
        book: BookId(id),
        size: 1_800_000,
        added: None,
    };
    fake.merge_plan = Some(MergePlan {
        keep: BookId(1),
        formats: vec![MergeFormat {
            format: Format::Epub,
            files: vec![file(1), file(2)],
        }],
        shelves: vec!["Victorian".into()],
        reads: 1,
        highlights: 3,
        identifiers: vec!["goodreads".into()],
        reading: Vec::new(),
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.open_duplicate_merge(0, cx));
    settle(vcx);
    let sheet = bounds(vcx, "health-sheet-sheet");
    let note = bounds(vcx, "merge-note");
    let cancel = bounds(vcx, "merge-cancel");
    let apply = bounds(vcx, "merge-apply");
    assert_eq!(
        f(sheet.right()) - f(apply.right()),
        24.,
        "{apply:?} in {sheet:?}"
    );
    assert_eq!(
        f(cancel.left()) - f(note.right()),
        20.,
        "{note:?} before {cancel:?}"
    );
    assert!(f(note.size.height) > 20., "the note wraps: {note:?}");
}

/// The rows of a fix (`HealthFixCase.dc.html`, `.chg`): a grid of 28 px, 120 px, and
/// the rest, 10 px apart. A row is 8 px above and under a line of 20 px, and the rule of
/// the next row: the lines are 37 px apart. The new value is a chip in the line: it adds
/// no height.
#[test]
fn the_rows_of_a_fix_keep_the_columns_of_the_board() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, panel(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    let request = FixRequest::Case { book: None };
    update(&view, vcx, |v, _, cx| v.open_fix(request.clone(), cx));
    settle(vcx);
    let change = |title: &str, before: &str, after: &str| FixChange {
        book: BookId(3),
        title: title.into(),
        field: FixField::Title,
        before: before.into(),
        after: after.into(),
        authors: Vec::new(),
        series: None,
    };
    let preview = FixPreview {
        changes: vec![
            change("MIDDLEMARCH", "MIDDLEMARCH", "Middlemarch"),
            change(
                "the remains of the day",
                "the remains of the day",
                "The Remains of the Day",
            ),
        ],
        spellings: Vec::new(),
        keep: None,
    };
    update(&view, vcx, move |v, _, cx| {
        v.state.health.sheet = Some(ryn_view::health::HealthSheet::Fix(
            ryn_view::health::FixSheet {
                request,
                preview: Some(preview),
                unticked: Default::default(),
            },
        ));
        cx.notify();
    });
    settle(vcx);
    let first = bounds(vcx, "fix-change 0");
    let second = bounds(vcx, "fix-change 1");
    assert_eq!(
        f(second.top()) - f(first.top()),
        8. + 20. + 8.,
        "{first:?} {second:?}"
    );
    let kind = bounds(vcx, "fix-kind 0");
    let value = bounds(vcx, "fix-value 0");
    assert_eq!(f(kind.left()) - f(first.left()), 28. + 10.);
    assert_eq!(f(value.left()) - f(first.left()), 28. + 10. + 120. + 10.);
}

/// In the review of found details (`HealthMissingReview.dc.html`), the value of a field
/// of one line is a chip as wide as its text (`.new` is inline), not a band across the
/// column.
#[test]
fn the_chip_of_a_found_isbn_is_as_wide_as_its_text() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        missing_details(),
        Appearance::default(),
        1280.,
        800.,
    );
    checks_of(&view, vcx, Check::MissingDetails);
    let mut run = found_details();
    run.reviewing = true;
    update(&view, vcx, |v, window, cx| {
        v.set_fetch_details(run, window, cx)
    });
    let field = bounds(vcx, "details-field 1 ISBN");
    let chip = bounds(vcx, "details-value 1 ISBN");
    assert!(
        f(chip.size.width) < 200.,
        "{chip:?} in {field:?}: a 13-digit ISBN is about 100 px wide"
    );
}

/// In the review of found details (`HealthMissingReview.dc.html`), the chip of the size
/// of a found cover ("540 × 810") is at the top of the thumbnail: `.fv .vl .new
/// { align-self: flex-start }` applies inside `.cvr` too. Before, the app centred the
/// chip on the thumbnail, about 6 px lower.
#[test]
fn the_size_of_a_found_cover_is_at_the_top_of_its_thumbnail() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        missing_details(),
        Appearance::default(),
        1280.,
        800.,
    );
    checks_of(&view, vcx, Check::MissingDetails);
    let mut run = found_details();
    if let Some(found) = run.found.as_mut() {
        found.changes[0].fields.insert(
            0,
            FoundField {
                field: DetailField::Cover,
                value: FoundValue::Cover {
                    file: "/nonexistent/cover.jpg".into(),
                    size: CoverSize {
                        width: 540,
                        height: 810,
                    },
                },
                source: "openlibrary".into(),
                source_name: "Open Library".into(),
            },
        );
    }
    run.reviewing = true;
    update(&view, vcx, |v, window, cx| {
        v.set_fetch_details(run, window, cx)
    });
    let value = bounds(vcx, "details-value 1 cover");
    let chip = bounds(vcx, "details-cover-size 1");
    assert_eq!(f(chip.top()), f(value.top()), "{chip:?} in {value:?}");
    assert!(
        f(value.size.height) > f(chip.size.height),
        "the thumbnail is taller than the chip: {chip:?} in {value:?}"
    );
}

/// `HealthMerge.dc.html`: the merge sheet is 743 px high and ends 5 px over the bottom of
/// a window 800 px high; the board holds it to no bottom padding. A sheet with more than
/// the window has room for ends at the bottom of the window, and its body scrolls. Before,
/// the sheet stopped 24 px over the bottom and cut the last line of the board.
#[test]
fn a_tall_merge_sheet_reaches_the_bottom_of_the_window() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    let file = |id: u64| MergeFile {
        book: BookId(id),
        size: 1_800_000,
        added: None,
    };
    let formats = [
        Format::Epub,
        Format::Mobi,
        Format::Pdf,
        Format::Oeb,
        Format::Cbz,
        Format::Cb7,
        Format::Cbt,
    ];
    fake.merge_plan = Some(MergePlan {
        keep: BookId(1),
        formats: formats
            .into_iter()
            .map(|format| MergeFormat {
                format,
                files: vec![file(1), file(2)],
            })
            .collect(),
        shelves: vec!["Victorian".into()],
        reads: 1,
        highlights: 3,
        identifiers: vec!["goodreads".into()],
        reading: Vec::new(),
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.open_duplicate_merge(0, cx));
    settle(vcx);
    let sheet = bounds(vcx, "health-sheet-sheet");
    assert_eq!(f(sheet.top()), 52., "{sheet:?}");
    assert_eq!(f(sheet.bottom()), 800., "{sheet:?}");
}

/// `HealthOneName.dc.html`: the spellings and the changes are in `.sh-b`, 20 px from the
/// top and the bottom of the body, 12 px apart. Before, the changes were 8 px under the
/// spellings and 12 px over the foot, and the sheet was 13 px shorter than the board.
#[test]
fn use_one_name_keeps_the_padding_of_the_board() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, panel(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    let request = FixRequest::OneName {
        book: BookId(1),
        keep: None,
    };
    update(&view, vcx, |v, _, cx| v.open_fix(request.clone(), cx));
    settle(vcx);
    let change = |title: &str| FixChange {
        book: BookId(1),
        title: title.into(),
        field: FixField::Authors,
        before: "Tolkien, J.R.R.".into(),
        after: "J. R. R. Tolkien".into(),
        authors: Vec::new(),
        series: None,
    };
    let spelling = |name: &str, books: u32| NameSpelling {
        name: name.into(),
        books,
    };
    let preview = FixPreview {
        changes: vec![change("The Hobbit"), change("The Silmarillion")],
        spellings: vec![
            spelling("J. R. R. Tolkien", 4),
            spelling("Tolkien, J.R.R.", 2),
        ],
        keep: Some("J. R. R. Tolkien".into()),
    };
    update(&view, vcx, move |v, _, cx| {
        v.state.health.sheet = Some(ryn_view::health::HealthSheet::Fix(
            ryn_view::health::FixSheet {
                request,
                preview: Some(preview),
                unticked: Default::default(),
            },
        ));
        cx.notify();
    });
    settle(vcx);
    let body = bounds(vcx, "fix-body");
    let pick = bounds(vcx, "fix-spellings");
    let first = bounds(vcx, "fix-change 0");
    let last = bounds(vcx, "fix-change 1");
    assert_eq!(f(pick.top()) - f(body.top()), 20., "{pick:?} in {body:?}");
    assert_eq!(f(first.top()) - f(pick.bottom()), 12., "{first:?} {pick:?}");
    assert_eq!(
        f(body.bottom()) - f(last.bottom()),
        20.,
        "{last:?} in {body:?}"
    );
}

/// `HealthMissingReview.dc.html`: the fields of a book (`.fv`) are children of `.bk`,
/// whose gap of 6 px is also between two fields. Before, two fields touched, and each
/// field after the first stood 6 px too high.
#[test]
fn the_found_fields_of_a_book_are_6_px_apart() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        missing_details(),
        Appearance::default(),
        1280.,
        800.,
    );
    checks_of(&view, vcx, Check::MissingDetails);
    let mut run = found_details();
    run.reviewing = true;
    update(&view, vcx, |v, window, cx| {
        v.set_fetch_details(run, window, cx)
    });
    let first = bounds(vcx, "details-field 1 description");
    let second = bounds(vcx, "details-field 1 ISBN");
    assert_eq!(
        f(second.top()) - f(first.bottom()),
        6.,
        "{first:?} {second:?}"
    );
}

/// `HealthChecksIgnored.dc.html`: "Show 1 ignored" under the findings opens the ignored
/// finding, and its "Show again" reaches the backend.
#[test]
fn show_ignored_lists_the_ignored_findings_and_show_again_reaches_the_backend() {
    let mut cx = TestAppContext::single();
    let mut fake = missing_details();
    fake.findings[0].ignored = 1;
    fake.findings[0].ignored_findings = vec![Finding {
        row: row(3, "MIDDLEMARCH", &["George Eliot"]),
        detail: "No genre".into(),
    }];
    let shown_again = fake.shown_again.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    checks_of(&view, vcx, Check::MissingDetails);
    let toggle = bounds(vcx, "health-show-ignored");
    let last = bounds(vcx, "health-finding 2");
    assert!(f(toggle.top()) >= f(last.bottom()), "{toggle:?} {last:?}");
    assert!(vcx.debug_bounds("health-ignored-finding 3").is_none());

    update(&view, vcx, |v, _, cx| v.toggle_ignored_findings(cx));
    let ignored = bounds(vcx, "health-ignored-finding 3");
    assert!(f(ignored.top()) >= f(toggle.bottom()), "{ignored:?}");
    assert!(vcx.debug_bounds("health-show-again").is_some());
    update(&view, vcx, |v, _, cx| {
        v.show_finding_again(BookId(3), Check::MissingDetails, cx)
    });
    settle(vcx);
    assert_eq!(
        *shown_again.lock().unwrap(),
        vec![(BookId(3), Check::MissingDetails)]
    );
}

/// `HealthNotDuplicatesUndo.dc.html`: "Not duplicates" says so in a toast with Undo, and
/// Undo sends the books of the group back.
#[test]
fn not_duplicates_offers_undo_in_its_toast() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let undone = fake.undone_not_duplicates.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some("Marked as not duplicates.")
        );
    });
    assert!(vcx.debug_bounds("undo-not-duplicates").is_some());
    update(&view, vcx, |v, _, cx| v.undo_not_duplicates(cx));
    settle(vcx);
    assert_eq!(*undone.lock().unwrap(), vec![vec![BookId(1), BookId(2)]]);
    view.read_with(vcx, |v, _| assert!(v.state.health.undo.is_none()));
}

/// "Add as a new book" of the review shows every book of the library, so the search ends:
/// its text also leaves the search field.
#[test]
fn a_new_book_of_the_review_empties_the_search_field() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport {
        added: vec![BookId(9)],
        ..AddReport::default()
    }));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.type_search("persuasion", cx));
    let report = AddReport {
        review: vec![AddMatch {
            path: "/in/Persuasion.epub".into(),
            title: "Persuasion".into(),
            authors: vec!["Jane Austen".into()],
            format: Format::Epub,
            book: row(1, "Persuasion", &["Jane Austen"]),
            strength: MatchStrength::OtherEdition,
            can_add_to: false,
        }],
        ..AddReport::default()
    };
    update(&view, vcx, |v, _, cx| {
        v.open_add_review(&report, cx);
        v.choose_add_action(0, AddAction::NewBook, cx);
    });
    update(&view, vcx, |v, _, cx| v.apply_add_review(cx));
    view.read_with(vcx, |v, cx| {
        assert_eq!(v.state.library.query.filter.text, None);
        assert_eq!(v.search_text(cx), "", "the field shows no ended search");
    });
}

/// The second click of a double click comes before the reply of the first: the merge goes
/// once, and its toast stays. After an error, the button works again.
#[test]
fn a_double_click_on_combine_merges_once() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let (merges, fails) = (fake.health_merges.clone(), fake.saves_fail.clone());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    update(&view, vcx, |v, _, cx| v.open_duplicate_merge(0, cx));
    *fails.lock().unwrap() = true;
    let double_click = |vcx: &mut gpui::VisualTestContext| {
        update(&view, vcx, |v, _, cx| {
            v.apply_merge(cx);
            v.apply_merge(cx);
        })
    };
    double_click(vcx);
    assert_eq!(merges.lock().unwrap().len(), 1);
    view.read_with(vcx, |v, _| {
        assert!(v.state.notices.is_error);
        assert!(v.state.health.sheet.is_some());
    });
    *fails.lock().unwrap() = false;
    double_click(vcx);
    assert_eq!(merges.lock().unwrap().len(), 2);
    view.read_with(vcx, |v, _| {
        assert!(!v.state.notices.is_error);
        assert!(v.state.health.sheet.is_none());
    });
}

#[test]
fn a_double_click_on_save_of_a_fix_saves_once() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let (fixes, fails) = (fake.health_fixes.clone(), fake.saves_fail.clone());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    let preview = FixPreview {
        changes: vec![FixChange {
            book: BookId(3),
            title: "MIDDLEMARCH".into(),
            field: FixField::Title,
            before: "MIDDLEMARCH".into(),
            after: "Middlemarch".into(),
            authors: Vec::new(),
            series: None,
        }],
        ..FixPreview::default()
    };
    update(&view, vcx, |v, _, cx| {
        v.open_fix(FixRequest::Case { book: None }, cx)
    });
    update(&view, vcx, |v, _, cx| {
        if let Some(ryn_view::health::HealthSheet::Fix(sheet)) = &mut v.state.health.sheet {
            sheet.preview = Some(preview);
        }
        cx.notify();
    });
    *fails.lock().unwrap() = true;
    let double_click = |vcx: &mut gpui::VisualTestContext| {
        update(&view, vcx, |v, _, cx| {
            v.apply_fix(cx);
            v.apply_fix(cx);
        })
    };
    double_click(vcx);
    assert_eq!(fixes.lock().unwrap().len(), 1);
    *fails.lock().unwrap() = false;
    double_click(vcx);
    assert_eq!(fixes.lock().unwrap().len(), 2);
    view.read_with(vcx, |v, _| {
        assert!(!v.state.notices.is_error);
        assert!(v.state.health.sheet.is_none());
    });
}

fn assert_under(vcx: &mut gpui::VisualTestContext, above: &'static str, under: &'static str) {
    let (above, under) = (bounds(vcx, above), bounds(vcx, under));
    assert!(above.bottom() < under.top(), "{above:?} {under:?}");
    assert!(
        f((above.left() - under.left()).abs()) < 1.,
        "{above:?} {under:?}"
    );
    assert!(
        f((above.size.width - under.size.width).abs()) < 1.,
        "{above:?} {under:?}"
    );
}

/// `HealthDuplicatesMany.dc.html` and `HealthMergeMany.dc.html`: in a group of many copies,
/// each copy keeps the room for its cover, the labels of its facts, and a date beside them.
/// The copies of the last row stand under the copies of the row above.
#[test]
fn each_copy_of_a_large_group_has_room_for_its_facts() {
    const FACTS: [&str; 6] = [
        "health-facts 0 0",
        "health-facts 0 1",
        "health-facts 0 2",
        "health-facts 0 3",
        "health-facts 0 4",
        "health-facts 0 5",
    ];
    const KEEPS: [&str; 6] = [
        "merge-keep 0",
        "merge-keep 1",
        "merge-keep 2",
        "merge-keep 3",
        "merge-keep 4",
        "merge-keep 5",
    ];
    // The labels of 78 px, the gap of 8 px, and "12 Mar 2019".
    let facts_least = 78. + 8. + 70.;
    for copies in [3, 4, 5, 6] {
        let mut cx = TestAppContext::single();
        let mut fake = panel();
        let health = fake.health.as_mut().unwrap();
        let book = health.duplicates[0].books[0].clone();
        health.duplicates[0].books = (0..copies)
            .map(|n| {
                let mut book = book.clone();
                book.row.id = BookId(n + 1);
                book
            })
            .collect();
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
        update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
        let group = bounds(vcx, "health-group 0");
        for name in &FACTS[..copies as usize] {
            let facts = bounds(vcx, name);
            assert!(
                f(facts.size.width) >= facts_least,
                "{copies} copies, {name}: {facts:?}"
            );
            assert!(
                facts.right() <= group.right() && facts.bottom() <= group.bottom(),
                "{copies} copies, {name}: {facts:?} in {group:?}"
            );
        }
        for (above, under) in FACTS.iter().zip(&FACTS[3..copies as usize]) {
            assert_under(vcx, above, under);
        }
        update(&view, vcx, |v, _, cx| v.open_duplicate_merge(0, cx));
        let sheet = bounds(vcx, "health-sheet-sheet");
        for (above, under) in KEEPS.iter().zip(&KEEPS[2..copies as usize]) {
            assert_under(vcx, above, under);
        }
        for name in &KEEPS[..copies as usize] {
            let card = bounds(vcx, name);
            // The padding of 14 px at both sides, the cover, and its gap.
            assert!(
                f(card.size.width) >= 28. + 60. + 14. + facts_least,
                "{copies} copies, {name}: {card:?}"
            );
            assert!(
                card.left() >= sheet.left() && card.right() <= sheet.right(),
                "{copies} copies, {name}: {card:?} in {sheet:?}"
            );
        }
    }
}
