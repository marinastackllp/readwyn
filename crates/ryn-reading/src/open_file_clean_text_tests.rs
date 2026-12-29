use super::*;

#[test]
fn the_title_is_of_the_book_or_the_clean_name_of_the_file() {
    let path = Path::new("/Downloads/Holiday Photos \u{202e}gpj.epub");
    for (title, name, shown) in [
        (None, name_of(path), "Holiday Photos gpj"),
        (Some("Zoo Book"), "a.epub".to_owned(), "Zoo Book"),
        (Some("  "), "a\u{2066}b.epub".to_owned(), "ab"),
    ] {
        let found = title_of(title.map(str::to_owned), &name);
        assert_eq!(found, shown, "{title:?} of {name:?}");
    }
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
