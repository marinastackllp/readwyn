use super::*;

#[core::prelude::v1::test]
fn a_wider_kind_column_gives_a_review_a_third_line() {
    assert_eq!(review_lines(KIND_COLUMN), 2);
    assert_eq!(review_lines(KIND_COLUMN + 1.0), 3);
    assert_eq!(review_lines(KIND_COLUMN_MOST), 3);
}
