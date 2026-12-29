use std::io::{Cursor, Write};

use super::*;

fn book() -> Vec<u8> {
    let files = [
        (
            "META-INF/container.xml",
            r#"<container><rootfiles><rootfile full-path="c.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        ),
        (
            "c.opf",
            r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:old</dc:identifier><dc:title>Old</dc:title><dc:language>en</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="a" href="a.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="a"/></spine></package>"#,
        ),
        (
            "nav.xhtml",
            r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol><li><a href="a.xhtml">One</a></li><li><a href="a.xhtml#two">Two</a><ol><li><a href="a.xhtml#later">Later</a></li></ol></li></ol></nav></body></html>"#,
        ),
        (
            "a.xhtml",
            r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>t</title></head><body><p>First text.</p><div><h2><a name="two"></a>Two</h2><p>Second text.</p><p><a name="later">Later text.</a></p></div></body></html>"#,
        ),
    ];
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn parts(entries: &[usize]) -> SplitOptions {
    let part = |&entry| SplitPart {
        entry,
        book: NewBook {
            title: format!("Part {entry}"),
            authors: vec!["An Author".into()],
            series: None,
            uid: format!("urn:uuid:{entry}"),
        },
    };
    SplitOptions {
        parts: entries.iter().map(part).collect(),
    }
}

fn words(epub: &[u8]) -> String {
    let source = Source::read(epub).unwrap();
    let page = |(_, item): (_, &SourceItem)| {
        ChapterText::parse(&decode_text_file(source.data(&item.full).unwrap())).text()
    };
    source.spine_items().into_iter().map(page).collect()
}

#[test]
fn a_book_is_cut_at_an_old_anchor() {
    let outline = outline(&book()).unwrap();
    assert!(outline.entries.iter().all(|e| e.splittable));
    let books = split(&book(), &parts(&[0, 1])).unwrap();
    assert_eq!(words(&books[0]), "First text.");
    assert_eq!(words(&books[1]), "Two Second text. Later text.");
    let alone = split(&book(), &parts(&[1])).unwrap();
    assert_eq!(words(&alone[0]), "Two Second text. Later text.");
    let source = Source::read(&alone[0]).unwrap();
    let mut entries = Vec::new();
    flatten(&source.toc, 0, &mut entries);
    let targets: Vec<Option<&str>> = entries
        .iter()
        .map(|(e, _)| source.split_href(&e.href).1)
        .collect();
    assert_eq!(targets, [Some("two"), Some("later")]);

    let turned = split(&book(), &parts(&[1, 0])).unwrap();
    assert_eq!(turned, [books[1].clone(), books[0].clone()]);
}

#[test]
fn a_repeated_anchor_name_in_deep_nesting_scans_in_linear_time() {
    let page = |size: usize| {
        let anchors = r#"<a name="two"></a>"#.repeat(size);
        format!("<body>{}{anchors}</body>", "<div>".repeat(size))
    };
    ryn_test_rules::cpu::assert_linear("the scan of the anchors", 200, page, |html| {
        assert_eq!(scan(&html, &HashSet::from(["two"])).ids.len(), 1);
    });
}
