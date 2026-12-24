use super::*;

fn attrs(pairs: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    pairs.iter().map(|(k, v)| (*k, v.to_string())).collect()
}

#[test]
fn the_types_and_classes_name_the_styles() {
    assert_eq!(
        style_of("article", &attrs(&[("epub:type", "z3998:poem")])),
        ["poetry"]
    );
    assert_eq!(
        style_of(
            "p",
            &attrs(&[("class", "epub-type-contains-word-z3998-signature")])
        ),
        ["signature"]
    );
    assert_eq!(style_of("table", &[]), ["table"]);
    assert_eq!(
        style_of("span", &attrs(&[("class", "sc")])),
        ["small capitals"]
    );
    assert!(style_of("p", &attrs(&[("class", "scene")])).is_empty());
    assert!(style_of("section", &attrs(&[("epub:type", "copyright-page")])).is_empty());
    assert_eq!(
        style_of("p", &attrs(&[("class", "text-right")])),
        ["right-aligned text"]
    );
}

fn book_of(chapters: &[(&str, &str)]) -> Vec<u8> {
    let mut files: Vec<(String, Vec<u8>)> = chapters
        .iter()
        .map(|(name, body)| {
            let page = format!("<html><body>{body}</body></html>");
            ((*name).to_owned(), page.into_bytes())
        })
        .collect();
    let package = r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><manifest>
<item id="a" href="table.xhtml" media-type="application/xhtml+xml"/>
<item id="b" href="list.xhtml" media-type="application/xhtml+xml"/></manifest>
<spine><itemref idref="a"/><itemref idref="b"/></spine></package>"#;
    let container = r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#;
    files.push(("book.opf".into(), package.into()));
    files.push(("META-INF/container.xml".into(), container.into()));
    ryn_fixtures::structure::archive(files)
}

#[test]
fn a_chapter_that_does_not_read_is_an_error_and_not_a_chapter_without_styles() {
    let table = ("table.xhtml", "<table><tr><td>1</td></tr></table>");
    let list = ("list.xhtml", "<ul><li>One</li></ul>");
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("book.epub");
    let described = |bytes: &[u8]| {
        std::fs::write(&path, bytes).expect("a book");
        describe(&path)
    };

    let mut bytes = book_of(&[table, list]);
    assert_eq!(
        described(&bytes),
        Ok(vec!["list".to_owned(), "table".to_owned()])
    );

    let name = bytes
        .windows(table.0.len())
        .position(|w| w == table.0.as_bytes());
    let data = name.expect("the entry") + table.0.len();
    bytes[data] = 0xFF;
    let damaged = described(&bytes).expect_err("a broken deflate stream");
    assert!(damaged.contains("table.xhtml"), "{damaged}");

    let missing = described(&book_of(&[list])).expect_err("no such entry");
    assert!(missing.contains("table.xhtml"), "{missing}");
}
