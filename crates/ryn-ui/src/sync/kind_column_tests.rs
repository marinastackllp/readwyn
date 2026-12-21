use super::*;

/// The review of a change keeps the 2 lines of the boards beside the kind column of the
/// boards. A wider kind column ("Hinzufügen · Rezension" in German) makes the content
/// narrower, and the review gets a third line: it does not lose the end of the text that
/// English shows (`service-review`).
#[core::prelude::v1::test]
fn a_wider_kind_column_gives_a_review_a_third_line() {
    assert_eq!(review_lines(KIND_COLUMN), 2);
    assert_eq!(review_lines(KIND_COLUMN + 1.0), 3);
    assert_eq!(review_lines(KIND_COLUMN_MOST), 3);
}
