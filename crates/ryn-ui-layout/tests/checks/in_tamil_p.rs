use crate::common::*;
use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext};
use ryn_api::health::*;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::health::HealthTab;
use ryn_view::state::{Layout, Screen};

fn tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
}

fn named(vcx: &mut VisualTestContext, name: String) -> Bounds<Pixels> {
    let selector: &'static str = Box::leak(name.into_boxed_str());
    vcx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("no element `{selector}` was drawn"))
}

fn missing_details(shown: u64, ignored: u64) -> Fake {
    let finding = |id: u64| Finding {
        row: row(id, "Middlemarch", &["George Eliot"]),
        detail: "No description, ISBN".into(),
    };
    let mut fake = Fake::new(
        (1..=shown + ignored)
            .map(|id| detail(row(id, "Middlemarch", &["George Eliot"])))
            .collect(),
    );
    fake.health = Some(LibraryHealth {
        duplicates: Vec::new(),
        duplicate_count: 0,
        checks: Check::ALL
            .iter()
            .map(|check| CheckCount {
                check: *check,
                count: if *check == Check::MissingDetails {
                    shown as u32
                } else {
                    u32::from(*check == Check::AuthorSpellings)
                },
                ignored: if *check == Check::MissingDetails {
                    ignored as u32
                } else {
                    0
                },
            })
            .collect(),
        fields: DetailField::DEFAULT.to_vec(),
        unchecked: 0,
    });
    fake.findings = vec![Findings {
        check: Check::MissingDetails,
        findings: (1..=shown).map(finding).collect(),
        total: shown as u32,
        ignored: ignored as u32,
        settled: 0,
        ignored_findings: (shown + 1..=shown + ignored).map(finding).collect(),
    }];
    fake
}

fn checks(cx: &mut TestAppContext, fake: Fake) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    tamil();
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Health, cx);
        v.set_health_tab(HealthTab::Checks, cx);
        v.select_check(Check::MissingDetails, cx);
    });
    (view, vcx)
}

#[test]
fn a_check_of_clean_up_grows_with_its_label() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = checks(&mut cx, missing_details(1, 0));
    update(&view, vcx, |v, _, cx| {
        v.select_check(Check::AuthorSpellings, cx)
    });
    let row = bounds(vcx, "health-check author-spellings");
    let label = bounds(vcx, "health-check-label author-spellings");
    assert!(
        f(label.size.height) >= 2. * 18.,
        "the label wraps here: {label:?}"
    );
    assert!(
        f(label.top()) - f(row.top()) >= 6. - 0.5
            && f(row.bottom()) - f(label.bottom()) >= 6. - 0.5,
        "{label:?} keeps 6 px of padding in {row:?}"
    );
    let next = bounds(vcx, "health-check case");
    assert!(
        f(row.bottom()) <= f(next.top()) + 0.5 || f(row.top()) >= f(next.bottom()) - 0.5,
        "{row:?} overlaps {next:?}"
    );
}

#[test]
fn the_first_ignored_finding_scrolls_into_view() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = checks(&mut cx, missing_details(8, 2));
    update(&view, vcx, |v, _, cx| v.toggle_ignored_findings(cx));
    let findings = bounds(vcx, "health-findings");
    let first = named(vcx, "health-ignored-finding 9".to_owned());
    assert!(
        f(first.bottom()) > f(findings.bottom()),
        "the test needs the finding under the end: {first:?} {findings:?}"
    );
    assert!(update(&view, vcx, |v, _, _| v.reveal_ignored_findings()));
    settle(vcx);
    let first = named(vcx, "health-ignored-finding 9".to_owned());
    assert!(
        f(first.bottom()) <= f(findings.bottom()) + 0.5 && f(first.top()) >= f(findings.top()),
        "{first:?} shows in {findings:?}"
    );
    assert!(!update(&view, vcx, |v, _, _| v.reveal_ignored_findings()));
}

#[test]
fn an_ignored_finding_that_shows_keeps_the_scroll() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = checks(&mut cx, missing_details(1, 2));
    update(&view, vcx, |v, _, cx| v.toggle_ignored_findings(cx));
    let before = named(vcx, "health-ignored-finding 2".to_owned());
    assert!(!update(&view, vcx, |v, _, _| v.reveal_ignored_findings()));
    assert_eq!(named(vcx, "health-ignored-finding 2".to_owned()), before);
}

fn dated_list(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    tamil();
    use ReadingStatus::*;
    let books = [
        ("Middlemarch", "George Eliot", CurrentlyReading),
        (
            "Tomorrow, and Tomorrow, and Tomorrow",
            "Gabrielle Zevin",
            CurrentlyReading,
        ),
        ("Piranesi", "Susanna Clarke", Read),
        ("Persuasion", "Jane Austen", NextUp),
        ("Walden", "Henry David Thoreau", ToRead),
        ("Frankenstein", "Mary Shelley", DidNotFinish),
    ];
    let details = books
        .iter()
        .enumerate()
        .map(|(i, (title, author, status))| {
            let mut r = row(i as u64 + 1, title, &[author]);
            r.status = Some(*status);
            r.last_read = Some(Timestamp::parse_rfc3339("2025-07-19T10:00:00Z").unwrap());
            r.date_added = Timestamp::parse_rfc3339("2019-03-12T10:00:00Z").unwrap();
            detail(r)
        })
        .collect();
    let mut fake = Fake::new(details);
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1), BookId(3)],
        ..Default::default()
    });
    let (view, vcx) = open_library_with_kobo(cx, fake);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    (view, vcx)
}

#[test]
fn a_date_of_the_list_keeps_one_line() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = dated_list(&mut cx);
    let head = bounds(vcx, "list-head");
    for id in 1..=6 {
        for column in ["list-last-read", "list-added"] {
            let date = named(vcx, format!("{column} {id}"));
            assert!(
                f(date.size.height) <= 20. + 0.5,
                "{column} {id} takes one line: {date:?}"
            );
            assert!(
                f(date.right()) <= f(head.right()) + 0.5,
                "{column} {id} stays in the list: {date:?} {head:?}"
            );
        }
    }
}

fn series_library() -> Fake {
    let rows: Vec<BookRow> = (0..5)
        .map(|i| {
            let mut book = row(10 + i, &format!("Book {i}"), &["Anthony Trollope"]);
            book.series = Some(SeriesRef {
                name: "Chronicles of Barsetshire".into(),
                index: i as f64 + 1.,
            });
            book
        })
        .collect();
    let mut head = rows[0].clone();
    head.series_group = Some(Box::new(SeriesGroup {
        name: "Chronicles of Barsetshire".into(),
        rows,
        size: Some(6),
        read: Some(2),
    }));
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.rows.push(head);
    fake
}

#[test]
fn the_line_of_a_series_tile_takes_a_second_line() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(
        &mut cx,
        series_library(),
        Appearance::default(),
        1280.,
        800.,
    );
    let tile = bounds(vcx, "series-tile 10");
    let line = bounds(vcx, "series-line 10");
    assert!(
        (f(line.size.height) - 2. * 16.).abs() < 0.5,
        "two lines of 16 px: {line:?}"
    );
    assert!(
        f(line.right()) <= f(tile.right()) + 0.5,
        "{line:?} {tile:?}"
    );
}
