use super::html_nested_elements_around_blocks_time_tests::{linear_in_levels_and_items, texts};
use super::*;

#[test]
fn sec_the_cleaning_of_many_links_that_are_not_closed_ends_in_time() {
    linear_in_levels_and_items(
        "the cleaning of links that are not closed",
        250,
        |levels, lines| {
            let link = |target: &str, children| {
                let mut link = Element::new("a");
                link.set_attr("href", target);
                link.children = children;
                Node::Element(link)
            };
            let mut inner = vec![link("#c", vec![Node::Text("c".to_owned())])];
            inner.extend(texts(3 * lines));
            (0..levels).fold(inner, |children, _| vec![link("#x", children)])
        },
        |nodes| Cleaner::new().clean(nodes).nodes,
    );
}
