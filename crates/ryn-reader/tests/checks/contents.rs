use crate::book::open;
use ryn_fixtures::plain_book::epub;

const NAV: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><title>Contents</title></head>
<body>
<nav epub:type="toc" id="toc">
<h1>Contents</h1>
<ol>
<li><a href="intro.xhtml">Introduction</a></li>
<li><span>Part One</span>
<ol>
<li><a href="ch1.xhtml">Chapter 1</a></li>
<li><a href="ch2.xhtml">Chapter 2</a></li>
</ol>
</li>
</ol>
</nav>
</body>
</html>"#;

#[test]
fn a_part_heading_without_a_link_is_the_parent_of_its_chapters() {
    let chapter = "<html><body><p>Text.</p></body></html>";
    let (_dir, doc) = open(&epub(&[
        ("nav.xhtml", NAV),
        ("intro.xhtml", chapter),
        ("ch1.xhtml", chapter),
        ("ch2.xhtml", chapter),
    ]));
    assert_eq!(doc.chapters().len(), 3);
    let path_of_chapter_1 = ryn_api::toc::chapter_path(doc.toc(), 1, 0).unwrap();
    assert_eq!(path_of_chapter_1, "Part One · Chapter 1");
    let entries: Vec<(&str, u32, u32)> = doc
        .toc()
        .iter()
        .map(|e| (e.title.as_str(), e.depth, e.chapter))
        .collect();
    assert_eq!(
        entries,
        [
            ("Introduction", 0, 0),
            ("Part One", 0, 1),
            ("Chapter 1", 1, 1),
            ("Chapter 2", 1, 2)
        ]
    );
}
