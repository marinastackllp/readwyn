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
    let at = line(1200.0, 300.0, 40.0);
    assert_eq!(
        place((at, at), (312.0, 38.0), WINDOW, None, Align::Start, false).0,
        1280.0 - 312.0 - 16.0
    );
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
    let at = line(692.0, 470.0, 200.0);
    let (left, _) = place((at, at), (352.0, 86.0), WINDOW, column, Align::Start, false);
    assert_eq!(left, 686.0);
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

#[test]
fn the_selection_toolbar_is_as_wide_as_its_parts() {
    assert_eq!(selection_width(false, true, 50.0), 351.0);
    assert_eq!(selection_width(false, false, 50.0), 351.0 - 32.0);
    assert_eq!(
        selection_width(true, false, 100.0),
        10.0 + 107.0 + 9.0 + 84.0 + 16.0
    );
    assert_eq!(
        highlight_width(50.0, 30.0),
        10.0 + 124.0 + 9.0 + 72.0 + 52.0 + 28.0 + 16.0
    );
}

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
