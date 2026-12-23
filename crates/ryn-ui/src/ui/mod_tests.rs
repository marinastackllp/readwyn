use super::*;

/// `s.old` draws the text and the line in `ink-2`. A colour of the underline would draw
/// an underline of its own.
#[test]
fn a_struck_value_draws_its_text_and_its_line_in_ink_2() {
    let t = Theme::default_theme();
    let mut old = struck(t, "Middlemarch (Norton Critical Edition)");
    let style = old.text_style().clone().expect("a text style");
    let line = style.strikethrough.expect("a line through the text");
    assert_eq!(line.color, Some(c(t.colors.ink_2)));
    assert_eq!(style.color, Some(c(t.colors.ink_2)));
    assert!(style.underline.is_none(), "{:?}", style.underline);
}

/// The old rating of `SyncReview.dc.html` ("★★★★" with `style="color: var(--star)"`):
/// the stars keep their colour, and the line stays `ink-2`. On 2026-12-02 the capture
/// `review` drew the line in the amber of the stars.
#[test]
fn a_struck_value_in_another_colour_keeps_its_line_in_ink_2() {
    let t = Theme::default_theme();
    let mut old = struck(t, "★★★★").text_color(c(t.colors.star));
    let style = old.text_style().clone().expect("a text style");
    assert_eq!(style.color, Some(c(t.colors.star)));
    let line = style.strikethrough.expect("a line through the text");
    assert_eq!(line.color, Some(c(t.colors.ink_2)));
}

/// The fill of a row in a round box that scrolls takes the corners of the box where it shows at
/// the top or the bottom of the box: the box clips to a rectangle, so the blue rows of "Split
/// into books" stood out of its round corners (2026-12-22).
#[test]
fn the_fill_of_a_row_takes_the_corners_of_the_box_that_clips_it() {
    let bounds = |top: f32, height: f32| {
        Bounds::new(
            gpui::point(px(0.), px(top)),
            gpui::size(px(100.), px(height)),
        )
    };
    let radii = |row: Bounds<Pixels>| {
        let (shown, corners) = wash_shape(row, bounds(10., 80.), px(9.));
        assert_eq!(corners.top_left, corners.top_right);
        assert_eq!(corners.bottom_left, corners.bottom_right);
        let ends = (f32::from(shown.top()), f32::from(shown.bottom()));
        (
            ends,
            f32::from(corners.top_left),
            f32::from(corners.bottom_left),
        )
    };
    // The first row, a row in the middle, and the last row.
    assert_eq!(radii(bounds(10., 40.)), ((10., 50.), 9., 0.));
    assert_eq!(radii(bounds(30., 40.)), ((30., 70.), 0., 0.));
    assert_eq!(radii(bounds(50., 40.)), ((50., 90.), 0., 9.));
    // A scrolled row that the box cuts at its top, and a row that is the whole box.
    assert_eq!(radii(bounds(-10., 40.)), ((10., 30.), 9., 0.));
    assert_eq!(radii(bounds(0., 200.)), ((10., 90.), 9., 9.));
}

/// The foot of a sheet has the round corners of the sheet, and the sheet clips to a
/// rectangle: the grey foot had square corners in most sheets (2026-12-22).
#[test]
fn the_foot_of_a_sheet_has_the_round_corners_of_the_sheet() {
    let t = Theme::default_theme();
    let mut foot = crate::sheet::foot(t);
    let radii = foot.style().corner_radii.clone();
    let sheet = Some(px(t.shape.sheet).into());
    assert_eq!((radii.bottom_left, radii.bottom_right), (sheet, sheet));
    assert_eq!((radii.top_left, radii.top_right), (None, None));
}

/// The line of the chosen item of `.seg.mini` lies on the line of the control. GPUI paints a
/// border over the children, so the control has no border of its own (2026-12-22: the frame of
/// "Replace with" was cut).
#[test]
fn the_small_segmented_control_draws_its_line_under_its_items() {
    let t = Theme::default_theme();
    let mut seg = seg_mini(t);
    let style = seg.style();
    assert_eq!(style.border_widths.top, None);
    assert_eq!(style.corner_radii.top_left, Some(px(7.).into()));
    assert_eq!(style.padding.top, Some(px(1.).into()));
}

/// `.tnum` of `quire.css`: each digit has the same width, so numbers under each other line
/// up. The text system of the headless tests has no such feature: the style shows it.
#[test]
fn a_number_has_tabular_figures() {
    let t = Theme::default_theme();
    for mut text in [div().tnum(), number(t, 13.), number_meta(t, 12.)] {
        let style = text.text_style().clone().expect("a text style");
        let features = style.font_features.expect("the features of the font");
        assert_eq!(features.tag_value_list(), &[("tnum".to_owned(), 1)]);
    }
}
