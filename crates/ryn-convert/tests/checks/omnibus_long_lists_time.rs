//! "Split into books…" and "Merge into one book…" stay linear in the size of a book with
//! long lists: many links to footnotes in one file, a long table of contents in one file,
//! a long manifest with a long table of contents or a long spine, and a manifest that
//! writes its file names in another case than the archive. Each lookup by an ID or a path
//! uses a map (`docs/security.md`).

use std::io::Write;
use std::time::Duration;

use ryn_convert::ConvertError;
use ryn_convert::omnibus::{
    MergeBook, MergeOptions, NewBook, SplitOptions, SplitPart, merge, outline, split,
};

/// The CPU time (`ryn_test_rules::cpu`) that one split, merge, or outline may take. A
/// run under nextest took 3.3 s to 15.4 s of CPU time for each book of these tests (the
/// merge of 80,000 entries the most, 2026-12-18), so the budget is about ten times the
/// most. A quadratic run takes many times the budget.
const TIME_LIMIT: Duration = Duration::from_secs(150);

const CONTAINER: &str = "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

const START: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Start</title></head><body><p>The start of the book.</p></body></html>";

/// An EPUB with `mimetype`, the container, and `files`, all stored.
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

/// The package document of an EPUB 3 book with `manifest` and `spine`.
fn opf(title: &str, manifest: &str, spine: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"uid\">urn:uuid:{title}</dc:identifier><dc:title>{title}</dc:title><dc:language>en</dc:language><meta property=\"dcterms:modified\">2026-01-01T00:00:00Z</meta></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
}

/// A navigation document whose table of contents has the entries `links` (href, label).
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

/// Runs `work` on a thread, and gives its result if it took less than `TIME_LIMIT` of CPU
/// time. Over it, the test fails with `what`: the quadratic work that the test rules out.
fn within<T: Send + 'static>(
    what: &str,
    work: impl FnOnce() -> Result<T, ConvertError> + Send + 'static,
) -> Result<T, ConvertError> {
    ryn_test_rules::cpu::within_on_stack(64 * 1024 * 1024, TIME_LIMIT, what, work)
}

#[test]
fn sec_a_split_of_one_file_with_many_links_to_footnotes_ends_in_time() {
    const NOTES: usize = 100_000;
    let mut html = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Two Novels</title></head><body><h1 id=\"p1\">One</h1><p>The first novel.</p><h1 id=\"p2\">Two</h1>\n",
    );
    for k in 0..NOTES {
        html.push_str(&format!(
            "<p>Words of the story<a href=\"#n{k:06}\">{k}</a></p>\n"
        ));
    }
    html.push_str("<div>\n");
    for k in 0..NOTES {
        html.push_str(&format!("<p id=\"n{k:06}\">A note.</p>\n"));
    }
    html.push_str("</div></body></html>");
    let manifest = "<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/><item id=\"book\" href=\"book.xhtml\" media-type=\"application/xhtml+xml\"/>";
    let toc = ["p1", "p2"]
        .iter()
        .map(|id| (format!("book.xhtml#{id}"), id.to_string()));
    let epub = epub(vec![
        (
            "OEBPS/content.opf".into(),
            opf("Two Novels", manifest, "<itemref idref=\"book\"/>").into_bytes(),
        ),
        ("OEBPS/nav.xhtml".into(), nav(toc).into_bytes()),
        ("OEBPS/book.xhtml".into(), html.into_bytes()),
    ]);
    let options = SplitOptions {
        parts: vec![
            SplitPart {
                entry: 0,
                book: new_book("One", "urn:uuid:1"),
            },
            SplitPart {
                entry: 1,
                book: new_book("Two", "urn:uuid:2"),
            },
        ],
    };
    // Over the budget, each link to a footnote searches the whole document for its ID.
    let result = within(
        &format!("the split of a one-file book with {NOTES} footnotes"),
        move || split(&epub, &options),
    );
    assert_eq!(
        result.unwrap().len(),
        2,
        "the split gives one book for each checked entry"
    );
}

#[test]
fn sec_a_merge_with_a_long_table_of_contents_in_one_file_ends_in_time() {
    const ENTRIES: usize = 80_000;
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
    let books = vec![
        MergeBook {
            epub: book("Small", 1),
            title: "Small".into(),
            cover: None,
        },
        MergeBook {
            epub: book("Dictionary", ENTRIES),
            title: "Dictionary".into(),
            cover: None,
        },
    ];
    let options = MergeOptions {
        book: new_book("Both", "urn:uuid:3"),
        cover: None,
        cover_pages: false,
    };
    // Over the budget, each entry decodes and searches the whole document for its ID.
    let result = within(
        &format!("the merge of a one-file book with {ENTRIES} entries in its table of contents"),
        move || merge(&books, &options),
    );
    assert!(!result.unwrap().is_empty(), "the merge gives a book");
}

