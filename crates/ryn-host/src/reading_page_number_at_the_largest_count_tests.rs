//! A highlight at the end of a book with the largest page count is on the last page: the
//! page does not overflow past the count.

use super::*;

#[test]
fn a_highlight_at_the_end_of_the_largest_page_count_is_on_the_last_page() {
    let location = AnnotationLocation {
        position: 1.0,
        print_page: None,
    };
    assert_eq!(
        page_number(&location, Some(u32::MAX)),
        PageNumber::Estimated {
            page: u32::MAX,
            of: u32::MAX,
        }
    );
}
