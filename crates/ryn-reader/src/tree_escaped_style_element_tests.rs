//! The CSS of a `style` element of an XHTML chapter can have references (`&gt;` for the
//! `>` of a child selector). The reader decodes them before it reads the rules, so a
//! `;` of a reference does not cut a selector.

use super::*;

fn no_style_sheet(_: &str) -> Option<String> {
    None
}

fn no_link(_: &str) -> Option<LinkTarget> {
    None
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<String> {
    None
}

fn no_image(_: &str) -> Option<ImageInfo> {
    None
}

fn visible_text(html: &str) -> String {
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &no_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    let mut out = String::new();
    for block in build_chapter(html, &resolver).blocks {
        if let RenderBlock::Text(text) = block {
            for inline in &text.inlines {
                if let Inline::Text(run) = inline {
                    out.push_str(&run.text);
                }
            }
            out.push('\n');
        }
    }
    out
}

#[test]
fn an_escaped_child_selector_of_a_style_element_is_not_a_rule_for_every_paragraph() {
    let text = visible_text(
        "<html><head><style>div.answers &gt; p { display: none; }</style></head><body>\
         <p>It was a bright cold day in April.</p>\
         <div class=\"answers\"><p>Answer: thirteen.</p></div></body></html>",
    );
    assert!(
        text.contains("It was a bright cold day in April."),
        "the rule `div.answers &gt; p` hides every paragraph: the reader cut the selector \
         at the `;` of `&gt;`. The reader shows only:\n{text}"
    );
}
