// Tests of the dictionaries of `crates/ryn-kobo/src/words.rs` (`docs/security.md`): a name
// is a dictionary only with a language code, and the app reads at most `MAX_DICT_ENTRIES`
// entries of `.kobo/dict`.

use std::fs;

use super::*;

#[test]
fn fix_a_dictionary_name_needs_a_language_code() {
    assert_eq!(
        dictionary_language("dicthtml-de-en.zip").as_deref(),
        Some("de")
    );
    assert_eq!(
        dictionary_language("dicthtml-PT-BR-en.zip").as_deref(),
        Some("pt-br")
    );
    let long = format!("dicthtml-{}-en.zip", "x".repeat(36));
    for name in [
        long.as_str(),
        "dicthtml-1-xx.y-en.zip",
        "dicthtml-de en-en.zip",
        "dicthtml--en.zip",
        "dicthtml.zip",
    ] {
        assert_eq!(dictionary_language(name), None, "{name}");
    }
}

/// 5,000 files whose names have the form of a dictionary with no language code, and one
/// real dictionary: the app reads the first `MAX_DICT_ENTRIES` entries only, and takes no
/// name without a language code.
#[test]
fn fix_the_dictionary_folder_is_read_up_to_its_limit() {
    let root = tempfile::tempdir().unwrap();
    let dict = root.path().join(".kobo/dict");
    fs::create_dir_all(&dict).unwrap();
    for i in 0..5_000 {
        let name = format!("dicthtml-{i}-{}-en.zip", "x".repeat(190));
        fs::write(dict.join(name), b"").unwrap();
    }
    let files = dictionary_files(root.path());
    assert!(files.is_empty(), "{files:?}");
    fs::write(dict.join("dicthtml-de-en.zip"), b"zip").unwrap();
    let files = dictionary_files(root.path());
    assert!(files.len() <= 1, "{files:?}");
    assert!(files.iter().all(|f| f == "dicthtml-de-en.zip"));
}
