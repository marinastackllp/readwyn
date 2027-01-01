use std::collections::HashSet;

use crate::common;
use crate::common::health::*;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};
use ryn_api::health::*;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::health::{EditFrom, FixSheet, HealthSheet, HealthTab};
use ryn_view::state::Screen;

fn open_health(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, fake);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    (view, vcx)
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
    let (view, vcx) = open_with(&mut cx, fake);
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
    press_button(vcx, "Ignore for this book");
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
    let title = bounds(vcx, "add-review-title 0");
    let format = bounds(vcx, "add-review-format 0");
    assert!(
        (f(format.left()) - f(title.right()) - 4.).abs() < 0.5,
        "{title:?} {format:?}"
    );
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
    view.read_with(vcx, |v, _| assert!(v.state.health.review.is_none()));
}

#[test]
fn the_review_of_add_books_stays_at_a_switch_and_names_its_library() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    fake.libraries.push(library("work", "Work library"));
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 800.);
    let report = AddReport {
        review: vec![AddMatch {
            path: "/in/Middlemarch.epub".into(),
            title: "Middlemarch".into(),
            authors: vec!["George Eliot".into()],
            format: Format::Epub,
            book: row(1, "Middlemarch", &["George Eliot"]),
            strength: MatchStrength::SameEdition,
            can_add_to: true,
        }],
        ..AddReport::default()
    };
    let main = focused(vcx);
    update(&view, vcx, |v, _, cx| v.open_add_review(&report, cx));
    settle(vcx);
    let names = |vcx: &mut VisualTestContext| {
        shows_words(
            vcx,
            "This file is for Home library. Choose what to do with this file.",
        )
    };
    assert!(!names(vcx), "the library is on the screen");
    let before = focused(vcx);
    assert_ne!(before, main);
    press(vcx, &shortcut("cmd-2"));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.library.current, Some(LibraryId("work".into())));
        assert!(v.state.health.review.is_some(), "the review stays");
    });
    assert!(names(vcx));
    assert_eq!(focused(vcx), before, "the focus stays in the review");
    update(&view, vcx, |v, _, cx| {
        v.state.health.review.as_mut().unwrap().library = LibraryId("gone".into());
        v.reload_libraries(cx)
    });
    settle(vcx);
    view.read_with(vcx, |v, _| assert!(v.state.health.review.is_none()));
    assert_eq!(focused(vcx), main, "the focus goes back to the window");
}

