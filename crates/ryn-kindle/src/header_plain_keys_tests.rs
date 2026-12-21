//! An ASIN that breaks the collections of a Kindle: an ASIN and a
//! content type with `^` and `"` could close the item of the collections file and name
//! other items. The header keeps only an ASIN and a type that can name one book.

use super::*;
use crate::header::tests::record0;

#[test]
fn sec_an_asin_or_a_type_with_other_characters_is_no_asin() {
    let asin = "B00ZOO0000^EBOK\"],\"lastAccess\":0},\"Mallory@en-US\":{\"items\":[\"#B00ZOO0000";
    let r = record0("Zoo Book", &[(113, asin), (501, "EBOK\"}")], 10, 7);
    let header = parse_record0(&r, b"Zoo Book\0");
    assert_eq!(header.asin, None);
    assert_eq!(header.cde_type, None);
    assert_eq!(header.title.as_deref(), Some("Zoo Book"));
    let r = record0("Zoo Book", &[(113, "B00 ZOO"), (501, "")], 10, 7);
    let header = parse_record0(&r, b"Zoo Book\0");
    assert_eq!(header.asin, None);
    assert_eq!(header.cde_type, None);
    let long = "B".repeat(MAX_KEY + 1);
    let r = record0("Zoo Book", &[(113, long.as_str())], 10, 7);
    assert_eq!(parse_record0(&r, b"Zoo Book\0").asin, None);
}

#[test]
fn an_asin_of_the_store_or_a_uuid_stays() {
    let uuid = "3f2a9c4e-0b1d-4c5e-9f00-123456789abc";
    let r = record0("Zoo Book", &[(113, uuid), (501, "PDOC")], 10, 7);
    let header = parse_record0(&r, b"Zoo Book\0");
    assert_eq!(header.asin.as_deref(), Some(uuid));
    assert_eq!(header.cde_type.as_deref(), Some("PDOC"));
    let r = record0("Zoo Book", &[(113, "B00ZOO0000"), (501, "EBOK")], 10, 7);
    assert_eq!(
        parse_record0(&r, b"Zoo Book\0").asin.as_deref(),
        Some("B00ZOO0000")
    );
}
