use super::*;

#[test]
fn the_list_of_checks_stacks_only_where_the_findings_have_no_room_beside_it() {
    assert!(!checks_stacked(1280.));
    assert!(!checks_stacked(1200.));
    assert!(!checks_stacked(1024.));
    assert!(checks_stacked(853.));
    assert!(checks_stacked(731.));
    assert!(checks_stacked(640.));
}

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