#[test]
fn fetch_a_cover_without_a_taller_cover_says_so_and_loads_the_findings_again() {
    let mut cx = TestAppContext::single();
    let fake = small_cover();
    let asked = fake.taller_cover_asked.clone();
    let loads = fake.health_loads.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    checks_of(&view, vcx, Check::SmallCover);
    let before = *loads.lock().unwrap();
    press_button(vcx, "Fetch a cover");
    assert_eq!(*asked.lock().unwrap(), vec![BookId(1)]);
    assert!(*loads.lock().unwrap() > before, "the findings load again");
    view.read_with(vcx, |v, _| {
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some(
                "No taller cover on Open Library or Google Books. This book leaves Small cover \
                 until its cover changes."
            )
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

#[test]
fn a_fix_from_the_panel_opens_edit_details_over_the_panel() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, missing_details());
    checks_of(&view, vcx, Check::MissingDetails);

    let nodes = tree(vcx);
    let (edit_of_the_first, _) = nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Button && name(&nodes, n) == "Edit details")
        .min_by(|(_, a), (_, b)| a.bounds().unwrap().y0.total_cmp(&b.bounds().unwrap().y0))
        .expect("the button of the first finding");
    a11y_press(vcx, *edit_of_the_first);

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
    let edit = |vcx: &mut VisualTestContext| {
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
    let mut fake = missing_details();
    fake.findings.extend(panel().findings);
    fake.findings.extend(small_cover().findings);
    for count in &mut fake.health.as_mut().unwrap().checks {
        count.count = 1;
    }
    let fetches = fake.health_fetches.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    for (check, button) in [
        (Check::MissingDetails, Some("Fetch missing details…")),
        (Check::Case, None),
        (Check::SmallCover, Some("Find better covers…")),
    ] {
        checks_of(&view, vcx, check);
        let shown = buttons(vcx);
        for name in ["Fetch missing details…", "Find better covers…"] {
            assert_eq!(
                shown.iter().any(|b| b == name),
                button == Some(name),
                "{name} at the head of {check:?}: {shown:?}"
            );
        }
    }
    checks_of(&view, vcx, Check::MissingDetails);
    let button = bounds(vcx, "health-fetch-details");
    let findings = bounds(vcx, "health-findings-column");
    assert!(f(button.right()) <= f(findings.right()) + 0.5, "{button:?}");
    press_button(vcx, "Fetch missing details");
    assert_eq!(*fetches.lock().unwrap(), vec![Check::MissingDetails]);
}

#[test]
fn the_found_details_show_in_the_panel_and_their_review_ticks_each_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, missing_details());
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

    press_button(vcx, "Review details");
    assert_eq!(f(bounds(vcx, "details-sheet").size.width), 680.);
    let ticked = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| v.state.details_here().unwrap().ticked().len())
    };
    assert_eq!(ticked(vcx), 2);
    click_on(vcx, "details-field 1 ISBN");
    assert_eq!(ticked(vcx), 1, "a click takes the tick of its field");
    click_on(vcx, "details-field 1 description");
    assert_eq!(ticked(vcx), 0);
    view.read_with(vcx, |v, _| assert_eq!(v.state.screen, Screen::Health));
}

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

fn checks_with(
    cx: &mut TestAppContext,
    larger_text: LargerText,
) -> (Bounds<Pixels>, Bounds<Pixels>, &mut VisualTestContext) {
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = larger_text;
    let (view, vcx) = open(cx, panel(), appearance, 1280., 800.);
    checks_of(&view, vcx, Check::Case);
    let list = bounds(vcx, "health-check-list");
    let finding = bounds(vcx, "health-finding 3");
    (list, finding, vcx)
}

#[test]
fn the_list_of_checks_stands_beside_the_findings_until_larger_text_is_150_percent() {
    let mut cx = TestAppContext::single();
    let (list, finding, _) = checks_with(&mut cx, LargerText::Percent125);
    assert_eq!(f(list.size.width), 268.);
    assert!(f(finding.left()) >= f(list.right()), "{finding:?}");

    let mut cx = TestAppContext::single();
    let (list, finding, vcx) = checks_with(&mut cx, LargerText::Percent150);
    assert!(f(list.size.width) > 268. + 300., "{list:?}");
    assert!(f(finding.top()) >= f(list.bottom()), "{finding:?} {list:?}");
    assert!(f(finding.size.width) >= 420. - 64., "{finding:?}");
    let details = bounds(vcx, "health-check missing-details");
    let series = bounds(vcx, "health-check series-gap");
    assert!(
        f(series.left()) > f(details.left()),
        "{details:?} {series:?}"
    );
}

#[test]
fn the_facts_of_a_duplicate_keep_the_margin_of_the_board_under_them() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_health(&mut cx, panel());
    let group = bounds(vcx, "health-group 0");
    let facts = bounds(vcx, "health-facts 0 0");
    assert_eq!(
        f(group.bottom()) - f(facts.bottom()),
        12.5 + 18. + 1.,
        "{facts:?} in {group:?}"
    );
}

fn merge_plan(files: &[(Format, u64)]) -> MergePlan {
    let file = |id| MergeFile {
        book: BookId(id),
        size: 1_800_000,
        added: None,
    };
    MergePlan {
        keep: BookId(1),
        formats: files
            .iter()
            .map(|(format, copies)| MergeFormat {
                format: *format,
                files: (1..=*copies).map(file).collect(),
            })
            .collect(),
        shelves: vec!["Victorian".into()],
        reads: 1,
        highlights: 3,
        identifiers: vec!["goodreads".into()],
        reading: Vec::new(),
        progress: None,
    }
}

