use super::*;

#[test]
fn the_collation_key_keeps_letters_and_digits() {
    assert_eq!(collation_key("  O’Brien -- Tim "), "obrien tim");
    assert_eq!(collation_key("Le Guin"), "le guin");
    assert_eq!(collation_key("村上 春樹"), "村上 春樹");
}

#[test]
fn digits_compare_as_numbers() {
    let mut list = vec!["book 10", "book 2", "book 1", "book 02a", "apple"];
    list.sort_by(|a, b| collate(a, b));
    assert_eq!(list, ["apple", "book 1", "book 2", "book 02a", "book 10"]);
}
