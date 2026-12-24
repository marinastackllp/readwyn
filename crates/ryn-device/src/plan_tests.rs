use super::*;

fn h(id: &str, note: Option<&str>, color: HighlightColor, modified: i64) -> Highlight {
    Highlight {
        id: id.into(),
        note: note.map(str::to_owned),
        color: Some(color),
        modified: Some(Timestamp(modified)),
        text: None,
    }
}

fn side(highlights: Vec<Highlight>) -> Side {
    Side {
        highlights,
        ..Side::default()
    }
}

use HighlightColor::{Blue, Pink, Yellow};

#[test]
fn a_highlight_that_the_target_lacks_is_added() {
    let source = side(vec![h("a", None, Yellow, 1), h("b", Some("n"), Pink, 1)]);
    let target = side(vec![h("a", None, Yellow, 1)]);
    assert_eq!(
        plan_book(&source, &target),
        [Change::Add { id: "b".into() }]
    );
}

#[test]
fn the_same_note_and_colour_is_no_change() {
    let source = side(vec![h("a", Some("n"), Blue, 1), h("b", None, Yellow, 1)]);
    let target = side(vec![
        h("a", Some("n"), Blue, 9),
        h("b", Some("  "), Yellow, 1),
    ]);
    assert_eq!(plan_book(&source, &target), []);
}

#[test]
fn another_note_or_colour_takes_the_source_version() {
    let source = side(vec![h("a", Some("new"), Blue, 5), h("b", None, Pink, 5)]);
    let target = side(vec![h("a", Some("old"), Blue, 1), h("b", None, Yellow, 1)]);
    assert_eq!(
        plan_book(&source, &target),
        [
            Change::Update {
                id: "a".into(),
                target_newer: false
            },
            Change::Update {
                id: "b".into(),
                target_newer: false
            }
        ]
    );
    let mut unknown = h("b", None, Yellow, 5);
    unknown.color = None;
    assert_eq!(
        plan_book(&side(vec![unknown]), &side(vec![h("b", None, Pink, 1)])),
        []
    );
}

#[test]
fn a_target_that_keeps_no_colour_gets_no_colour_change() {
    let mut colourless = h("a", Some("n"), Yellow, 5);
    colourless.color = None;
    let source = side(vec![h("a", Some("n"), Blue, 5)]);
    assert_eq!(plan_book(&source, &side(vec![colourless])), []);
}

#[test]
fn another_modification_time_alone_takes_the_source_date() {
    let source = side(vec![
        h("a", Some("n"), Blue, 5_000),
        h("b", None, Pink, 5_000),
    ]);
    let target = side(vec![
        h("a", Some("n"), Blue, 9_000),
        h("b", None, Yellow, 9_000),
    ]);
    assert_eq!(
        plan_book(&source, &target),
        [
            Change::Date { id: "a".into() },
            Change::Update {
                id: "b".into(),
                target_newer: true
            }
        ]
    );
    let mut undated = h("a", Some("n"), Blue, 0);
    undated.modified = None;
    let target = side(vec![h("a", Some("n"), Blue, 9_000)]);
    assert_eq!(plan_book(&side(vec![undated]), &target), []);
}

#[test]
fn a_later_version_on_the_target_is_a_hint_and_the_direction_decides() {
    let source = side(vec![h("a", Some("source"), Yellow, 1)]);
    let target = side(vec![h("a", Some("target"), Yellow, 9)]);
    assert_eq!(
        plan_book(&source, &target),
        [Change::Update {
            id: "a".into(),
            target_newer: true
        }]
    );
}

#[test]
fn a_highlight_only_on_the_target_is_kept_when_merging_and_deleted_when_replacing() {
    let source = side(vec![h("a", None, Yellow, 1)]);
    let target = side(vec![h("a", None, Yellow, 1), h("z", Some("mine"), Pink, 1)]);
    let plan = plan_book(&source, &target);
    assert_eq!(plan, [Change::OnlyOnTarget { id: "z".into() }]);
    assert!(!plan[0].applies(true));
    assert!(plan[0].applies(false));
    assert!(Change::Add { id: "a".into() }.applies(true));
}

#[test]
fn a_source_whose_highlights_did_not_read_deletes_none_on_the_target() {
    let mut source = side(Vec::new());
    source.unread_highlights = true;
    let target = side(vec![h("z", Some("mine"), Pink, 1)]);
    assert_eq!(plan_book(&source, &target), []);
    source.highlights = vec![h("a", None, Yellow, 1)];
    assert_eq!(
        plan_book(&source, &target),
        [Change::Add { id: "a".into() }]
    );
}