fn open_merge<'a>(
    cx: &'a mut TestAppContext,
    files: &[(Format, u64)],
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let mut fake = panel();
    fake.merge_plan = Some(merge_plan(files));
    let (view, vcx) = open_health(cx, fake);
    press_button(vcx, "Combine copies");
    (view, vcx)
}

#[test]
fn the_merge_sheet_keeps_the_spacing_of_the_board() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_merge(&mut cx, &[(Format::Epub, 2)]);
    let line = bounds(vcx, "merge-format EPUB");
    assert_eq!(f(line.size.height), 8. + 17. + 2., "{line:?}");
    let first = bounds(vcx, "merge-gets 0");
    let second = bounds(vcx, "merge-gets 1");
    assert_eq!(
        f(second.top()) - f(first.top()),
        22.,
        "{first:?} {second:?}"
    );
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

#[test]
fn a_click_chooses_each_file_of_the_merge_sheet_with_many_copies() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_merge(&mut cx, &[(Format::Epub, 18), (Format::Mobi, 2)]);
    vcx.simulate_resize(size(px(1280.), px(2400.)));
    settle(vcx);
    for (row, epub, mobi) in [
        ("merge-file EPUB 18", 18, 1),
        ("merge-file MOBI 2", 18, 2),
        ("merge-file EPUB 17", 17, 2),
        ("merge-file MOBI 1", 17, 1),
    ] {
        click_on(vcx, row);
        view.read_with(vcx, |v, _| {
            let Some(HealthSheet::Merge(sheet)) = &v.state.health.sheet else {
                panic!("the sheet is open");
            };
            assert_eq!(sheet.chosen(Format::Epub), Some(BookId(epub)), "{row}");
            assert_eq!(sheet.chosen(Format::Mobi), Some(BookId(mobi)), "{row}");
        });
    }
}

fn asks_for_the_progress(percents: &[f32]) -> MergePlan {
    let books = (1..).zip(percents).map(|(id, percent)| BookProgress {
        book: BookId(id),
        percent: *percent,
    });
    MergePlan {
        reading: vec![ReadingData::Progress],
        progress: Some(ProgressChoice {
            books: books.collect(),
            likely: BookId(2),
        }),
        ..merge_plan(&[(Format::Epub, 2)])
    }
}

/// Each choice that starts with the words, and if it is on.
fn choices(vcx: &mut VisualTestContext, start: &str) -> Vec<(String, bool)> {
    let nodes = tree(vcx);
    let radios = with_role(&nodes, Role::RadioButton).into_iter();
    let radios = radios.map(|(node, name)| (name, node.toggled() == Some(Toggled::True)));
    let mut choices: Vec<_> = radios.filter(|(name, _)| name.starts_with(start)).collect();
    choices.sort();
    choices
}

fn own_and_other(own_is_on: bool) -> [(String, bool); 2] {
    [
        ("Progress: 0% From the kept book".into(), own_is_on),
        ("Progress: 59% From the other book".into(), !own_is_on),
    ]
}

#[test]
fn the_merge_sheet_shows_the_choice_of_the_progress_only_if_the_plan_has_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_merge(&mut cx, &[(Format::Epub, 2)]);
    assert_eq!(choices(vcx, "Progress:"), []);
    assert_eq!(choices(vcx, "From the").len(), 2, "the file");
    assert!(vcx.debug_bounds("merge-progress 1").is_none());
    drop(cx);

    let mut cx = TestAppContext::single();
    let mut fake = panel();
    fake.merge_plan = Some(asks_for_the_progress(&[0.0, 59.0]));
    let (_view, vcx) = open_health(&mut cx, fake);
    press_button(vcx, "Combine copies");
    assert_eq!(choices(vcx, "Progress:"), own_and_other(false));
    let (own, other) = (
        bounds(vcx, "merge-progress 1"),
        bounds(vcx, "merge-progress 2"),
    );
    let (first, second) = (
        bounds(vcx, "merge-file EPUB 1"),
        bounds(vcx, "merge-file EPUB 2"),
    );
    assert_eq!(own.size, first.size, "the look of the choice of the file");
    assert_eq!(other.top() - own.top(), second.top() - first.top());
    assert_eq!(own.left(), first.left());
    assert!(other.bottom() < first.top(), "{other:?} above {first:?}");
}

