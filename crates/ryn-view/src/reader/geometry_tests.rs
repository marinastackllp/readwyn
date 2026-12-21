use super::*;
use ryn_api::{ReaderMargins, ReaderSettings};

/// The least width of a layout: the least window of the app is 960 px of layout, and with
/// Larger text at 200 % it grows to 1920 px, but never past 95 % of the display
/// (`crate::a11y::apply_zoom_to` of `ryn-ui`). The layouts work down to a display of
/// 1280 px (`docs/ui/accessibility.md`, "Larger text"): 1216 px of window, so 608 px of
/// layout.
///
/// Under this width the layout is not defined: with the contents panel open, the column
/// can start left of 392 px or end past the window, and the padding can be negative
/// (`margin_x` -50 at 400 px). A display of 1024 px with Larger text at 200 % gives such a
/// layout: 486 px.
const LEAST_LAYOUT_WIDTH: u32 = 608;

/// Where the text column starts with the contents panel open: never under the panel.
fn least_column_start() -> f32 {
    CONTENTS_WIDTH + CONTENTS_GAP
}

/// Whether the column of the closed panel fits right of the panel in a window of `width`:
/// the column starts at [`least_column_start`], with the least padding of 16 px right of it
/// and the ground of 24 px at the edge of the window.
fn closed_column_fits(width: f32, closed: &Geometry) -> bool {
    least_column_start() + closed.text_width() + 16.0 + 24.0 <= width
}

/// With the contents panel open, no text lies under the panel, the sheet stays in the
/// window, and the padding is 16 px or more, at each whole width from the least layout to
/// 1920 px, each margin, each page mode, and each text size from 12 to 36. Where the
/// column of the closed panel fits right of the panel, the page keeps it, so the panel
/// changes no line and no page number. Where it does not fit, the column is narrower,
/// beside the panel (`docs/reading/reader.md`, "The pages and the turn buttons").
#[test]
fn the_text_never_lies_under_the_contents_panel() {
    let mut settings = Vec::new();
    for margins in [
        ReaderMargins::Narrow,
        ReaderMargins::Medium,
        ReaderMargins::Wide,
    ] {
        for always_one_page in [false, true] {
            for half_points in 24..=72 {
                settings.push(ReaderSettings {
                    margins,
                    always_one_page,
                    font_size: Some(half_points as f32 / 2.0),
                    ..ReaderSettings::default()
                });
            }
        }
    }
    let mut kept = 0;
    let mut narrower = 0;
    for width in LEAST_LAYOUT_WIDTH..=1920 {
        let width = width as f32;
        for s in &settings {
            let open = geometry(width, 694.0, s, true);
            let closed = geometry(width, 694.0, s, false);
            let case = format!("{width} px, {s:?}: {open:?}");
            assert!(
                open.left + open.margin_x >= least_column_start(),
                "the column starts under the panel: {case}"
            );
            assert!(open.left >= 0.0, "{case}");
            assert!(open.left + open.page_width <= width, "{case}");
            assert!(open.margin_x >= 16.0, "{case}");
            assert_eq!(open.pages, 1, "{case}");
            assert!(!open.turn_buttons, "{case}");
            if closed_column_fits(width, &closed) {
                assert_eq!(open.text_width(), closed.text_width(), "{case}");
                assert_eq!(open.text_height(), closed.text_height(), "{case}");
                kept += 1;
            } else {
                assert!(open.text_width() < closed.text_width(), "{case}");
                assert_eq!(open.left, least_column_start(), "{case}");
                narrower += 1;
            }
        }
    }
    // The sweep holds both cases.
    assert!(kept > 0 && narrower > 0, "{kept} kept, {narrower} narrower");
}

/// With the contents panel open, the sheet of the view Scroll stays in the window, beside
/// the panel. Before 2026-12-18 the sheet went past the right edge of the window; its text
/// never lay under the panel, and the test keeps that check too.
#[test]
fn the_sheet_of_the_view_scroll_stays_in_the_window_with_the_panel_open() {
    for width in LEAST_LAYOUT_WIDTH..=1920 {
        let width = width as f32;
        for margins in [
            ReaderMargins::Narrow,
            ReaderMargins::Medium,
            ReaderMargins::Wide,
        ] {
            for half_points in 24..=72 {
                let s = ReaderSettings {
                    margins,
                    view: ryn_api::ReadingView::Scroll,
                    font_size: Some(half_points as f32 / 2.0),
                    ..ReaderSettings::default()
                };
                let open = geometry(width, 694.0, &s, true);
                let case = format!("{width} px, {s:?}: {open:?}");
                assert!(open.left + open.margin_x >= least_column_start(), "{case}");
                assert!(open.left + open.page_width <= width, "{case}");
            }
        }
    }
}

