use super::end_of_book_rule_tests::{COLUMN, ONE, Reading, Shape, TWO};
use super::jump_before_a_frame_tests::at;
use super::*;
use crate::reader::continuous::{CursorAt, Reach};
use crate::reader::layout::Page;

type Caret = Option<(u32, u32)>;
type Step = (&'static str, fn(&mut Reading));

fn scroll(reading: &mut Reading, dy: f32, moves_caret: bool) {
    if reading.model.scrolls() {
        reading.model.scroll_by_with(dy, moves_caret);
        reading.frame();
    }
}

fn turn(reading: &mut Reading, direction: Direction, moves_caret: bool) {
    let model = &mut reading.model;
    if let Some(to) = model
        .turn_destination(direction, None)
        .filter(|_| !model.scrolls())
    {
        model.begin_turn_with(to, direction, Instant::now(), moves_caret);
        model.finish_turn();
        reading.frame();
    }
}

/// VoiceOver reads a line that shows, and it puts no caret.
fn hear(reading: &mut Reading) {
    let model = &mut reading.model;
    model.pin_caret();
    let (chapter, offset) = model.reading_place();
    let after = model.caret_after_reach(chapter, offset, false);
    model.put_back_caret(after);
    reading.frame();
}

const SCROLL: Step = ("a scroll", |r| scroll(r, 1500.0, true));
const SCROLL_BACK: Step = ("a scroll back", |r| scroll(r, -900.0, true));
const ARROW_SCROLL: Step = ("a scroll with an arrow key", |r| scroll(r, 1500.0, false));
const ARROW: Step = ("a turn with an arrow key", |r| {
    turn(r, Direction::Forward, false)
});
const ARROW_BACK: Step = ("a turn back with an arrow key", |r| {
    turn(r, Direction::Backward, false)
});
const HEAR: Step = ("a reading of VoiceOver", hear);
const LARGER: Step = ("a larger text", |r| {
    let shape = shown(&r.model);
    r.use_shape((shape, 6));
});
const TO_COLUMN: Step = ("the view Scroll", |r| r.use_shape(COLUMN));

fn shown(model: &ReaderModel) -> usize {
    if model.scrolls() {
        0
    } else {
        model.pages.pages_per_spread()
    }
}

const READ_ON: Step = ("VoiceOver reads on", |r| {
    let model = &mut r.model;
    let (chapter, offset) = model.reading_place();
    let after = model.caret_after_reach(chapter, offset, false);
    assert!(model.scroll_by(1500.0));
    model.put_back_caret(after);
    r.frame();
});
const A_LITTLE_BACK: Step = ("a small scroll back", |r| scroll(r, -600.0, true));
const TO_PAGES: Step = ("the pages", |r| r.use_shape(ONE));
const LOOK_BACK: Step = ("a look with the caret of the screen reader", |r| {
    r.look((0, 30));
    r.model.place.a11y_caret = Some((0, 30));
    r.frame();
});
/// The place of the reading shows again, but not at the top.
const END_LOOK: Step = ("a scroll that ends the look", |r| {
    scroll(r, 900.0, true);
    assert_eq!(r.model.place.back_to, None);
    r.frame();
});
const TO_END: Step = ("a scroll to the end", |r| scroll(r, 20_000.0, true));
const NEAR_END: Step = ("a scroll to the last but one screen", |r| {
    scroll(r, 20_000.0, true);
    scroll(r, -300.0, true);
});
const SMALLER_WINDOW: Step = ("a smaller window", |r| r.resize(6));
const LARGER_WINDOW: Step = ("a larger window", |r| r.resize(20));

/// The place that a reading from `from` would store in place of the one that shows.
fn goes_away(model: &ReaderModel, from: Caret) -> Caret {
    let here = model.place.spread.chapter;
    let (chapter, offset) = from.filter(|(of, _)| *of == here)?;
    let shown = shown_ranges(model);
    let reach = model.reach(chapter, offset, &shown, ReadBy::ScreenReader);
    (reach != Reach::Shown).then_some((chapter, offset))
}

fn shown_ranges(model: &ReaderModel) -> Vec<(u32, std::ops::Range<u32>)> {
    let here = model.place.spread.chapter;
    if model.scrolls() {
        let height = model.pages.geometry.expect("a size").view_height;
        model.column().lines_in_view(model.column_place(), height)
    } else {
        let pages = model.spread_layout_pages();
        let range = |page: &Page| (here, page.start..page.end);
        pages.iter().map(|(_, page)| range(page)).collect()
    }
}

/// A reading from an old caret would show and store the old place.
#[test]
fn a_reading_from_the_caret_stays_on_what_shows_after_a_move_or_a_layout() {
    let user = Some((0, 77));
    let cases: [(Shape, Caret, &[Step]); 11] = [
        (COLUMN, user, &[SCROLL]),
        (COLUMN, user, &[SCROLL_BACK]),
        (COLUMN, user, &[SCROLL, SCROLL, SCROLL_BACK]),
        (COLUMN, user, &[SCROLL, A_LITTLE_BACK, LARGER]),
        (COLUMN, user, &[READ_ON, TO_PAGES]),
        (COLUMN, user, &[ARROW_SCROLL, SCROLL, LARGER]),
        (COLUMN, user, &[LOOK_BACK, END_LOOK]),
        (COLUMN, user, &[TO_END, SMALLER_WINDOW]),
        (
            COLUMN,
            user,
            &[NEAR_END, ARROW_SCROLL, LARGER_WINDOW, TO_PAGES],
        ),
        (ONE, None, &[HEAR, LARGER]),
        (ONE, None, &[HEAR, TO_COLUMN]),
    ];
    for (shape, caret, steps) in cases {
        let reading = after(shape, caret, steps);
        let caret = reading.model.place.a11y_caret;
        let names: Vec<_> = steps.iter().map(|(name, _)| name).collect();
        assert_eq!(
            goes_away(&reading.model, caret),
            None,
            "{shape:?}, {names:?}"
        );
    }
}

fn after(shape: Shape, caret: Caret, steps: &[Step]) -> Reading {
    let mut reading = Reading::open(&[200, 200], at("c0.xhtml", 77), shape);
    reading.model.place.a11y_caret = caret;
    reading.frame();
    for (_, act) in steps {
        act(&mut reading);
    }
    reading
}

/// The line starts at 75: a reading from there stores a place before the one of the reading.
#[test]
fn a_caret_of_the_reader_is_not_before_the_place_on_its_line() {
    let reading = after(ONE, None, &[HEAR, TO_COLUMN]);
    let first = reading.model.first_line_in_view();
    assert_eq!(first, Some((0, 75)));
    assert_eq!(reading.model.place.a11y_caret, Some((0, 77)));
}

/// The caret stays behind, and the document names what shows.
#[test]
fn orca_reads_on_from_what_shows_after_an_arrow_key() {
    let caret = Some((0, 77));
    let cases: [(Shape, &[Step]); 4] = [
        (COLUMN, &[ARROW_SCROLL, ARROW_SCROLL]),
        (ONE, &[ARROW]),
        (TWO, &[ARROW, ARROW]),
        (ONE, &[ARROW_BACK]),
    ];
    for (shape, steps) in cases {
        let Reading { model, .. } = after(shape, caret, steps);
        let what = format!("{shape:?}, {} moves", steps.len());
        assert_eq!(model.place.a11y_caret, caret, "{what}");
        assert!(
            goes_away(&model, caret).is_some(),
            "{what}: the caret is old"
        );
        let from = model.reads_on_from();
        assert!(from.is_some(), "{what}");
        assert_eq!(goes_away(&model, from), None, "{what}");
    }
}

/// Orca says one character for a caret move after → and ←.
#[test]
fn a_scroll_with_an_arrow_key_moves_no_caret_in_the_chapter() {
    for caret in [None, Some((0, 7))] {
        let mut reading = Reading::open(&[400, 200], at("c0.xhtml", 5), COLUMN);
        reading.model.place.a11y_caret = caret;
        reading.frame();
        let first = reading.model.first_line_in_view();
        for scroll in 1..4 {
            ARROW_SCROLL.1(&mut reading);
            let kept = reading.model.place.a11y_caret;
            assert_eq!(kept, caret.or(first), "scroll {scroll} from {caret:?}");
            assert_eq!(reading.model.place.spread.chapter, 0);
        }
    }
}

/// VoiceOver ends its reading when the caret moves.
#[test]
fn a_scroll_of_the_reading_moves_no_caret() {
    let mut reading = Reading::open(&[400, 200], at("c0.xhtml", 77), COLUMN);
    let model = &mut reading.model;
    model.pin_caret();
    let caret = model.caret_after_reach(0, 177, false);
    assert_eq!(caret, Some((0, 77)));
    assert!(model.scroll_by(1500.0));
    model.put_back_caret(caret);
    reading.frame();
    assert_eq!(reading.model.place.a11y_caret, caret);
}

fn goes_to(model: &ReaderModel) -> Option<(u32, CursorAt)> {
    model.cursor_goes_to(&shown_ranges(model))
}

fn line_of(to: Option<(u32, CursorAt)>) -> Caret {
    to.and_then(|(chapter, at)| match at {
        CursorAt::Line(offset) => Some((chapter, offset)),
        CursorAt::Blank(_) | CursorAt::Picture(_) => None,
    })
}

fn reach_cursor(model: &mut ReaderModel, line: Caret) {
    let (chapter, offset) = line.expect("a line");
    model.reach_cursor(chapter, CursorAt::Line(offset));
}

const TURN: Step = ("a turn", |r| turn(r, Direction::Forward, true));
const TURN_BACK: Step = ("a turn back", |r| turn(r, Direction::Backward, true));

/// VoiceOver starts a new reading at its own cursor, which does not follow a move of the user.
#[test]
fn the_cursor_of_voiceover_goes_to_what_shows_after_a_move_of_the_user() {
    let cases: [(Shape, &[Step]); 6] = [
        (ONE, &[TURN]),
        (TWO, &[TURN, TURN]),
        (ONE, &[TURN_BACK]),
        (ONE, &[TURN, TURN, TURN_BACK]),
        (COLUMN, &[SCROLL]),
        (COLUMN, &[SCROLL_BACK]),
    ];
    for (shape, steps) in cases {
        let mut reading = after(shape, None, &[]);
        let read = Some(reading.model.reading_place());
        reach_cursor(&mut reading.model, read);
        let what = format!("{shape:?}, {:?}", steps.last().map(|(name, _)| name));
        assert_eq!(line_of(goes_to(&reading.model)), read, "{what}: before");
        for (_, act) in steps {
            act(&mut reading);
        }
        assert!(goes_away(&reading.model, read).is_some());
        let to = line_of(goes_to(&reading.model));
        assert!(to.is_some(), "{what}");
        assert_eq!(goes_away(&reading.model, to), None, "{what}");
        reach_cursor(&mut reading.model, to);
        assert_eq!(line_of(goes_to(&reading.model)), to, "{what}: it came");
    }
}

/// With its cursor on the document, VoiceOver starts at the first line of the chapter.
#[test]
fn the_cursor_of_voiceover_goes_to_the_place_of_a_new_document() {
    for shape in [ONE, TWO, COLUMN] {
        let model = &after(shape, None, &[]).model;
        let to = line_of(goes_to(model));
        assert!(to.is_some_and(|(_, line)| line > 0), "{shape:?}: {to:?}");
        assert_eq!(goes_away(model, to), None, "{shape:?}");

        let mut reading = Reading::open(&[200, 200], at("c1.xhtml", 0), shape);
        reading.frame();
        assert_eq!(goes_to(&reading.model), None, "{shape:?}: the first line");
        reach_cursor(&mut reading.model, Some((1, 3)));
        turn(&mut reading, Direction::Backward, true);
        scroll(&mut reading, -900.0, true);
        reading.model.leave_cursor_of_other_chapter();
        let to = line_of(goes_to(&reading.model));
        assert!(
            to.is_some_and(|(of, line)| of == 0 && line > 0),
            "{shape:?}: {to:?}"
        );
    }
}

/// VoiceOver forgot the line with the document of the chapter.
#[test]
fn a_chapter_that_the_user_opens_again_starts_at_what_shows() {
    let mut reading = after(ONE, None, &[]);
    let start = line_of(goes_to(&reading.model));
    let (chapter, line) = start.expect("a line");
    reach_cursor(&mut reading.model, Some((chapter, line + 5)));
    let show = |reading: &mut Reading, chapter: u32| {
        reading.model.place.spread.chapter = chapter;
        reading.model.leave_cursor_of_other_chapter();
    };
    show(&mut reading, 1);
    show(&mut reading, chapter);
    assert_eq!(line_of(goes_to(&reading.model)), start);
}

#[test]
fn the_cursor_of_voiceover_waits_for_the_end_of_a_move_and_of_the_voice() {
    let mut reading = after(ONE, None, &[]);
    let model = &mut reading.model;
    assert!(goes_to(model).is_some());
    model.listen.state.status = ryn_api::ListenStatus::Playing;
    assert_eq!(goes_to(model), None, "the voice of the reader");
    model.listen.state.status = ryn_api::ListenStatus::Off;
    let to = model.turn_destination(Direction::Forward, None);
    let to = to.expect("a next page");
    model.begin_turn_with(to, Direction::Forward, Instant::now(), true);
    assert_eq!(goes_to(model), None, "a turn");
    model.finish_turn();
    assert!(goes_to(model).is_some());
    for shape in [ONE, COLUMN] {
        let mut reading = after(shape, None, &[]);
        reading.model.go_to(0, 5);
        assert!(reading.model.place.target().is_some());
        assert_eq!(goes_to(&reading.model), None, "{shape:?}: before its frame");
    }
}