#[test]
fn a_screen_reader_says_the_place_and_the_reason_of_each_choice_of_the_progress() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    fake.merge_plan = Some(asks_for_the_progress(&[0.0, 59.0]));
    let (_view, vcx) = open_health(&mut cx, fake);
    press_button(vcx, "Combine copies");
    let nodes = tree(vcx);
    let reason =
        "The kept book is at 0%, and another book is further. Choose the progress to keep.";
    let groups = with_role(&nodes, Role::Group).into_iter();
    let mut groups = groups.filter(|(_, name)| name == "Progress");
    let (group, _) = groups.next().expect("the section is a group");
    let mut inside = HashSet::new();
    for id in group.children() {
        collect_subtree(&nodes, *id, &mut inside);
    }
    let mut section = nodes.clone();
    section.retain(|id, _| inside.contains(id));
    let radios = with_role(&section, Role::RadioButton).into_iter();
    let mut radios: Vec<_> = radios
        .map(|(node, name)| (name, node.description().map(str::to_owned)))
        .collect();
    radios.sort();
    let [own, other] = own_and_other(false).map(|(name, _)| name);
    let said = |place| Some(format!("{place}. {reason}"));
    assert_eq!(radios, [(own, said("1 of 2")), (other, said("2 of 2"))]);
    let drawn = nodes
        .values()
        .filter(|node| [node.label(), node.value()].contains(&Some(reason)));
    assert_eq!(drawn.count(), 0, "each radio button says the line");
}

#[test]
fn a_click_and_the_keys_choose_the_progress_that_the_merge_sends() {
    for keys in [false, true] {
        let mut cx = TestAppContext::single();
        let mut fake = panel();
        fake.merge_plan = Some(asks_for_the_progress(&[0.0, 59.0]));
        let merges = fake.health_merges.clone();
        let (view, vcx) = open_health(&mut cx, fake);
        press_button(vcx, "Combine copies");
        let chosen = |vcx: &mut VisualTestContext| {
            view.read_with(vcx, |v, _| match &v.state.health.sheet {
                Some(HealthSheet::Merge(sheet)) => sheet.chosen_progress(),
                _ => panic!("the sheet is open"),
            })
        };
        assert_eq!(chosen(vcx), Some(BookId(2)), "the likely one");
        assert_eq!(choices(vcx, "Progress:"), own_and_other(false));
        assert_eq!(times_said(&tree(vcx), "the progress, the rating"), 0);
        if keys {
            assert!(tab_to(vcx, "Progress: 0%", 40), "{:?}", focused(vcx));
            press(vcx, "enter");
        } else {
            click_on(vcx, "merge-progress 1");
        }
        assert_eq!(chosen(vcx), Some(BookId(1)), "keys: {keys}");
        assert_eq!(choices(vcx, "Progress:"), own_and_other(true));
        assert!(times_said(&tree(vcx), "the progress, the rating") > 0);
        click_on(vcx, "merge-apply");
        let sent: Vec<_> = merges.lock().unwrap().iter().map(|m| m.progress).collect();
        assert_eq!(sent, [Some(BookId(1))], "keys: {keys}");
    }
}

