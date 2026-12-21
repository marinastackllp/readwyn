use super::*;
use std::cell::RefCell;

#[test]
fn sec_duplicate_stylesheet_links_are_read_and_added_once() {
    // A sheet of many selectors: each comma-separated selector becomes one rule.
    let mut sheet = "p,".repeat(5_000);
    sheet.push_str("p{font-style:italic}");

    let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let style_sheet = |href: &str| -> Option<String> {
        calls.borrow_mut().push(href.to_owned());
        Some(sheet.clone())
    };
    let link = |_: &str| -> Option<LinkTarget> { None };
    let footnote = |_: &str, _: Option<&str>| -> Option<String> { None };
    let image = |_: &str| -> Option<ImageInfo> { None };
    let resolver = Resolver {
        style_sheet: &style_sheet,
        link: &link,
        footnote: &footnote,
        image: &image,
    };

    let mut html = String::from("<html><head><title>T</title>");
    for _ in 0..40 {
        html.push_str(r#"<link rel="stylesheet" type="text/css" href="s.css"/>"#);
    }
    html.push_str("</head><body><p>Text</p></body></html>");

    let blocks = build_chapter(&html, &resolver).blocks;

    let italic = blocks.iter().any(|b| match b {
        RenderBlock::Text(t) => t.inlines.iter().any(|i| match i {
            Inline::Text(run) => run.style.italic && run.text.contains("Text"),
            Inline::LineBreak => false,
        }),
        _ => false,
    });
    assert!(italic, "the linked sheet must still apply: {blocks:?}");

    let count = calls
        .borrow()
        .iter()
        .filter(|h| h.as_str() == "s.css")
        .count();
    assert_eq!(
        count, 1,
        "40 links to the same sheet read and added it {count} times; each read adds \
         every selector of the sheet as a new rule again, without a limit"
    );
}
