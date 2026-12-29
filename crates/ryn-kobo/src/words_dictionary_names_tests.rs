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
        "dicthtml-.partial-en.zip",
        "dicthtml.zip",
    ] {
        assert_eq!(dictionary_language(name), None, "{name}");
    }
}

#[test]
fn fix_the_dictionary_folder_is_read_up_to_its_limit() {
    let root = tempfile::tempdir().unwrap();
    let dict = root.path().join(".kobo/dict");
    fs::create_dir_all(&dict).unwrap();
    for i in 0..MAX_DICT_ENTRIES + 100 {
        fs::write(dict.join(format!("dicthtml-de-{i}-en.zip")), b"").unwrap();
    }
    assert_eq!(dictionary_files(root.path()).len(), MAX_DICT_ENTRIES);
}
