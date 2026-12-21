//! The plan of a book compares the highlights of both sides in linear time: a device book
//! with very many highlights does not stall the sync (`docs/security.md`, "A lookup in a
//! list of the data uses a map or an index").

use std::time::Duration;

use super::*;

/// The highlights of the book, on the device and (after an earlier sync) in the library.
const HIGHLIGHTS: usize = 150_000;

fn highlight(i: usize) -> Highlight {
    Highlight {
        // The form of a Kobo `BookmarkID`: a UUID.
        id: format!("00000000-0000-4000-8000-{i:012}"),
        note: None,
        color: None,
        modified: None,
        text: None,
    }
}

fn coloured(id: String) -> Highlight {
    Highlight {
        id,
        note: None,
        color: Some(HighlightColor::Yellow),
        modified: Some(Timestamp(1_000)),
        text: None,
    }
}

fn side(highlights: Vec<Highlight>) -> Side {
    Side {
        highlights,
        ..Side::default()
    }
}

#[test]
fn the_plan_of_a_book_with_many_highlights_ends_in_time() {
    // The same highlights on both sides; the device lists them in another order.
    let device = Side {
        highlights: (0..HIGHLIGHTS).rev().map(highlight).collect(),
        ..Side::default()
    };
    let library = Side {
        highlights: (0..HIGHLIGHTS).map(highlight).collect(),
        ..Side::default()
    };

    // The CPU time (`ryn_test_rules::cpu`): the work took 0.45 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    let changes = ryn_test_rules::cpu::within(
        Duration::from_secs(5),
        &format!("the plan of a book with {HIGHLIGHTS} highlights on each side"),
        // "Device → Readwyn": the device is the source.
        move || plan_book(&device, &library).len(),
    );
    assert_eq!(changes, 0, "both sides have the same highlights");
}

#[test]
fn many_highlights_on_each_side_cost_a_look_up_each() {
    // 150,000 highlights on each side, half of them on both: a walk of one side for each
    // highlight of the other takes some 10^10 comparisons.
    let source = side((0..150_000).map(|i| coloured(format!("s{i}"))).collect());
    let target = side(
        (75_000..225_000)
            .map(|i| coloured(format!("s{i}")))
            .collect(),
    );
    // The CPU time (`ryn_test_rules::cpu`): the work took 0.55 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    let changes = ryn_test_rules::cpu::within(
        Duration::from_secs(6),
        "a plan of 150,000 highlights on each side",
        move || plan_book(&source, &target),
    );
    let added = changes
        .iter()
        .filter(|c| matches!(c, Change::Add { .. }))
        .count();
    let only = changes
        .iter()
        .filter(|c| matches!(c, Change::OnlyOnTarget { .. }))
        .count();
    assert_eq!((added, only, changes.len()), (75_000, 75_000, 150_000));
}

#[test]
fn the_first_highlight_of_an_id_on_the_target_counts() {
    let mut second = coloured("a".into());
    second.note = Some("other".into());
    let source = side(vec![coloured("a".into())]);
    let target = side(vec![coloured("a".into()), second]);
    assert_eq!(plan_book(&source, &target), []);
}