/// The review of 2026-12-18 found these cases with a part of the column under the panel.
/// In each, the column of the closed panel does not fit right of the panel, and the page
/// beside the panel has a narrower column.
#[test]
fn a_column_that_does_not_fit_beside_the_panel_gets_narrower() {
    let size = |margins, font_size: f32, always_one_page| ReaderSettings {
        margins,
        font_size: Some(font_size),
        always_one_page,
        ..ReaderSettings::default()
    };
    for (width, s) in [
        (974.0, size(ReaderMargins::Narrow, 19.0, false)),
        (960.0, size(ReaderMargins::Narrow, 19.0, false)),
        (974.0, size(ReaderMargins::Medium, 26.0, false)),
        (1100.0, size(ReaderMargins::Medium, 26.0, true)),
        (684.0, size(ReaderMargins::Medium, 19.0, false)),
    ] {
        let open = geometry(width, 694.0, &s, true);
        let closed = geometry(width, 694.0, &s, false);
        let case = format!("{width} px, {s:?}: {open:?}");
        assert!(open.text_width() < closed.text_width(), "{case}");
        assert_eq!(open.left, CONTENTS_WIDTH + CONTENTS_GAP, "{case}");
        // The ground right of the sheet: 72 px from 1000 px, else 24 px.
        let ground = if width >= TWO_PAGE_WIDTH { 72.0 } else { 24.0 };
        assert_eq!(open.left + open.page_width, width - ground, "{case}");
    }
    // The default settings in the window of the macOS desktop VM: the column of 560 px
    // needs 992 px with the panel open.
    let open = geometry(974.0, 694.0, &ReaderSettings::default(), true);
    assert_eq!(open.text_width(), 974.0 - 392.0 - 24.0 - 2.0 * 52.0);
}

/// Where the column of the closed panel fits right of the panel but not in the room of the
/// page beside it, the page keeps the column and stands at the right of the window. The
/// panel lies over the left part of the padding, never over the column. The ground right
/// of the sheet is 72 px if the column still clears the panel with it, else 24 px.
#[test]
fn a_column_that_fits_right_of_the_panel_stays() {
    let one = ReaderSettings {
        always_one_page: true,
        ..ReaderSettings::default()
    };
    // 1000 px: the column of 560 px clears the panel only with the ground of 24 px.
    let open = geometry(1000.0, 694.0, &one, true);
    assert_eq!(open.text_width(), 560.0);
    assert_eq!(open.left + open.page_width, 1000.0 - 24.0);
    assert_eq!(open.left + open.margin_x, CONTENTS_WIDTH + CONTENTS_GAP);
    assert_eq!(open.margin_x, 24.0);
    // 1040 px: with the ground of 72 px, the column starts where the room beside the panel
    // starts, with 16 px of padding.
    let open = geometry(1040.0, 694.0, &one, true);
    assert_eq!(open.text_width(), 560.0);
    assert_eq!(open.left + open.page_width, 1040.0 - 72.0);
    assert_eq!(open.margin_x, 16.0);
    assert_eq!(open.left + open.margin_x, CONTENTS_WIDTH + CONTENTS_GAP);
    // 1100 px: the whole padding of 52 px, and the ground of 72 px.
    let open = geometry(1100.0, 694.0, &one, true);
    assert_eq!(open.text_width(), 560.0);
    assert_eq!(open.margin_x, 52.0);
    assert_eq!(open.left, 1100.0 - 72.0 - 664.0);
    // Two pages in a window of 1216 px (the window of the Linux desktop VM): the column
    // of 432 px has the whole room beside the panel.
    let closed = geometry(1216.0, 694.0, &ReaderSettings::default(), false);
    let open = geometry(1216.0, 694.0, &ReaderSettings::default(), true);
    assert_eq!(open.text_width(), closed.text_width());
    assert_eq!(open.left, CONTENTS_WIDTH + CONTENTS_GAP);
}
