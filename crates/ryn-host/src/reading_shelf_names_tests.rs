//! A shelf name that another Mac sends is stored as the owner sees it: under the clean
//! text rule and in NFC (`docs/security.md`, "Clean text").

use super::*;

const BOOK: BookId = BookId(1);

#[test]
fn sec_a_shelf_name_loses_its_invisible_characters() {
    for name in [
        "Favo\u{200b}rites",
        "Favorites\u{e0041}",
        "\u{feff}Favorites",
        "Fav\u{2060}orites",
    ] {
        assert_eq!(check_shelf_name(name).unwrap(), "Favorites", "{name:?}");
    }
    assert_eq!(
        check_shelf_name("To\u{2060}read\u{feff}").unwrap(),
        "Toread"
    );
    assert_eq!(check_shelf_name("Sci\u{202e}Fi\nNew").unwrap(), "SciFi New");
    assert!(check_shelf_name("\u{200b}\u{2060}").is_err());
}

#[test]
fn sec_a_shelf_name_in_nfd_is_the_shelf_in_nfc() {
    let nfc = "Caf\u{e9} Zoo";
    assert_eq!(check_shelf_name("Cafe\u{301} Zoo").unwrap(), nfc);
    let state = ReadingState {
        shelves: vec![nfc.to_owned()],
        ..ReadingState::default()
    };
    assert!(
        shelf_events(BOOK, &state, "Cafe\u{301} Zoo", true)
            .unwrap()
            .is_empty(),
        "the NFD name is the NFC shelf"
    );
}
