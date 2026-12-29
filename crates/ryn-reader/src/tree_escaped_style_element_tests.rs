use crate::test_tree::{built, text, texts};

#[test]
fn an_escaped_child_selector_of_a_style_element_is_not_a_rule_for_every_paragraph() {
    let built = built(
        "<html><head><style>div.answers &gt; p { display: none; }</style></head><body>\
         <p>It was a bright cold day in April.</p>\
         <div class=\"answers\"><p>Answer: thirteen.</p></div></body></html>",
    );
    let shown: Vec<String> = texts(&built.blocks).into_iter().map(text).collect();
    assert_eq!(shown, ["It was a bright cold day in April."]);
}
