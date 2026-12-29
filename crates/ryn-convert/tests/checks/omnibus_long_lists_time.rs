use std::io::Write;

use ryn_convert::omnibus::{MergeBook, MergeOptions, NewBook, merge, outline};
use ryn_test_rules::cpu::assert_linear;

const CONTAINER: &str = "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

const START: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Start</title></head><body><p>The start of the book.</p></body></html>";

fn epub(files: Vec<(String, Vec<u8>)>) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(CONTAINER.as_bytes()).unwrap();
    for (name, data) in files {
        zip.start_file(name, stored).unwrap();
        zip.write_all(&data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn opf(title: &str, manifest: &str, spine: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"uid\">urn:uuid:{title}</dc:identifier><dc:title>{title}</dc:title><dc:language>en</dc:language><meta property=\"dcterms:modified\">2026-01-01T00:00:00Z</meta></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
}

fn nav(links: impl Iterator<Item = (String, String)>) -> String {
    let mut nav = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>Contents</title></head><body><nav epub:type=\"toc\"><ol>\n",
    );
    for (href, label) in links {
        nav.push_str(&format!("<li><a href=\"{href}\">{label}</a></li>\n"));
    }
    nav.push_str("</ol></nav></body></html>");
    nav
}

fn new_book(title: &str, uid: &str) -> NewBook {
    NewBook {
        title: title.into(),
        authors: vec!["Ann Author".into()],
        series: None,
        uid: uid.into(),
    }
}

#[test]
fn sec_a_merge_with_a_long_table_of_contents_in_one_file_ends_in_time() {
    fn book(title: &str, sections: usize) -> Vec<u8> {
        let mut html = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{title}</title></head><body>\n"
        );
        for k in 0..sections {
            html.push_str(&format!(
                "<h2 id=\"s{k:06}\">Entry {k}</h2><p>Words of the entry.</p>\n"
            ));
        }
        html.push_str("</body></html>");
        let toc = (0..sections).map(|k| (format!("book.xhtml#s{k:06}"), format!("Entry {k}")));
        let manifest = "<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/><item id=\"book\" href=\"book.xhtml\" media-type=\"application/xhtml+xml\"/>";
        epub(vec![
            (
                "OEBPS/content.opf".into(),
                opf(title, manifest, "<itemref idref=\"book\"/>").into_bytes(),
            ),
            ("OEBPS/nav.xhtml".into(), nav(toc).into_bytes()),
            ("OEBPS/book.xhtml".into(), html.into_bytes()),
        ])
    }
    let options = MergeOptions {
        book: new_book("Both", "urn:uuid:3"),
        cover: None,
        cover_pages: false,
    };
    assert_linear(
        "the merge of a one-file book with entries in its table of contents",
        500,
        |entries| {
            [("Small", 1), ("Dictionary", entries)].map(|(title, sections)| MergeBook {
                epub: book(title, sections),
                title: title.into(),
                cover: None,
            })
        },
        |books| assert!(!merge(&books, &options).unwrap().is_empty()),
    );
}

fn book_with_many_items_and_entries(size: usize) -> Vec<u8> {
    let mut manifest = String::from(
        "<item id=\"start\" href=\"text/start.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n",
    );
    for k in 0..size {
        manifest.push_str(&format!(
            "<item id=\"c{k:06}\" href=\"text/chapter-of-the-long-book-{k:06}.xhtml\" media-type=\"application/xhtml+xml\"/>\n"
        ));
    }
    let toc = (0..size).map(|k| {
        (
            "text/chapter-of-the-long-book-999999.xhtml".to_owned(),
            format!("Chapter {k}"),
        )
    });
    epub(vec![
        (
            "OEBPS/content.opf".into(),
            opf("Long Book", &manifest, "<itemref idref=\"start\"/>").into_bytes(),
        ),
        ("OEBPS/nav.xhtml".into(), nav(toc).into_bytes()),
        ("OEBPS/text/start.xhtml".into(), START.as_bytes().to_vec()),
    ])
}

#[test]
fn sec_the_outline_of_a_long_manifest_and_a_long_table_of_contents_ends_in_time() {
    assert_linear(
        "the outline of a book with many manifest items and as many entries in its table of contents",
        500,
        |size| (size, book_with_many_items_and_entries(size)),
        |(size, epub)| assert_eq!(outline(&epub).unwrap().entries.len(), size),
    );
}

fn book_of_pictures_in_another_case(size: usize) -> Vec<u8> {
    let mut manifest = String::from(
        "<item id=\"start\" href=\"start.xhtml\" media-type=\"application/xhtml+xml\"/>\n",
    );
    for k in 0..size {
        manifest.push_str(&format!(
            "<item id=\"img{k:05}\" href=\"images/Illustration-of-the-chapter-number-{k:05}.png\" media-type=\"image/png\"/>\n"
        ));
    }
    let mut files = vec![
        (
            "OEBPS/content.opf".to_owned(),
            opf("Illustrated", &manifest, "<itemref idref=\"start\"/>").into_bytes(),
        ),
        ("OEBPS/start.xhtml".to_owned(), START.as_bytes().to_vec()),
    ];
    files.extend((0..size).map(|k| {
        (
            format!("OEBPS/images/illustration-of-the-chapter-number-{k:05}.png"),
            Vec::new(),
        )
    }));
    epub(files)
}

#[test]
fn sec_the_outline_of_a_manifest_in_another_case_than_the_archive_ends_in_time() {
    assert_linear(
        "the outline of a book whose manifest names differ in case from the archive",
        500,
        book_of_pictures_in_another_case,
        |epub| assert_eq!(outline(&epub).unwrap().entries.len(), 0),
    );
}
