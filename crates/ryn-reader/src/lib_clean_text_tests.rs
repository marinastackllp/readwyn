//! The titles of the table of contents get the clean text rule (`docs/security.md`,
//! "Clean text").

use super::*;

#[test]
fn the_nav_titles_lose_their_hidden_characters() {
    let nav = "<html><body><nav epub:type=\"toc\"><ol>\
            <li><a href=\"one.xhtml\">Chapter &#x202E;1 retpahC</a></li>\
            <li><a href=\"two.xhtml\">Chapter&#x1B;[31m 2\nInjected &#x2066;line</a></li>\
            <li><a href=\"three.xhtml\">&#x200B;&#xFEFF;</a></li></ol></nav></body></html>";
    assert_eq!(
        nav_toc(nav),
        vec![
            ("one.xhtml".into(), "Chapter 1 retpahC".into(), 0),
            ("two.xhtml".into(), "Chapter[31m 2 Injected line".into(), 0),
            ("three.xhtml".into(), String::new(), 0),
        ]
    );
}

#[test]
fn the_ncx_titles_lose_their_hidden_characters() {
    let ncx = "<ncx><navMap><navPoint id=\"a\"><navLabel><text>&#x2067;Zoo&#x2069; Chapter</text></navLabel>\
            <content src=\"one.xhtml\"/></navPoint>\
            <navPoint id=\"b\"><navLabel><text>&#xE0043;&#xE0048;Chapter 2</text></navLabel>\
            <content src=\"two.xhtml\"/></navPoint></navMap></ncx>";
    assert_eq!(
        ncx_toc(ncx),
        vec![
            ("one.xhtml".into(), "Zoo Chapter".into(), 0),
            ("two.xhtml".into(), "Chapter 2".into(), 0),
        ]
    );
}
