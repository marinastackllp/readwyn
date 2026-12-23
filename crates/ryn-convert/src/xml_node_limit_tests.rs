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
    assert_eq!(ol.elements().count(), (MAX_NODES - 1).div_ceil(2));
    let small = parse("<a><b>x</b><c/></a>");
    assert_eq!(small.descendants().len(), 3);
}
