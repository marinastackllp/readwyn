use super::*;

use std::time::Duration;

#[test]
fn sec_the_split_of_a_deep_document_with_a_page_break_ends_in_time() {
    // Four times as many are below `html::MAX_DEPTH` (1,024).
    const LEVELS: usize = 250;
    let element = |name: &str, children| {
        let mut element = Element::new(name);
        element.children = children;
        Node::Element(element)
    };
    ryn_test_rules::cpu::within_on_stack(
        512 * 1024 * 1024,
        Duration::from_secs(5),
        "the split of a deep document at its page breaks",
        move || {
            ryn_test_rules::cpu::assert_linear(
                "the split of a deep document at its page breaks",
                LEVELS,
                |levels| {
                    let mut inner = vec![element("b", Vec::new()); 4 * levels];
                    inner.push(element("p", vec![Node::Text("x".to_owned())]));
                    inner.push(Node::Element(Element {
                        name: "pagebreak".to_owned(),
                        start_safe: true,
                        ..Element::default()
                    }));
                    inner.push(element("p", vec![Node::Text("y".to_owned())]));
                    (0..levels).fold(inner, |children, _| vec![element("div", children)])
                },
                |nodes| {
                    assert_eq!(
                        html::split(nodes, &split_kind).len(),
                        2,
                        "the one page break splits the document into two parts"
                    );
                },
            );
        },
    );
}