fn the_choice_of_the_progress_wraps_inside_the_sheet(code: &str) {
    in_language(code);
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    fake.merge_plan = Some(asks_for_the_progress(&[0.0, 59.0, 75.0]));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 960., 640.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
    });
    update(&view, vcx, |v, _, cx| {
        set_copies(v, 3);
        v.open_duplicate_merge(0, cx);
    });
    settle(vcx);
    let sheet = bounds(vcx, "health-sheet-sheet");
    let line = bounds(vcx, "merge-progress-line");
    let options = ["merge-progress 1", "merge-progress 2", "merge-progress 3"];
    for name in options {
        let option = bounds(vcx, name);
        assert!(
            option.left() > sheet.left() && option.right() < sheet.right(),
            "{code}: {name} {option:?} in {sheet:?}"
        );
        assert!(line.bottom() <= option.top(), "{code}: {line:?} {option:?}");
    }
    assert!(
        line.right() < sheet.right(),
        "{code}: {line:?} in {sheet:?}"
    );
}

#[test]
fn the_choice_of_the_progress_wraps_inside_the_sheet_in_tamil() {
    ryn_test_rules::own_process!();
    the_choice_of_the_progress_wraps_inside_the_sheet("ta");
}

#[test]
fn the_choice_of_the_progress_wraps_inside_the_sheet_in_german() {
    ryn_test_rules::own_process!();
    the_choice_of_the_progress_wraps_inside_the_sheet("de");
}

fn show_fix(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    request: FixRequest,
    preview: FixPreview,
) {
    update(view, vcx, |v, _, cx| {
        v.state.health.sheet = Some(HealthSheet::Fix(FixSheet {
            request,
            preview: Some(preview),
            unticked: Default::default(),
        }));
        cx.notify();
    });
    settle(vcx);
}

#[test]
fn the_rows_of_a_fix_keep_the_columns_of_the_board() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_health(&mut cx, panel());
    let request = FixRequest::Case { book: None };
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
    show_fix(&view, vcx, request, preview);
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

#[test]
fn the_review_of_found_details_keeps_the_sizes_of_the_board() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, missing_details());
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
    let (first, second) = (
        bounds(vcx, "details-field 1 description"),
        bounds(vcx, "details-field 1 ISBN"),
    );
    assert_eq!(
        f(second.top()) - f(first.bottom()),
        6.,
        "{first:?} {second:?}"
    );
    let isbn = bounds(vcx, "details-value 1 ISBN");
    assert!(
        f(isbn.size.width) < 200.,
        "{isbn:?} in {second:?}: a 13-digit ISBN is about 100 px wide"
    );
}

#[test]
fn a_tall_merge_sheet_reaches_the_bottom_of_the_window() {
    let mut cx = TestAppContext::single();
    let formats = [
        Format::Epub,
        Format::Mobi,
        Format::Pdf,
        Format::Oeb,
        Format::Cbz,
        Format::Cb7,
        Format::Cbt,
    ];
    let (_view, vcx) = open_merge(&mut cx, &formats.map(|format| (format, 2)));
    let sheet = bounds(vcx, "health-sheet-sheet");
    assert_eq!(f(sheet.top()), 52., "{sheet:?}");
    assert_eq!(f(sheet.bottom()), 800., "{sheet:?}");
}

#[test]
fn use_one_name_keeps_the_padding_of_the_board() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_health(&mut cx, panel());
    let request = FixRequest::OneName {
        book: BookId(1),
        keep: None,
    };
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
    show_fix(&view, vcx, request, preview);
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
    let (view, vcx) = open_with(&mut cx, fake);
    checks_of(&view, vcx, Check::MissingDetails);
    let toggle = bounds(vcx, "health-show-ignored");
    let last = bounds(vcx, "health-finding 2");
    assert!(f(toggle.top()) >= f(last.bottom()), "{toggle:?} {last:?}");
    assert!(vcx.debug_bounds("health-ignored-finding 3").is_none());

    click_on(vcx, "health-show-ignored");
    let ignored = bounds(vcx, "health-ignored-finding 3");
    assert!(f(ignored.top()) >= f(toggle.bottom()), "{ignored:?}");
    click_on(vcx, "health-show-again");
    assert_eq!(
        *shown_again.lock().unwrap(),
        vec![(BookId(3), Check::MissingDetails)]
    );
}

