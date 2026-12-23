use super::*;

#[test]
fn positions_on_a_space_move_to_the_next_character() {
    let chars: Vec<char> = "ab cd".chars().collect();
    assert_eq!(normalize(&chars, 2), 3);
    assert_eq!(normalize(&chars, 1), 1);
    assert_eq!(normalize(&chars, 5), 5);
}

#[test]
fn mobi_links_and_named_anchors_become_positions() {
    let chapter = mobi_document(
        "<p><a filepos=0000000040>Go</a> and <a href=\"#n\">there</a></p><p><a id=\"ryn-fp40\"></a>Target <a name=\"n\">named</a></p>",
    );
    let chars: Vec<char> = chapter.text().chars().collect();
    assert_eq!(chapter.text(), "Go and there Target named");
    assert_eq!(links_in(&chapter, &chars), vec![(0, 13), (7, 20)]);
}

#[test]
fn plain_text_folds_whitespace() {
    assert_eq!(plain_text("  a\r\n\r\nb <c> &  "), "a b <c> &");
}

#[test]
fn reads_the_toc_of_a_nav_document_and_of_an_ncx() {
    let nav = "<nav epub:type=\"toc\"><ol><li><a href=\"a.xhtml\">One<br/>day</a><ol><li><a href=\"a.xhtml#x\">Two\n x</a></li></ol></li></ol></nav><nav epub:type=\"landmarks\"><a href=\"b\">No</a></nav>";
    assert_eq!(
        nav_toc(nav),
        vec![
            ("One day".into(), "a.xhtml".into()),
            ("Two x".into(), "a.xhtml#x".into())
        ]
    );
    let ncx = "<ncx><navMap><navPoint><navLabel><text>One</text></navLabel><content src=\"a.xhtml\"/><navPoint><navLabel><text>Two</text></navLabel><content src=\"b.xhtml\"/></navPoint></navPoint></navMap></ncx>";
    assert_eq!(
        ncx_toc(ncx),
        vec![
            ("One".into(), "a.xhtml".into()),
            ("Two".into(), "b.xhtml".into())
        ]
    );
}
