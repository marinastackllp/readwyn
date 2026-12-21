use super::*;

/// The heap bytes that the tree keeps: the capacity of each `Vec` and `String`.
fn tree_bytes(element: &Element) -> usize {
    let mut total = element.name.capacity();
    total += element.attrs.capacity() * std::mem::size_of::<(String, String)>();
    for (name, value) in &element.attrs {
        total += name.capacity() + value.capacity();
    }
    total += element.children.capacity() * std::mem::size_of::<Node>();
    for child in &element.children {
        match child {
            Node::Element(e) => total += tree_bytes(e),
            Node::Text(text) => total += text.capacity(),
        }
    }
    total
}

#[test]
fn sec_parse_document_tree_memory_is_bounded_by_input() {
    // 4 MB of `<a/>`: one million empty elements. A real package file of an EPUB has some
    // thousand elements at most.
    let src = "<a/>".repeat(1_000_000);
    let tree = parse_document(&src);
    let bytes = tree_bytes(&tree);
    let limit = 8 * src.len();
    assert!(
        bytes <= limit,
        "the tree of a {} byte input keeps {} heap bytes ({}x the input), more than {} \
         (8x): parse_document has no limit on the number of elements",
        src.len(),
        bytes,
        bytes / src.len(),
        limit
    );
}
