use super::*;
use unicode_normalization::UnicodeNormalization;

fn longest_file(name: &str) -> String {
    format!("{name} (12).kepub.epub")
}

#[test]
fn a_long_cjk_title_gives_a_name_that_a_copy_holds() {
    for (script, title) in [
        ("Japanese", "吾輩は猫である".repeat(15)),
        ("Hangul, 3 bytes and 9 bytes in NFD", "한".repeat(76)),
    ] {
        let name = sanitize_component(&title);
        assert!(title.starts_with(&name), "{script}: {name}");
        let decomposed: String = name.nfd().collect();
        for (form, name) in [("NFC", &name), ("NFD", &decomposed)] {
            let bytes = longest_file(name).len();
            assert!(bytes <= 255, "{script}: {bytes} bytes in {form}");
        }
        assert!(
            decomposed.len() > 220,
            "{script}: the name keeps as much of the title as fits: {} bytes in NFD",
            decomposed.len()
        );
    }
}

#[test]
fn a_long_latin_title_keeps_the_limit_of_utf16_units() {
    let title = "a".repeat(210);
    assert_eq!(sanitize_component(&title), "a".repeat(200));
    assert_eq!(sanitize_component("Dune"), "Dune");
}
