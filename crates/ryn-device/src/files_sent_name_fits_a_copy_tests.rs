use super::*;
use unicode_normalization::UnicodeNormalization;

fn longest_file(name: &str) -> String {
    format!("{name} (12).kepub.epub")
}

#[test]
fn a_long_cjk_title_gives_a_name_that_a_copy_holds() {
    let title = "吾輩は猫である".repeat(15);
    let name = sanitize_component(&title);
    assert!(
        longest_file(&name).len() <= 255,
        "a copy of the device cannot hold the file of the book: {} bytes",
        longest_file(&name).len()
    );
    assert!(
        title.starts_with(&name),
        "the name is the start of the title"
    );
    let decomposed: String = name.nfd().collect();
    assert!(
        decomposed.len() > 220 && longest_file(&decomposed).len() <= 255,
        "the name keeps as much of the title as fits: {} bytes in NFD",
        decomposed.len()
    );
}

#[test]
fn a_hangul_title_counts_its_bytes_in_decomposed_form() {
    let title = "한".repeat(76);
    let name = sanitize_component(&title);
    let decomposed: String = longest_file(&name).nfd().collect();
    assert!(
        decomposed.len() <= 255,
        "a copy of a device on a Mac holds the name as macOS reads it from the FAT volume, in \
         NFD: {} bytes",
        decomposed.len()
    );
    assert!(title.starts_with(&name) && !name.is_empty());
}

#[test]
fn a_long_latin_title_keeps_the_limit_of_utf16_units() {
    let title = "a".repeat(210);
    assert_eq!(sanitize_component(&title), "a".repeat(200));
    assert_eq!(sanitize_component("Dune"), "Dune");
}
