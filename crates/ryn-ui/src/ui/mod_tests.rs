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
