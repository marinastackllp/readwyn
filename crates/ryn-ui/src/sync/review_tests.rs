use super::*;

/// The old rating of a change (`SyncReview.dc.html`, "Update · Rating"): the stars keep
/// `star`, and the line through them is `ink-2` (`s.old { text-decoration-color:
/// var(--ink-2) }`). Before, `text_decoration_color` coloured an underline, and the line
/// took the amber of the stars.
#[test]
fn the_line_through_an_old_rating_is_in_ink_2() {
    let t = crate::theme::Theme::of(false, ryn_api::Accent::Cobalt);
    let mut old = star_run(t, "★★★★☆", true);
    let text = old.text_style().clone().expect("a text style");
    assert_eq!(text.color, Some(c(t.colors.star)));
    let strike = text.strikethrough.expect("a line through the stars");
    assert_eq!(strike.color, Some(c(t.colors.ink_2)));
}
