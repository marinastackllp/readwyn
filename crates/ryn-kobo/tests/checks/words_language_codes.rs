use std::fs;

use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_kobo::words::dict_suffix;

const THREE_LETTER_CODES: [(&str, &str); 32] = [
    ("eng", "en"),
    ("deu", "de"),
    ("ger", "de"),
    ("fra", "fr"),
    ("fre", "fr"),
    ("spa", "es"),
    ("ita", "it"),
    ("nld", "nl"),
    ("dut", "nl"),
    ("por", "pt"),
    ("jpn", "ja"),
    ("zho", "zh"),
    ("chi", "zh"),
    ("rus", "ru"),
    ("swe", "sv"),
    ("dan", "da"),
    ("nor", "nb"),
    ("nob", "nb"),
    ("fin", "fi"),
    ("pol", "pl"),
    ("tur", "tr"),
    ("cat", "ca"),
    ("ces", "cs"),
    ("cze", "cs"),
    ("ell", "el"),
    ("gre", "el"),
    ("hun", "hu"),
    ("kor", "ko"),
    ("ara", "ar"),
    ("heb", "he"),
    ("hin", "hi"),
    ("tam", "ta"),
];

#[test]
fn mut_a_book_in_a_three_letter_language_gets_its_dictionary() {
    let available: Vec<String> = THREE_LETTER_CODES
        .iter()
        .map(|(_, two)| two.to_string())
        .filter(|two| two != "en")
        .collect();
    for (three, two) in THREE_LETTER_CODES {
        let expected = if two == "en" {
            "-en".to_owned()
        } else {
            format!("-{two}-en")
        };
        assert_eq!(dict_suffix(Some(three), &available), expected, "{three}");
    }
}

#[test]
fn mut_a_dictionary_file_without_a_language_or_with_a_dot_names_no_language() {
    let root = tempfile::tempdir().unwrap();
    write_device(
        &root.path().join("KOBOeReader"),
        &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")],
    );
    let device = ryn_kobo::detect(root.path()).remove(0);
    let dict = device.mount.join(".kobo/dict");
    fs::create_dir_all(&dict).unwrap();
    for name in [
        "dicthtml.zip",
        "dicthtml-de-en.zip",
        "dicthtml--en.zip",
        "dicthtml-.partial-en.zip",
    ] {
        fs::write(dict.join(name), b"zip").unwrap();
    }
    assert_eq!(device.dictionary_languages(), ["de"]);
}
