use crate::test_tree::{built, texts};

#[test]
fn an_ordered_list_that_starts_at_the_largest_number_does_not_overflow() {
    let built = built(
        "<html><body><ol start=\"9223372036854775807\"><li>a</li><li>b</li></ol>\
         </body></html>",
    );
    let markers: Vec<Option<&str>> = texts(&built.blocks)
        .into_iter()
        .map(|block| block.marker.as_deref())
        .collect();
    assert_eq!(markers, [Some("9223372036854775807."); 2]);
}
