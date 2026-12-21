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
