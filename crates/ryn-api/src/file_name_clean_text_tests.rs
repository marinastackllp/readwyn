use super::*;

#[test]
fn the_name_of_the_file_loses_its_hidden_characters() {
    let path = Path::new("/Downloads/Holiday Photos \u{202e}gpj.epub");
    assert_eq!(name_of(path), "Holiday Photos gpj.epub");
}

#[test]
fn a_name_that_the_rule_leaves_empty_keeps_its_characters() {
    assert_eq!(name_of(Path::new("/x/\u{200b}")), "\u{200b}");
    assert_eq!(name_of(Path::new("/x/..\u{200b}")), "..\u{200b}");
}
