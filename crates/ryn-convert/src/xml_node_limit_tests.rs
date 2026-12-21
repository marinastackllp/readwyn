//! The tree of [`parse`] keeps at most `MAX_NODES` nodes (a navigation document of a
//! million entries).

use super::*;

#[test]
fn a_document_of_more_nodes_keeps_the_first_ones() {
    let mut src = String::from("<ol>");
    for i in 0..(MAX_NODES / 2 + 10) {
        src.push_str(&format!("<li>{i}</li>"));
    }
    src.push_str("</ol>");
    let tree = parse(&src);
    let ol = tree.find("ol").unwrap();
    // `ol` is one node; each `li` and its text are two.
    assert_eq!(ol.elements().count(), (MAX_NODES - 1).div_ceil(2));
    // A small document keeps every node.
    let small = parse("<a><b>x</b><c/></a>");
    assert_eq!(small.descendants().len(), 3);
}
