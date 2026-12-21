//! The outline of a split marks the entries that point to a front page: the cover, the
//! title page, or the dedication, as the guide of the package or the landmarks of the
//! navigation document name them. The split sheet never checks such an entry when it
//! opens (`docs/conversion/epub-merge-split.md`, "Split").

use std::io::{Cursor, Write};

use super::*;

const CONTAINER: &str = r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

fn page(title: &str, body: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>{title}</title></head><body>{body}</body></html>"#
    )
    .into_bytes()
}

/// An EPUB 3 book with a cover page, a title page, a dedication, and two chapters. The
/// landmarks name the cover and the title page; the guide names the dedication and the
/// cover. The contents list each page; the second chapter starts in the file of the
/// dedication, after it.
fn book() -> Vec<u8> {
    let opf = r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:front</dc:identifier><dc:title>Front pages</dc:title><dc:language>en</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="cover" href="text/cover.xhtml" media-type="application/xhtml+xml"/><item id="title" href="text/title.xhtml" media-type="application/xhtml+xml"/><item id="ded" href="text/dedication.xhtml" media-type="application/xhtml+xml"/><item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="cover"/><itemref idref="title"/><itemref idref="ded"/><itemref idref="c1"/></spine><guide><reference type="cover" title="Cover" href="text/cover.xhtml"/><reference type="dedication" title="Dedication" href="text/dedication.xhtml#ded"/><reference type="text" title="Start" href="text/ch1.xhtml"/></guide></package>"#;
    let nav = r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body><nav epub:type="toc"><ol><li><a href="text/cover.xhtml">Cover</a></li><li><a href="text/title.xhtml#top">Title page</a><ol><li><a href="text/title.xhtml#half">Half title</a></li></ol></li><li><a href="text/dedication.xhtml#ded">Dedication</a></li><li><a href="text/ch1.xhtml">Chapter One</a></li><li><a href="text/dedication.xhtml#two">Chapter Two</a></li></ol></nav><nav epub:type="landmarks" hidden=""><ol><li><a epub:type="cover" href="text/cover.xhtml">Cover</a></li><li><a epub:type="titlepage" href="text/title.xhtml">Title page</a></li><li><a epub:type="bodymatter" href="text/ch1.xhtml">Start</a></li></ol></nav></body></html>"#;
    let files: [(&str, Vec<u8>); 8] = [
        ("mimetype", b"application/epub+zip".to_vec()),
        ("META-INF/container.xml", CONTAINER.as_bytes().to_vec()),
        ("OEBPS/content.opf", opf.as_bytes().to_vec()),
        ("OEBPS/nav.xhtml", nav.as_bytes().to_vec()),
        ("OEBPS/text/cover.xhtml", page("Cover", "<p>The cover.</p>")),
        (
            "OEBPS/text/title.xhtml",
            page(
                "Title page",
                r#"<h1 id="top">Front pages</h1><p id="half">A half title.</p>"#,
            ),
        ),
        (
            "OEBPS/text/dedication.xhtml",
            page(
                "Dedication",
                r#"<p id="ded">To my mother.</p><h1 id="two">Chapter Two</h1><p>The second chapter.</p>"#,
            ),
        ),
        (
            "OEBPS/text/ch1.xhtml",
            page(
                "Chapter One",
                "<h1>Chapter One</h1><p>The first chapter.</p>",
            ),
        ),
    ];
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in files {
        zip.start_file(name, stored).unwrap();
        zip.write_all(&data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn the_outline_marks_the_entries_of_the_cover_the_title_page_and_the_dedication() {
    let outline = outline(&book()).unwrap();
    let front: Vec<(&str, bool)> = outline
        .entries
        .iter()
        .map(|e| (e.label.as_str(), e.front_page))
        .collect();
    assert_eq!(
        front,
        [
            // The landmarks and the guide name the cover.
            ("Cover", true),
            // The landmark names the title page without a fragment: the entry at the
            // start of its document is the title page.
            ("Title page", true),
            // An entry later in the document of the title page is no front page.
            ("Half title", false),
            // The guide names the dedication with its fragment.
            ("Dedication", true),
            // "bodymatter" and "text" are no front page.
            ("Chapter One", false),
            // A chapter in the file of the dedication, at another place, is no front page.
            ("Chapter Two", false),
        ]
    );
}
