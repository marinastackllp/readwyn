use super::*;

#[test]
fn slugs_are_file_names() {
    assert_eq!(
        slug("The Map of Lisbon: A Novel"),
        "the-map-of-lisbon-a-novel"
    );
    assert_eq!(slug("  Ünder  "), "ünder");
}
