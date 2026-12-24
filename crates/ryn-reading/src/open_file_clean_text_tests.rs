use super::*;

#[test]
fn the_name_of_the_file_loses_its_hidden_characters() {
    let path = Path::new("/Downloads/Holiday Photos \u{202e}gpj.epub");
    assert_eq!(name_of(path), "Holiday Photos gpj.epub");
    assert_eq!(title_of(None, &name_of(path)), "Holiday Photos gpj");
}

#[test]
fn a_name_that_the_rule_leaves_empty_keeps_its_characters() {
    assert_eq!(name_of(Path::new("/x/\u{200b}")), "\u{200b}");
    assert_eq!(name_of(Path::new("/x/..\u{200b}")), "..\u{200b}");
}

#[test]
fn a_title_of_the_book_wins_over_the_name() {
    assert_eq!(title_of(Some("Zoo Book".to_owned()), "a.epub"), "Zoo Book");
    assert_eq!(title_of(Some("  ".to_owned()), "a\u{2066}b.epub"), "ab");
}

#[cfg(not(windows))]
#[test]
fn the_name_of_the_copy_fits_the_disk_and_keeps_its_extension() {
    assert_eq!(copy_name("Persuasion.epub"), "Persuasion.epub");
    let name = copy_name(&format!("{}.epub", "\u{fffd}".repeat(90)));
    assert_eq!(name, format!("{}.epub", "\u{fffd}".repeat(83)));
    assert_eq!(copy_name(&"a".repeat(300)), "a".repeat(255));
    let dot_first = format!(".{}", "a".repeat(300));
    assert_eq!(copy_name(&dot_first), dot_first[..255]);
}
