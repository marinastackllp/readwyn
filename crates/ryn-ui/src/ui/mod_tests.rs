use super::*;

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

#[test]
fn a_struck_value_in_another_colour_keeps_its_line_in_ink_2() {
    let t = Theme::default_theme();
    let mut old = struck(t, "★★★★").text_color(c(t.colors.star));
    let style = old.text_style().clone().expect("a text style");
    assert_eq!(style.color, Some(c(t.colors.star)));
    let line = style.strikethrough.expect("a line through the text");
    assert_eq!(line.color, Some(c(t.colors.ink_2)));
}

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
    assert_eq!(radii(bounds(10., 40.)), ((10., 50.), 9., 0.));
    assert_eq!(radii(bounds(30., 40.)), ((30., 70.), 0., 0.));
    assert_eq!(radii(bounds(50., 40.)), ((50., 90.), 0., 9.));
    assert_eq!(radii(bounds(-10., 40.)), ((10., 30.), 9., 0.));
    assert_eq!(radii(bounds(0., 200.)), ((10., 90.), 9., 9.));
}

#[test]
fn the_foot_of_a_sheet_has_the_round_corners_of_the_sheet() {
    let t = Theme::default_theme();
    let mut foot = crate::sheet::foot(t);
    let radii = foot.style().corner_radii.clone();
    let sheet = Some(px(t.shape.sheet).into());
    assert_eq!((radii.bottom_left, radii.bottom_right), (sheet, sheet));
    assert_eq!((radii.top_left, radii.top_right), (None, None));
}

#[test]
fn the_small_segmented_control_draws_its_line_under_its_items() {
    let t = Theme::default_theme();
    let mut seg = seg_mini(t);
    let style = seg.style();
    assert_eq!(style.border_widths.top, None);
    assert_eq!(style.corner_radii.top_left, Some(px(7.).into()));
    assert_eq!(style.padding.top, Some(px(1.).into()));
}

#[test]
fn a_number_has_tabular_figures() {
    let t = Theme::default_theme();
    for mut text in [div().tnum(), number(t, 13.), number_meta(t, 12.)] {
        let style = text.text_style().clone().expect("a text style");
        let features = style.font_features.expect("the features of the font");
        assert_eq!(features.tag_value_list(), &[("tnum".to_owned(), 1)]);
    }
}
