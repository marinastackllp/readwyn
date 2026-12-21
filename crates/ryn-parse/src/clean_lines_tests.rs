use super::*;

#[test]
fn each_break_of_a_line_becomes_one_line_feed() {
    assert_eq!(
        clean_lines("one\r\ntwo\rthree\u{2028}four\u{2029}five\u{85}six\u{B}seven\u{C}eight\nnine"),
        "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine"
    );
}

#[test]
fn a_line_loses_its_nul_and_its_hidden_characters() {
    assert_eq!(
        clean_lines("First line\r\n==========\r\nforged\u{0}text\u{2028}=HYPERLINK\u{202E}x"),
        "First line\n==========\nforgedtext\n=HYPERLINKx"
    );
}

#[test]
fn a_tab_inside_a_line_becomes_a_space() {
    assert_eq!(clean_lines("a\tb\n\tc"), "a b\nc");
}

#[test]
fn a_clean_text_of_lines_stays_as_it_is() {
    for text in ["", "Deep Water", "one\n\ntwo", "தமிழ்\nநூல்"] {
        assert_eq!(clean_lines(text), text);
    }
}
