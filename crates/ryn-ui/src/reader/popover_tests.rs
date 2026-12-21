use super::*;

fn line(x: f32, y: f32, width: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height: 30.0,
    }
}

const WINDOW: (f32, f32) = (1280.0, 800.0);

#[test]
fn a_highlight_popover_goes_under_the_highlight() {
    let (first, last) = (line(200.0, 300.0, 300.0), line(120.0, 330.0, 80.0));
    // 8 px under the last line, the first dot at the start of the highlight.
    assert_eq!(
        place(
            (first, last),
            (312.0, 38.0),
            WINDOW,
            None,
            Align::Start,
            false
        ),
        (194.0, 368.0)
    );
    // Near the footer it goes above the first line.
    let (first, last) = (line(200.0, 680.0, 300.0), line(120.0, 710.0, 80.0));
    assert_eq!(
        place(
            (first, last),
            (312.0, 38.0),
            WINDOW,
            None,
            Align::Start,
            false
        ),
        (194.0, 680.0 - 8.0 - 38.0)
    );
}

#[test]
fn the_selection_popover_goes_above_the_selection() {
    let (first, last) = (line(200.0, 300.0, 300.0), line(120.0, 330.0, 80.0));
    assert_eq!(
        place(
            (first, last),
            (280.0, 38.0),
            WINDOW,
            None,
            Align::Start,
            true
        ),
        (194.0, 254.0)
    );
    // Under the top bar it goes under the selection.
    let (first, last) = (line(200.0, 60.0, 300.0), line(120.0, 90.0, 80.0));
    assert_eq!(
        place(
            (first, last),
            (280.0, 38.0),
            WINDOW,
            None,
            Align::Start,
            true
        ),
        (194.0, 128.0)
    );
}

#[test]
fn a_popover_stays_in_the_window() {
    // At the right edge, 16 px from it.
    let at = line(1200.0, 300.0, 40.0);
    assert_eq!(
        place((at, at), (312.0, 38.0), WINDOW, None, Align::Start, false).0,
        1280.0 - 312.0 - 16.0
    );
    // A card taller than the room on both sides ends at the footer, under the top
    // bar.
    let at = line(200.0, 380.0, 40.0);
    let (_, top) = place((at, at), (312.0, 600.0), WINDOW, None, Align::Start, false);
    assert_eq!(top, (800.0 - FOOTER_HEIGHT - 600.0).max(TOOLBAR_HEIGHT));
}

#[test]
fn the_footnote_popover_ends_at_its_reference() {
    let at = line(900.0, 300.0, 10.0);
    assert_eq!(
        place((at, at), (340.0, 120.0), WINDOW, None, Align::End, false),
        (900.0 + 10.0 + 6.0 - 340.0, 338.0)
    );
}

/// A highlight that starts late in a line of the right page: the popover moves left and
/// ends at the text column, not past the page in the ground (`Reader.dc.html`).
#[test]
fn a_popover_stays_over_the_text_column_of_its_page() {
    let column = Some((692.0, 1156.0));
    let (first, last) = (line(922.0, 470.0, 234.0), line(692.0, 500.0, 350.0));
    let (left, _) = place(
        (first, last),
        (352.0, 86.0),
        WINDOW,
        column,
        Align::Start,
        false,
    );
    assert_eq!(left, 1156.0 + 6.0 - 352.0);
    // At the start of the column it keeps its place: the first dot under the letters.
    let at = line(692.0, 470.0, 200.0);
    let (left, _) = place((at, at), (352.0, 86.0), WINDOW, column, Align::Start, false);
    assert_eq!(left, 686.0);
    // A popover wider than the column covers the column from its start, and runs past
    // its end.
    let narrow = Some((692.0, 900.0));
    let (left, _) = place(
        (first, last),
        (352.0, 86.0),
        WINDOW,
        narrow,
        Align::Start,
        false,
    );
    assert_eq!(left, 686.0);
}