#[test]
fn not_duplicates_offers_undo_in_its_toast() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let undone = fake.undone_not_duplicates.clone();
    let (view, vcx) = open_health(&mut cx, fake);
    press_button(vcx, "Not duplicates");
    view.read_with(vcx, |v, _| {
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some("Marked as not duplicates.")
        );
    });
    click_on(vcx, "undo-not-duplicates");
    assert_eq!(*undone.lock().unwrap(), vec![vec![BookId(1), BookId(2)]]);
    view.read_with(vcx, |v, _| assert!(v.state.undos.is_empty()));
}

#[test]
fn a_failed_undo_of_not_duplicates_offers_undo_again_in_the_toast_of_the_error() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let undone = fake.undone_not_duplicates.clone();
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_health(&mut cx, fake);
    press_button(vcx, "Not duplicates");
    *saves_fail.lock().unwrap() = true;
    for tries in 1..=2 {
        click_on(vcx, "undo-not-duplicates");
        assert_eq!(undone.lock().unwrap().len(), tries);
        let said = "Readwyn could not save whether these books are duplicates. The disk is full.";
        assert_eq!(names_of_role(vcx, Role::Alert), [said]);
        assert!(
            vcx.debug_bounds("undo-not-duplicates").is_some(),
            "the error of try {tries} offers Undo"
        );
    }
    *saves_fail.lock().unwrap() = false;
    click_on(vcx, "undo-not-duplicates");
    assert_eq!(
        *undone.lock().unwrap(),
        vec![vec![BookId(1), BookId(2)]; 3],
        "each try is for the same books"
    );
    assert!(vcx.debug_bounds("undo-not-duplicates").is_none());
    assert!(view.read_with(vcx, |v, _| v.state.toast()).is_none());
}

fn toast(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> (Option<String>, bool) {
    let undo = ["undo-delete", "undo-not-duplicates"].map(|b| vcx.debug_bounds(b).is_some());
    let toast = view.read_with(vcx, |v, _| v.state.toast());
    (toast.map(|t| t.text), undo != [false, false])
}

fn says(text: &str) -> (Option<String>, bool) {
    (Some(text.into()), true)
}

const MARKED: &str = "Marked as not duplicates.";

#[test]
fn the_undo_of_not_duplicates_shows_again_after_the_error_of_another_call() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let undone = fake.undone_not_duplicates.clone();
    let (view, vcx) = open_health(&mut cx, fake);
    press_button(vcx, "Not duplicates");
    assert_eq!(toast(&view, vcx), says(MARKED));
    update(&view, vcx, |v, _, cx| {
        v.state.book.selected = Some(BookId(3));
        v.count_words(cx);
    });
    let (error, undo) = toast(&view, vcx);
    assert_ne!(error.as_deref(), Some(MARKED), "the other call failed");
    assert!(!undo, "the error is not of the mark");

    click_on(vcx, "toast-dismiss");
    assert_eq!(toast(&view, vcx), says(MARKED));
    click_on(vcx, "undo-not-duplicates");
    assert_eq!(*undone.lock().unwrap(), [[BookId(1), BookId(2)]]);
    assert_eq!(toast(&view, vcx), (None, false));
}

fn two_groups() -> Fake {
    let mut fake = panel();
    let health = fake.health.as_mut().expect("the counts");
    let mut second = health.duplicates[0].clone();
    second.books[1].row.id = BookId(3);
    health.duplicates.push(second);
    health.duplicate_count = 2;
    fake
}

const FIRST: [BookId; 2] = [BookId(1), BookId(2)];
const SECOND: [BookId; 2] = [BookId(1), BookId(3)];

#[test]
fn undo_after_two_marks_brings_back_only_the_newest() {
    let mut cx = TestAppContext::single();
    let fake = two_groups();
    let undone = fake.undone_not_duplicates.clone();
    let (view, vcx) = open_health(&mut cx, fake);
    for group in [0, 1] {
        update(&view, vcx, |v, _, cx| v.mark_not_duplicates(group, cx));
    }
    update(&view, vcx, |v, _, cx| v.undo_not_duplicates(cx));
    assert_eq!(*undone.lock().unwrap(), [SECOND]);
    assert_eq!(toast(&view, vcx), (None, false));
}

