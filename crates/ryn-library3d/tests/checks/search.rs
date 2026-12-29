use crate::common;

use ryn_library3d::order::shelf_order;
use ryn_library3d::search::SearchIndex;

#[test]
fn the_time_of_a_search_grows_in_line_with_the_library() {
    ryn_test_rules::cpu::assert_linear(
        "a search",
        500,
        |size| {
            let books = common::sample_library(size);
            let index = SearchIndex::new(&books, &shelf_order(&books));
            (books, index)
        },
        |(books, index)| ["o", "ostr", "winter or", "zzz"].map(|q| index.search(&books, q)),
    );
}