/// V9. The selection popover of a book outside a library holds a sentence in place of the
/// colours. In Tamil it is wider than the text column (500 px): it covers the column of
/// the selection and runs past its end, as little as it must. It moved over to the other
/// page, at the start of the selection near the end of a line.
#[test]
fn a_popover_wider_than_its_column_stays_at_its_text() {
    let column = Some((124.0, 588.0));
    let (first, last) = (line(560.0, 120.0, 28.0), line(124.0, 180.0, 246.0));
    let (left, _) = place(
        (first, last),
        (500.0, 38.0),
        WINDOW,
        column,
        Align::Start,
        true,
    );
    assert_eq!(left, 118.0);
    // On the right page, too: it covers the column and ends in the margin of the page.
    let column = Some((692.0, 1156.0));
    let (first, last) = (line(1100.0, 120.0, 56.0), line(692.0, 150.0, 200.0));
    let (left, _) = place(
        (first, last),
        (500.0, 38.0),
        WINDOW,
        column,
        Align::Start,
        true,
    );
    assert_eq!(left, 686.0);
    // A popover wider than the room of the window between the column and the window edge
    // keeps the window edge.
    let (left, _) = place(
        (first, last),
        (600.0, 38.0),
        WINDOW,
        column,
        Align::Start,
        true,
    );
    assert_eq!(left, 1280.0 - 16.0 - 600.0);
}

/// `Reader.dc.html`: the popover of a highlight is 8 px under the paragraph of the
/// highlight (`top: 100%; margin-top: 8px`), at the left edge of the text column
/// (`left: 0`), whatever the start of the highlight. In the Linux captures of 2026-12-02
/// it was under the last line of the highlight, at its indented start, and covered the
/// last two lines of the paragraph. The anchor of the last line is the last line of the
/// paragraph (`popover_anchor`).
#[test]
fn a_highlight_popover_starts_at_the_text_column() {
    let column = Some((692.0, 1156.0));
    let (first, last) = (line(715.0, 470.0, 400.0), line(692.0, 530.0, 120.0));
    assert_eq!(
        place(
            (first, last),
            (312.0, 38.0),
            WINDOW,
            column,
            Align::Column,
            false
        ),
        (692.0, 568.0)
    );
    // Without a column, at the start of the highlight.
    assert_eq!(
        place(
            (first, last),
            (312.0, 38.0),
            WINDOW,
            None,
            Align::Column,
            false
        )
        .0,
        709.0
    );
}

/// The selection toolbar is as wide as its parts: the padding of 5 px, the four dots of
/// 28 px, the rule, "Add note", Look up, Copy, Find, and Listen, 4 px apart. Before, the
/// toolbar placed itself with 310 px (342 px with Look up) and drew about 354 px, so it
/// ran 12 px past the text column (`ReaderSelect.dc.html`).
#[test]
fn the_selection_toolbar_is_as_wide_as_its_parts() {
    // 10 + 124 + 9 + (50 + 22) + 4 × 28 + 6 × 4.
    assert_eq!(selection_width(false, true, 50.0), 351.0);
    assert_eq!(selection_width(false, false, 50.0), 351.0 - 32.0);
    // Private reading: the text with 6 px at each side, the rule, and three buttons.
    assert_eq!(
        selection_width(true, false, 100.0),
        10.0 + 112.0 + 9.0 + 84.0 + 16.0
    );
    // The highlight popover: the dots, the rule, "Add note", Copy, and the trash.
    assert_eq!(
        highlight_width(50.0, 30.0),
        10.0 + 124.0 + 9.0 + 72.0 + 52.0 + 28.0 + 16.0
    );
}

/// `ReaderNote.dc.html`: the note editor stands 6 px under its text (`margin-top: 6px`),
/// and 6 px above it where it does not fit under it.
#[test]
fn the_note_editor_stands_6_px_from_its_text() {
    let (first, last) = (line(200.0, 300.0, 300.0), line(120.0, 330.0, 80.0));
    let size = (380.0, 232.0);
    let at = |first: Rect, last: Rect| {
        place_at_gap(
            (first, last),
            size,
            WINDOW,
            None,
            Align::Start,
            false,
            NOTE_EDITOR_GAP,
        )
    };
    assert_eq!(at(first, last), (194.0, 366.0));
    let (first, last) = (line(200.0, 560.0, 300.0), line(120.0, 590.0, 80.0));
    assert_eq!(at(first, last), (194.0, 560.0 - 6.0 - 232.0));
}