#[test]
fn a_failed_undo_of_not_duplicates_waits_under_the_toast_of_a_newer_mark() {
    let mut cx = TestAppContext::single();
    let fake = two_groups();
    let (undone, fails) = (fake.undone_not_duplicates.clone(), fake.saves_fail.clone());
    let (view, vcx) = open_health(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| v.undo_not_duplicates(cx));
    *fails.lock().unwrap() = false;
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(1, cx));
    assert_eq!(toast(&view, vcx), says(MARKED));
    update(&view, vcx, |v, _, cx| v.undo_not_duplicates(cx));
    assert_eq!(
        toast(&view, vcx),
        says("Readwyn could not save whether these books are duplicates. The disk is full.")
    );
    update(&view, vcx, |v, _, cx| v.undo_not_duplicates(cx));
    assert_eq!(*undone.lock().unwrap(), [FIRST, SECOND, FIRST]);
    assert_eq!(toast(&view, vcx), (None, false));
}

#[test]
fn a_failed_undo_of_a_highlight_and_the_undo_of_not_duplicates_both_work() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    fake.stored_highlights = true;
    {
        let mut details = fake.details.lock().unwrap();
        details[0].annotations = vec![highlight("a", "Rain")];
        details[0].row.highlights = 1;
    }
    let (details, fails) = (fake.details.clone(), fake.restore_fails.clone());
    let undone = fake.undone_not_duplicates.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, window, cx| {
        v.delete_annotation_in(0, window, cx)
    });
    *fails.lock().unwrap() = true;
    click_on(vcx, "undo-delete");
    *fails.lock().unwrap() = false;
    let offline = says("The highlight was not restored. The other computer is offline.");
    assert_eq!(toast(&view, vcx), offline);

    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    press_button(vcx, "Not duplicates");
    assert_eq!(toast(&view, vcx), says(MARKED));
    click_on(vcx, "undo-not-duplicates");
    assert_eq!(*undone.lock().unwrap(), [[BookId(1), BookId(2)]]);
    assert_eq!(toast(&view, vcx), offline);
    click_on(vcx, "undo-delete");
    assert_eq!(details.lock().unwrap()[0].annotations.len(), 1);
    assert_eq!(toast(&view, vcx), (None, false));
}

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

