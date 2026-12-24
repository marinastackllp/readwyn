use super::*;

#[test]
fn words_lose_their_punctuation_and_names_are_marked() {
    let c = word_counts("“The cat,” said Anna. The cat's hat! Anna the twenty-two");
    assert_eq!(c.get("the"), Some(&(3, 1)));
    assert_eq!(c.get("cat"), Some(&(1, 1)));
    assert_eq!(c.get("anna"), Some(&(2, 0)));
    assert!(!c.contains_key("cat's"));
    assert!(!c.contains_key("twenty-two"));
    let list = frequent(&c, 10);
    assert_eq!(list[0], ("the".to_owned(), 3));
    assert!(!list.iter().any(|(w, _)| w == "anna"));
}

#[test]
fn piper_drops_a_symbol_without_a_key() {
    let keys: HashSet<String> = ["a", "t", "tʃ", " "]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    assert_eq!(piper_dropped("tʃat", &keys, 2), Vec::<char>::new());
    assert_eq!(piper_dropped("tʃaxt", &keys, 2), vec!['x']);
}

#[test]
fn the_changes_name_each_phoneme() {
    assert_eq!(
        changes("kat", "kɑts"),
        vec![
            ("".to_owned(), "s".to_owned()),
            ("a".to_owned(), "ɑ".to_owned())
        ]
    );
}

#[test]
fn a_pack_whose_symbols_cannot_be_read_is_an_error_that_names_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let error = |engine| {
        inventory(folder.path(), engine)
            .err()
            .expect("no error for a pack without symbols")
    };
    let (piper, kokoro) = ("model.onnx.json", "tokenizer.json");
    assert!(error(Engine::Piper).contains(piper));
    assert!(error(Engine::Kokoro).contains(kokoro));
    for damaged in ["{", "{}"] {
        std::fs::write(folder.path().join(piper), damaged).unwrap();
        std::fs::write(folder.path().join(kokoro), damaged).unwrap();
        assert!(error(Engine::Piper).contains(piper), "{damaged}");
        assert!(error(Engine::Kokoro).contains(kokoro), "{damaged}");
    }
    assert!(matches!(inventory(folder.path(), Engine::Pocket), Ok(None)));
}

#[test]
fn a_text_that_the_phonemizer_cannot_read_is_an_error_and_not_a_text_without_dropped_symbols() {
    let inventory = Inventory::Kokoro(HashSet::from(['a']));
    let texts = ["one".to_owned(), "two".to_owned()];
    let dropped = dropped_symbols(&inventory, &texts, |text| match text {
        "one" => Ok("ab".to_owned()),
        _ => Err(TtsError::Phonemes("espeak-ng does not start".to_owned())),
    });
    let error = dropped.expect_err("the second text was not checked");
    assert!(
        error.contains("two") && error.contains("espeak-ng does not start"),
        "{error}"
    );
}

#[test]
fn the_folder_of_the_report_is_there_before_the_books_are_read() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("missing").join("compare.md");
    let result = run(&Options {
        tools: dir.path().join("tools"),
        corpus: dir.path().join("no-corpus"),
        words: 10,
        out: out.clone(),
    });
    assert!(result.unwrap_err().contains("no-corpus"));
    assert!(out.parent().unwrap().is_dir());
}

#[test]
fn the_report_says_that_a_pack_was_not_checked() {
    let key = |pack: &str| (pack.to_owned(), "sv-SE".to_owned());
    let drops = Drops::from([
        (key("checked"), Ok(Symbols::new())),
        (key("missing"), Err("model.onnx.json: no file".to_owned())),
    ]);
    let report = report(&[], &drops);
    assert!(
        report.contains("| `checked` | sv-SE | none | 0 | |"),
        "{report}"
    );
    assert!(
        report.contains("| `missing` | sv-SE | not checked: model.onnx.json: no file | – | |"),
        "{report}"
    );
}
