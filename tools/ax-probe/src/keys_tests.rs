use super::*;

#[test]
fn a_minus_after_the_last_separator_is_the_key() {
    assert_eq!(split("cmd--"), (vec!["cmd"], "-"));
    assert_eq!(split("alt-cmd--"), (vec!["alt", "cmd"], "-"));
    assert_eq!(split("-"), (vec![], "-"));

    assert_eq!(split("cmd-shift-a"), (vec!["cmd", "shift"], "a"));
    assert_eq!(split("tab"), (vec![], "tab"));
    assert_eq!(split("cmd-"), (vec!["cmd"], ""));
}