#[test]
fn sec_the_outline_of_a_long_manifest_and_a_long_table_of_contents_ends_in_time() {
    const ITEMS: usize = 50_000;
    const ENTRIES: usize = 50_000;
    let mut manifest = String::from(
        "<item id=\"start\" href=\"text/start.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n",
    );
    for k in 0..ITEMS {
        manifest.push_str(&format!(
            "<item id=\"c{k:06}\" href=\"text/chapter-of-the-long-book-{k:06}.xhtml\" media-type=\"application/xhtml+xml\"/>\n"
        ));
    }
    // Each entry names a chapter file that the manifest does not list.
    let toc = (0..ENTRIES).map(|k| {
        (
            "text/chapter-of-the-long-book-999999.xhtml".to_owned(),
            format!("Chapter {k}"),
        )
    });
    let epub = epub(vec![
        (
            "OEBPS/content.opf".into(),
            opf("Long Book", &manifest, "<itemref idref=\"start\"/>").into_bytes(),
        ),
        ("OEBPS/nav.xhtml".into(), nav(toc).into_bytes()),
        ("OEBPS/text/start.xhtml".into(), START.as_bytes().to_vec()),
    ]);
    // Over the budget, each entry walks the whole manifest to find its item.
    let result = within(
        &format!(
            "the outline of a book with {ITEMS} manifest items and {ENTRIES} entries in its table of contents"
        ),
        move || outline(&epub),
    );
    assert_eq!(
        result.unwrap().entries.len(),
        ENTRIES,
        "the split sheet lists each entry of the table of contents"
    );
}

/// A PNG of one pixel.
const PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, b'I', b'H', b'D', b'R', 0, 0, 0,
    1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89, 0, 0, 0, 0x0D, b'I', b'D', b'A', b'T',
    0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0, 0x1F, 0, 0x05, 0x00, 0x01, 0xFF, 0x89, 0x99, 0x3D,
    0x1D, 0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
];

#[test]
fn sec_the_outline_of_a_long_manifest_and_a_long_spine_ends_in_time() {
    const ITEMS: usize = 100_000;
    const SPINE: usize = 100_000;
    // A picture book: the manifest lists `ITEMS` pages, and the spine names the last page
    // `SPINE` times.
    let mut manifest = String::new();
    for k in 0..ITEMS {
        manifest.push_str(&format!(
            "<item id=\"page{k:06}\" href=\"page.png\" media-type=\"image/png\"/>\n"
        ));
    }
    let last = ITEMS - 1;
    let spine = format!("<itemref idref=\"page{last:06}\"/>\n").repeat(SPINE);
    let epub = epub(vec![
        (
            "OEBPS/content.opf".into(),
            opf("Pictures", &manifest, &spine).into_bytes(),
        ),
        ("OEBPS/page.png".into(), PNG.to_vec()),
    ]);
    // Over the budget, each spine entry walks the whole manifest to find its item.
    let result = within(
        &format!("the outline of a book with {ITEMS} manifest items and {SPINE} spine entries"),
        move || outline(&epub),
    );
    assert_eq!(
        result.unwrap().entries.len(),
        0,
        "the book has no table of contents, so the split sheet lists no entry"
    );
}

#[test]
fn sec_the_outline_of_a_manifest_in_another_case_than_the_archive_ends_in_time() {
    const PICTURES: usize = 60_000;
    // Each picture with a capital letter in the manifest where the archive has a small
    // one, as a book made on a file system that ignores case can have.
    let mut manifest = String::from(
        "<item id=\"start\" href=\"start.xhtml\" media-type=\"application/xhtml+xml\"/>\n",
    );
    for k in 0..PICTURES {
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
    files.extend((0..PICTURES).map(|k| {
        (
            format!("OEBPS/images/illustration-of-the-chapter-number-{k:05}.png"),
            Vec::new(),
        )
    }));
    let epub = epub(files);
    // Over the budget, each item walks every file of the archive.
    let result = within(
        &format!(
            "the outline of a book with {PICTURES} pictures whose manifest names differ in case from the archive"
        ),
        move || outline(&epub),
    );
    assert_eq!(
        result.unwrap().entries.len(),
        0,
        "the book has no table of contents, so the split sheet lists no entry"
    );
}
