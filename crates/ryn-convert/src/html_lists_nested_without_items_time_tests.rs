use super::html_nested_elements_around_blocks_time_tests::{
    LEVELS, empty, linear_in_levels_and_items, nested,
};
use super::*;

#[test]
fn sec_the_cleaning_of_lists_nested_without_items_ends_in_time() {
    linear_in_levels_and_items(
        "the cleaning of lists nested without items",
        LEVELS,
        |levels, items| nested("ul", levels, "", empty("b", items)),
        |nodes| {
            let nodes = Cleaner::new().clean(nodes).nodes;
            assert_eq!(nodes.len(), 1, "the outer list stays one node");
            nodes
        },
    );
}

#[test]
fn a_list_in_a_list_gets_an_item_without_a_bullet_and_its_runs_get_items() {
    let nodes = parse("<ul><ul><b>x</b><li>y</li></ul></ul>");
    let cleaned = Cleaner::new().clean(nodes);
    let doc = Document {
        nodes: cleaned.nodes,
        ..Document::default()
    };
    let xhtml = doc.to_xhtml();
    assert!(
        xhtml.contains(
            "<ul><li class=\"ryn-nobullet\"><ul><li class=\"ryn-nobullet\"><b>x</b></li>\n\
             <li>y</li>\n</ul>\n</li>\n</ul>"
        ),
        "{xhtml}"
    );
}
