use super::*;

/// `HealthMissingFound.dc.html`: the × of the notice is 14 px, and the rule
/// `.notice.info svg` colours it in `accent-ink` over the `icon` of the button.
#[test]
fn the_close_button_of_a_notice_is_a_small_cross_in_the_accent_ink() {
    let t = Theme::default_theme();
    assert_eq!(dismiss_icon(t), (14., t.colors.accent_ink));
}

/// The second line of the notice of a run started with "·" in Tamil: "· தற்போது: Piranesi"
/// (U13). Each "·" stays on the line of the word before it.
#[test]
fn the_line_of_a_run_keeps_the_dot_after_the_headline() {
    let (text, headline) = running_line(
        "Finding better covers · 1 of 2 books",
        Some("· now: Piranesi"),
    );
    let joined = "\u{a0}\u{2060}·";
    assert_eq!(
        &text[headline],
        format!("Finding better covers{joined} 1 of 2 books")
    );
    assert_eq!(
        text,
        format!("Finding better covers{joined} 1 of 2 books{joined} now: Piranesi")
    );
    let (alone, headline) = running_line("Finding better covers", None);
    assert_eq!((alone.as_str(), headline), ("Finding better covers", 0..21));
}
