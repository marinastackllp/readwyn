use super::*;

#[test]
fn a_document_of_more_nodes_keeps_the_first_ones() {
    let src = "<ol><li>1</li><li>2</li><li>3</li><li>4</li></ol>";
    for (max_nodes, items, text) in [(9, 4, "1234"), (8, 4, "123"), (7, 3, "123"), (1, 0, "")] {
        let tree = parse_within(src, max_nodes);
        let ol = tree.find("ol").expect("the list");
        assert_eq!(ol.elements().count(), items, "a limit of {max_nodes} nodes");
        assert_eq!(ol.text(), text, "a limit of {max_nodes} nodes");
    }
}