#[test]
fn a_double_click_on_combine_merges_once() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let (merges, fails) = (fake.health_merges.clone(), fake.saves_fail.clone());
    let (view, vcx) = open_health(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.open_duplicate_merge(0, cx));
    *fails.lock().unwrap() = true;
    let double_click = |vcx: &mut VisualTestContext| {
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

fn show_fix_of_case(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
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
    show_fix(view, vcx, FixRequest::Case { book: None }, preview);
}

#[test]
fn a_double_click_on_save_of_a_fix_saves_once() {
    let mut cx = TestAppContext::single();
    let fake = panel();
    let (fixes, fails) = (fake.health_fixes.clone(), fake.saves_fail.clone());
    let (view, vcx) = open_health(&mut cx, fake);
    show_fix_of_case(&view, vcx);
    *fails.lock().unwrap() = true;
    let double_click = |vcx: &mut VisualTestContext| {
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

#[test]
fn a_fix_of_names_does_not_hide_the_failure_of_not_duplicates() {
    let mut cx = TestAppContext::single();
    let fake = two_groups();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_health(&mut cx, fake);
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| v.mark_not_duplicates(0, cx));
    let of_mark =
        "Readwyn could not save whether these books are duplicates. The disk is full.".to_owned();
    assert_eq!(toast(&view, vcx), (Some(of_mark.clone()), false));
    show_fix_of_case(&view, vcx);
    update(&view, vcx, |v, _, cx| v.apply_fix(cx));
    let both = format!("{of_mark} The details were not saved. The disk is full.");
    assert_eq!(toast(&view, vcx), (Some(both), false));
    *fails.lock().unwrap() = false;
    update(&view, vcx, |v, _, cx| v.apply_fix(cx));
    update(&view, vcx, |v, _, cx| v.dismiss_message(cx));
    assert_eq!(toast(&view, vcx), (Some(of_mark), false));
}

fn assert_under(vcx: &mut VisualTestContext, above: &'static str, under: &'static str) {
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

const FACTS_LEAST: f32 = 78. + 8. + 70.;

fn set_copies(v: &mut LibraryWindow, copies: u64) {
    let group = &mut v.state.health.health.as_mut().unwrap().duplicates[0];
    let book = group.books[0].clone();
    group.books = (0..copies)
        .map(|n| {
            let mut book = book.clone();
            book.row.id = BookId(n + 1);
            book
        })
        .collect();
}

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
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_health(&mut cx, panel());
    for copies in [3, 4, 5, 6] {
        update(&view, vcx, |v, _, cx| {
            set_copies(v, copies);
            cx.notify();
        });
        let group = bounds(vcx, "health-group 0");
        for name in &FACTS[..copies as usize] {
            let facts = bounds(vcx, name);
            assert!(
                f(facts.size.width) >= FACTS_LEAST,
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
    }
}

#[test]
fn each_copy_in_the_merge_sheet_of_a_large_group_has_room_for_its_facts() {
    const KEEPS: [&str; 6] = [
        "merge-keep 0",
        "merge-keep 1",
        "merge-keep 2",
        "merge-keep 3",
        "merge-keep 4",
        "merge-keep 5",
    ];
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_health(&mut cx, panel());
    for copies in [3, 4, 5, 6] {
        update(&view, vcx, |v, _, cx| {
            v.state.health.sheet = None;
            set_copies(v, copies);
            v.open_duplicate_merge(0, cx);
        });
        let sheet = bounds(vcx, "health-sheet-sheet");
        for (above, under) in KEEPS.iter().zip(&KEEPS[2..copies as usize]) {
            assert_under(vcx, above, under);
        }
        for name in &KEEPS[..copies as usize] {
            let card = bounds(vcx, name);
            assert!(
                f(card.size.width) >= 28. + 60. + 14. + FACTS_LEAST,
                "{copies} copies, {name}: {card:?}"
            );
            assert!(
                card.left() >= sheet.left() && card.right() <= sheet.right(),
                "{copies} copies, {name}: {card:?} in {sheet:?}"
            );
        }
    }
}

#[test]
fn two_quick_clicks_on_fields_that_count_keep_both_choices() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    if let Some(health) = fake.health.as_mut() {
        health.fields = vec![DetailField::Cover];
    }
    let saved = fake.health_fields.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    update(&view, vcx, |v, _, cx| {
        v.toggle_health_field(DetailField::Publisher, cx);
        v.toggle_health_field(DetailField::Published, cx);
    });
    settle(vcx);
    assert_eq!(
        saved.lock().unwrap().last(),
        Some(&vec![
            DetailField::Cover,
            DetailField::Publisher,
            DetailField::Published
        ])
    );
}

#[test]
fn a_read_of_the_files_that_fails_starts_again_at_the_next_opening() {
    let mut cx = TestAppContext::single();
    let mut fake = panel();
    if let Some(health) = fake.health.as_mut() {
        health.unchecked = 66;
    }
    let (checks, fails) = (fake.file_checks.clone(), fake.saves_fail.clone());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    assert_eq!(*checks.lock().unwrap(), 1);
    view.read_with(vcx, |v, _| {
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some("The files of the books were not checked. The disk is full.")
        );
        assert_eq!(
            v.state.files_note().as_deref(),
            Some("66 files are not read yet. The checks leave them out.")
        );
    });
    *fails.lock().unwrap() = false;
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    settle(vcx);
    assert_eq!(*checks.lock().unwrap(), 2);
}
