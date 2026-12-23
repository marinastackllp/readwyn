//! The collections of a device that become shelves get the clean text rule
//! (`docs/security.md`, "Clean text").

use super::*;

#[test]
fn a_collection_becomes_a_shelf_without_its_hidden_characters() {
    let on_device: BTreeSet<String> = [
        "Zoo\u{200b} Shelf".to_owned(),
        "\u{202e}flehS".to_owned(),
        "\u{200b}\u{feff}".to_owned(),
        "Zoo Shelf".to_owned(),
    ]
    .into_iter()
    .collect();
    let shelves: Vec<String> = shelves_of_names(&on_device).into_iter().collect();
    assert_eq!(shelves, ["Zoo Shelf", "flehS"]);
}

#[test]
fn a_shelf_finds_the_collection_of_its_name_in_another_form() {
    let on_device = |names: &[&str]| -> HashMap<String, BTreeSet<String>> {
        let names = names.iter().map(|&n| n.to_owned()).collect();
        [("a book".to_owned(), names)].into()
    };
    let (composed, decomposed) = ("Caf\u{e9}", "Cafe\u{301}");
    let name_of = |names: &[&str], fixed: &[&str]| {
        let fixed = fixed.iter().map(|&n| n.to_owned()).collect();
        names_of_collections(&on_device(names), &fixed).remove(composed)
    };
    assert_eq!(name_of(&[], &[]), None);
    assert_eq!(name_of(&[decomposed], &[]).as_deref(), Some(decomposed));
    // The collection with the exact name of the shelf wins.
    let both = name_of(&[decomposed, composed], &[]);
    assert_eq!(both.as_deref(), Some(composed));
    // A collection that takes no change counts only if no other has the shelf.
    assert_eq!(name_of(&[], &[decomposed]).as_deref(), Some(decomposed));
    let other = name_of(&[decomposed], &[composed]);
    assert_eq!(other.as_deref(), Some(decomposed));
}
