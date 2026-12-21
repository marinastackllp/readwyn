use super::*;

#[test]
fn the_list_of_checks_stacks_only_where_the_findings_have_no_room_beside_it() {
    // Without Larger text, and at 125 % (1024 px), the list stands beside the findings.
    assert!(!checks_stacked(1280.));
    assert!(!checks_stacked(1200.));
    assert!(!checks_stacked(1024.));
    // 150 % (853 px): 616 px beside the sidebar, less than 268 + 420 px
    // (`HealthChecksLarger150.dc.html`). 175 % and 200 % have the rail, and still stack.
    assert!(checks_stacked(853.));
    assert!(checks_stacked(731.));
    assert!(checks_stacked(640.));
}

/// The old value of a change (`s.old` of `HealthFixCase.dc.html`): the text and its line
/// in `ink-2`. Before, the text and the line were in `ink`.
#[test]
fn the_old_value_of_a_change_and_its_line_are_in_ink_2() {
    let t = crate::theme::Theme::of(false, ryn_api::Accent::Cobalt);
    let ink_2 = c(t.colors.ink_2);
    let mut old = old_value(t, "MIDDLEMARCH");
    let text = old.text_style().clone().expect("a text style");
    assert_eq!(text.color, Some(ink_2));
    let strike = text.strikethrough.expect("a line through the text");
    assert_eq!(strike.color, Some(ink_2));
}
