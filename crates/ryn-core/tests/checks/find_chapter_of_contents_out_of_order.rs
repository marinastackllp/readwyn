//! Find in the book names the chapter of a match by the table-of-contents entry that holds
//! it, also when the contents are not in reading order. In a book whose contents list a front-matter page last ("Copyright"),
//! a match in the last chapter must not be named "Copyright".

#[path = "../support/mod.rs"]
mod support;

use std::io::Write;

use ryn_api::calls::*;
use support::Env;

/// An EPUB 3 whose spine is the copyright page, then two chapters, and whose table of
/// contents lists the two chapters first and the copyright page last.
fn epub() -> Vec<u8> {
    let files: [(&str, String); 7] = [
        ("mimetype", "application/epub+zip".to_owned()),
        (
            "META-INF/container.xml",
            "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>".to_owned(),
        ),
        (
            "OEBPS/content.opf",
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\">\
<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
<dc:identifier id=\"uid\">urn:uuid:5f0c3a4e-8d1b-4c2a-9e47-0b7d3c1a2f10</dc:identifier>\
<dc:title>The Lighthouse Ledger</dc:title><dc:creator>Wren Aldous</dc:creator>\
<dc:language>en</dc:language><meta property=\"dcterms:modified\">2026-01-01T00:00:00Z</meta>\
</metadata><manifest>\
<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\
<item id=\"copyright\" href=\"copyright.xhtml\" media-type=\"application/xhtml+xml\"/>\
<item id=\"one\" href=\"one.xhtml\" media-type=\"application/xhtml+xml\"/>\
<item id=\"two\" href=\"two.xhtml\" media-type=\"application/xhtml+xml\"/>\
</manifest><spine><itemref idref=\"copyright\"/><itemref idref=\"one\"/><itemref idref=\"two\"/></spine></package>"
                .to_owned(),
        ),
        (
            "OEBPS/nav.xhtml",
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>Contents</title></head><body>\
<nav epub:type=\"toc\"><h1>Contents</h1><ol>\
<li><a href=\"one.xhtml\">The Keeper</a></li>\
<li><a href=\"two.xhtml\">The Storm</a></li>\
<li><a href=\"copyright.xhtml\">Copyright</a></li>\
</ol></nav></body></html>"
                .to_owned(),
        ),
        ("OEBPS/copyright.xhtml", page("Copyright", "Copyright 2026 by Wren Aldous. All rights reserved.")),
        ("OEBPS/one.xhtml", page("The Keeper", "The keeper climbed the stairs every evening and lit the great lamp above the bay.")),
        ("OEBPS/two.xhtml", page("The Storm", "The storm came over the headland at night, and the rainfall drummed on the glass of the lantern room.")),
    ];
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, content) in files {
        let method = if name == "mimetype" {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        };
        zip.start_file(
            name,
            zip::write::SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn page(title: &str, text: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{title}</title></head><body><h1>{title}</h1><p>{text}</p></body></html>"
    )
}

#[test]
fn a_match_names_its_chapter_when_the_contents_list_a_page_last() {
    let env = Env::new();
    let lib = env.core.create_library("Library").unwrap().id;
    let file = env.dir.path().join("ledger.epub");
    std::fs::write(&file, epub()).unwrap();
    let report = env.core.add_books(&lib, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    let book = report.added[0];

    let reader = env.core.open_reader(&lib, book).unwrap();
    assert_eq!(
        reader.chapters.len(),
        3,
        "the copyright page and two chapters"
    );
    // The reader's own top bar names the chapter of a place by the entry that holds it.
    assert_eq!(
        ryn_api::reading_place::chapter_path(&reader.toc, 2, 0).as_deref(),
        Some("The Storm")
    );

    let search = env.core.search_book(&lib, book, "rainfall").unwrap();
    assert_eq!(search.matches.len(), 1, "{search:?}");
    assert_eq!(
        search.matches[0].chapter, 2,
        "the match is in \"The Storm\""
    );
    let contexts = env
        .core
        .match_contexts(&lib, book, &search.matches)
        .unwrap();
    assert_eq!(
        contexts[0].chapter_title.as_deref(),
        Some("The Storm"),
        "the row of the match in the chapter \"The Storm\" names another chapter"
    );
}
