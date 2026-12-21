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
    let shelves: Vec<String> = shelves_of_collections(&on_device).into_iter().collect();
    assert_eq!(shelves, ["Zoo Shelf", "flehS"]);
}
