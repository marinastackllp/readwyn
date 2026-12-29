use super::*;
use ryn_api::{ReaderMargins, ReaderSettings};

/// The settings start at different widths, so together they check each width with all margins.
fn widths(setting: usize) -> impl Iterator<Item = f32> {
    let first = LEAST_LAYOUT_WIDTH + setting as u32 % 13;
    (first..=1920).step_by(13).map(|width| width as f32)
}

/// The narrowest layout that must work: a display of 1280 px with Larger text at 200 % gives a
/// window of 1216 px (95 % of the display), so 608 px of layout.
const LEAST_LAYOUT_WIDTH: u32 = 608;

fn least_column_start() -> f32 {
    CONTENTS_WIDTH + CONTENTS_GAP
}

fn closed_column_fits(width: f32, closed: &Geometry) -> bool {
    least_column_start() + closed.text_width() + 16.0 + 24.0 <= width
}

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
    for (setting, s) in settings.iter().enumerate() {
        for width in widths(setting) {
            let open = geometry(width, 694.0, s, true);
            let closed = geometry(width, 694.0, s, false);
            let case = || format!("{width} px, {s:?}: {open:?}");
            assert!(
                open.left + open.margin_x >= least_column_start(),
                "the column starts under the panel: {}",
                case()
            );
            assert!(open.left >= 0.0, "{}", case());
            assert!(open.left + open.page_width <= width, "{}", case());
            assert!(open.margin_x >= 16.0, "{}", case());
            assert_eq!(open.pages, 1, "{}", case());
            assert!(!open.turn_buttons, "{}", case());
            if closed_column_fits(width, &closed) {
                assert_eq!(open.text_width(), closed.text_width(), "{}", case());
                assert_eq!(open.text_height(), closed.text_height(), "{}", case());
                kept += 1;
            } else {
                assert!(open.text_width() < closed.text_width(), "{}", case());
                assert_eq!(open.left, least_column_start(), "{}", case());
                narrower += 1;
            }
        }
    }
    assert!(kept > 0 && narrower > 0, "{kept} kept, {narrower} narrower");
}

#[test]
fn the_sheet_of_the_view_scroll_stays_in_the_window_with_the_panel_open() {
    let all_margins = [
        ReaderMargins::Narrow,
        ReaderMargins::Medium,
        ReaderMargins::Wide,
    ];
    let settings = all_margins.into_iter().flat_map(|margins| {
        (24..=72).map(move |half_points| ReaderSettings {
            margins,
            view: ryn_api::ReadingView::Scroll,
            font_size: Some(half_points as f32 / 2.0),
            ..ReaderSettings::default()
        })
    });
    for (setting, s) in settings.enumerate() {
        for width in widths(setting) {
            let open = geometry(width, 694.0, &s, true);
            let case = || format!("{width} px, {s:?}: {open:?}");
            assert!(
                open.left + open.margin_x >= least_column_start(),
                "{}",
                case()
            );
            assert!(open.left + open.page_width <= width, "{}", case());
        }
    }
}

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
        let ground = if width >= TWO_PAGE_WIDTH { 72.0 } else { 24.0 };
        assert_eq!(open.left + open.page_width, width - ground, "{case}");
    }
    let open = geometry(974.0, 694.0, &ReaderSettings::default(), true);
    assert_eq!(open.text_width(), 974.0 - 392.0 - 24.0 - 2.0 * 52.0);
}

#[test]
fn a_column_that_fits_right_of_the_panel_stays() {
    let one = ReaderSettings {
        always_one_page: true,
        ..ReaderSettings::default()
    };
    let open = geometry(1000.0, 694.0, &one, true);
    assert_eq!(open.text_width(), 560.0);
    assert_eq!(open.left + open.page_width, 1000.0 - 24.0);
    assert_eq!(open.left + open.margin_x, CONTENTS_WIDTH + CONTENTS_GAP);
    assert_eq!(open.margin_x, 24.0);
    let open = geometry(1040.0, 694.0, &one, true);
    assert_eq!(open.text_width(), 560.0);
    assert_eq!(open.left + open.page_width, 1040.0 - 72.0);
    assert_eq!(open.margin_x, 16.0);
    assert_eq!(open.left + open.margin_x, CONTENTS_WIDTH + CONTENTS_GAP);
    let open = geometry(1100.0, 694.0, &one, true);
    assert_eq!(open.text_width(), 560.0);
    assert_eq!(open.margin_x, 52.0);
    assert_eq!(open.left, 1100.0 - 72.0 - 664.0);
    let closed = geometry(1216.0, 694.0, &ReaderSettings::default(), false);
    let open = geometry(1216.0, 694.0, &ReaderSettings::default(), true);
    assert_eq!(open.text_width(), closed.text_width());
    assert_eq!(open.left, CONTENTS_WIDTH + CONTENTS_GAP);
}
