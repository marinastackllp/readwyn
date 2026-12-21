use super::*;

#[test]
fn a_plain_word_stays_as_it_is() {
    assert_eq!(quote("/opt/readwyn/readwyn"), "/opt/readwyn/readwyn");
    assert_eq!(quote("LANG=ta_IN.UTF-8"), "LANG=ta_IN.UTF-8");
}

#[test]
fn a_word_with_spaces_or_signs_of_the_shell_is_quoted() {
    assert_eq!(quote("echo $LANG"), "'echo $LANG'");
    assert_eq!(quote(""), "''");
    assert_eq!(quote("it's"), r"'it'\''s'");
}

#[test]
fn the_words_are_joined_with_spaces() {
    let words = ["sh", "-c", "echo $LANGUAGE $LANG"].map(String::from);
    assert_eq!(join(&words), "sh -c 'echo $LANGUAGE $LANG'");
}