fn reading(state: ReadState, percent: u8, at: i64, stars: u8, spent: u64) -> Reading {
    Reading {
        state: Some(state),
        progress: Some(Progress {
            percent,
            last_read: Some(Timestamp(at)),
        }),
        rating: Some(stars),
        time_spent_seconds: Some(spent),
    }
}

#[test]
fn reading_values_take_the_source_value_and_progress_can_move_back() {
    let source = Side {
        highlights: vec![],
        unread_highlights: false,
        reading: reading(ReadState::Reading, 20, 1_000, 4, 600),
    };
    let target = Side {
        highlights: vec![],
        unread_highlights: false,
        reading: reading(ReadState::Finished, 100, 9_000, 2, 900),
    };
    assert_eq!(
        plan_book(&source, &target),
        [
            Change::Status {
                from: Some(ReadState::Finished),
                to: ReadState::Reading
            },
            Change::Progress {
                from: target.reading.progress,
                to: source.reading.progress.unwrap()
            },
            Change::Rating {
                from: Some(2),
                to: 4
            },
            Change::TimeSpent {
                from: Some(900),
                to: 600
            },
        ]
    );
    let same = Side {
        highlights: vec![],
        unread_highlights: false,
        reading: reading(ReadState::Reading, 20, 1_400, 4, 600),
    };
    assert_eq!(plan_book(&source, &same), []);
    let later = Side {
        highlights: vec![],
        unread_highlights: false,
        reading: reading(ReadState::Reading, 20, 5_000, 4, 600),
    };
    assert_eq!(plan_book(&source, &later).len(), 1);
}

#[test]
fn a_value_that_the_source_lacks_changes_nothing() {
    let source = Side::default();
    let target = Side {
        highlights: vec![],
        unread_highlights: false,
        reading: reading(ReadState::Finished, 100, 9_000, 2, 900),
    };
    assert_eq!(plan_book(&source, &target), []);
    assert_eq!(plan_book(&target, &source).len(), 4);
}

#[test]
fn states_and_ratings_convert_between_the_library_and_the_device() {
    use ReadState::*;
    assert_eq!(ReadState::from_device(0), Unread);
    assert_eq!(ReadState::from_device(1), Reading);
    assert_eq!(ReadState::from_device(2), Finished);
    assert_eq!(Finished.to_device(), 2);
    assert_eq!(ReadState::from_library(None), None);
    for (status, state) in [
        (ReadingStatus::ToRead, Unread),
        (ReadingStatus::NextUp, Unread),
        (ReadingStatus::DidNotFinish, Unread),
        (ReadingStatus::CurrentlyReading, Reading),
        (ReadingStatus::Read, Finished),
    ] {
        assert_eq!(ReadState::from_library(Some(status)), Some(state));
    }
    assert_eq!(Unread.to_library(), ReadingStatus::ToRead);
    assert_eq!(Reading.to_library(), ReadingStatus::CurrentlyReading);
    assert_eq!(Finished.to_library(), ReadingStatus::Read);
    assert_eq!(stars(13), 4);
    assert_eq!(stars(14), 4);
    assert_eq!(stars(15), 4);
    assert_eq!(stars(16), 4);
    assert_eq!(stars(1), 1);
    assert_eq!(quarters(4), 16);
}

#[test]
fn other_words_under_the_same_id_take_the_source_version_if_both_sides_give_them() {
    let words = |text: &str| {
        let mut highlight = h("a", None, Yellow, 1);
        highlight.text = Some(text.into());
        highlight
    };
    let extended = side(vec![words(
        "I live for the dream that my children will be free.",
    )]);
    let stored = side(vec![words("I live for the dream")]);
    assert_eq!(
        plan_book(&extended, &stored),
        [Change::Update {
            id: "a".into(),
            target_newer: false
        }]
    );
    let spaced = side(vec![words("I live  for the\ndream")]);
    assert_eq!(plan_book(&spaced, &stored), []);
    let unknown = side(vec![h("a", None, Yellow, 1)]);
    assert_eq!(plan_book(&unknown, &stored), []);
}

#[test]
fn a_source_without_a_last_read_time_changes_only_another_percent() {
    let at = |percent, last_read: Option<i64>| {
        let mut side = side(Vec::new());
        side.reading.progress = Some(Progress {
            percent,
            last_read: last_read.map(Timestamp),
        });
        side
    };
    let target = at(100, Some(5_000));
    assert_eq!(plan_book(&at(100, None), &target), []);
    assert_eq!(plan_book(&at(100, Some(9_000)), &target).len(), 1);
    assert_eq!(plan_book(&at(100, Some(5_000)), &at(100, None)).len(), 1);
    assert_eq!(plan_book(&at(60, None), &target).len(), 1);
}
