//! The limits of the reader against a hostile book: lookups of the spine by a map, a
//! table of contents of a bounded size and depth, a chapter that does not read, the style
//! sheets read once for the book, an image folder that takes only images, and one budget
//! for the notes of a chapter.

use super::*;

use std::io::Write;
use std::time::Duration;

use ryn_api::toc::MAX_TOC_DEPTH;

/// A manifest item of an XHTML document.
fn item(id: &str, href: &str) -> String {
    format!(r#"<item id="{id}" href="{href}" media-type="application/xhtml+xml"/>"#)
}

/// Writes an EPUB of `entries` (with the package file `c.opf`) into `dir`.
fn write_book(dir: &Path, entries: &[(String, Vec<u8>)]) -> PathBuf {
    let path = dir.join("book.epub");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("META-INF/container.xml", options).unwrap();
    zip.write_all(
        b"<container><rootfiles><rootfile full-path=\"c.opf\" \
          media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    )
    .unwrap();
    for (name, content) in entries {
        zip.start_file(name.as_str(), options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
    path
}

/// A package of the documents `hrefs` in spine order, then `missing` itemrefs of items
/// whose files the archive does not have, and the navigation document `nav.xhtml`.
fn package(hrefs: &[String], missing: usize) -> Vec<u8> {
    package_of(hrefs, missing, &[])
}

/// [`package`], with the documents `after` in the spine after the missing ones.
fn package_of(hrefs: &[String], missing: usize, after: &[String]) -> Vec<u8> {
    let mut manifest = String::from(
        r#"<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>"#,
    );
    let mut spine = String::new();
    for (i, href) in hrefs.iter().enumerate() {
        manifest.push_str(&item(&format!("d{i}"), href));
        spine.push_str(&format!("<itemref idref=\"d{i}\"/>"));
    }
    for i in 0..missing {
        manifest.push_str(&item(&format!("m{i}"), &format!("gone/m{i}.xhtml")));
        spine.push_str(&format!("<itemref idref=\"m{i}\"/>"));
    }
    for (i, href) in after.iter().enumerate() {
        manifest.push_str(&item(&format!("a{i}"), href));
        spine.push_str(&format!("<itemref idref=\"a{i}\"/>"));
    }
    let package = format!(
        "<package version=\"3.0\"><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    );
    package.into_bytes()
}

#[test]
fn a_spine_of_missing_documents_takes_lookups_not_walks() {
    // 1,000 chapters, then 10,000 itemrefs of missing files, then one last chapter. The
    // navigation document and the first chapter link to the last chapter.
    const CHAPTERS: usize = 1_000;
    const MISSING: usize = 10_000;
    let dir = tempfile::tempdir().unwrap();
    let hrefs: Vec<String> = (0..CHAPTERS).map(|i| format!("c{i}.xhtml")).collect();
    let mut entries = Vec::new();
    for (i, href) in hrefs.iter().enumerate() {
        let links = if i == 0 {
            "<a href=\"last.xhtml\">last</a>".repeat(500)
        } else {
            String::new()
        };
        let body = format!("<html><body><p>Chapter {i}.{links}</p></body></html>");
        entries.push((href.clone(), body.into_bytes()));
    }
    let package_bytes = package_of(&hrefs, MISSING, &["last.xhtml".to_owned()]);
    entries.push((
        "last.xhtml".to_owned(),
        b"<html><body><p>THE-LAST-CHAPTER</p></body></html>".to_vec(),
    ));
    let nav = format!(
        "<html><body><nav epub:type=\"toc\"><ol>{}</ol></nav></body></html>",
        "<li><a href=\"last.xhtml\">Last</a></li>".repeat(1_000)
    );
    entries.push(("nav.xhtml".to_owned(), nav.into_bytes()));
    entries.push(("c.opf".to_owned(), package_bytes));
    let book = write_book(dir.path(), &entries);

    let ((), spent) = ryn_test_rules::cpu::measure(|| {
        let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
        assert_eq!(doc.chapters().len(), CHAPTERS + MISSING + 1);
        let last = CHAPTERS + MISSING;
        assert_eq!(doc.chapter_index("last.xhtml"), Some(last));
        assert!(doc.toc().iter().all(|entry| entry.chapter as usize == last));
        for path in &doc.chapters()[CHAPTERS..CHAPTERS + 100] {
            assert_eq!(doc.chapter_index(path), None);
        }
        assert_eq!(doc.chapter_lengths().len(), CHAPTERS + MISSING + 1);
        doc.chapter(0).unwrap();
    });
    assert!(
        spent < Duration::from_secs(10),
        "the reader took {spent:?} of CPU time"
    );
}

#[test]
fn a_chapter_that_does_not_read_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let hrefs = vec!["a.xhtml".to_owned()];
    let entries = vec![
        ("c.opf".to_owned(), package(&hrefs, 1)),
        ("a.xhtml".to_owned(), b"<p>Text</p>".to_vec()),
    ];
    let book = write_book(dir.path(), &entries);
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
    assert_eq!(doc.chapters().len(), 2);
    let chapter = doc.chapter(1).unwrap();
    assert!(chapter.blocks.is_empty());
    assert_eq!(chapter.length, 0);
}

#[test]
fn the_table_of_contents_keeps_at_most_its_limit_of_entries() {
    let mut nav = String::from("<nav epub:type=\"toc\"><ol>");
    for i in 0..MAX_TOC_ENTRIES + 10 {
        nav.push_str(&format!("<li><a href=\"c.xhtml#e{i}\">E</a></li>"));
    }
    nav.push_str("</ol></nav>");
    assert_eq!(nav_toc(&nav).len(), MAX_TOC_ENTRIES);

    let mut ncx = String::from("<ncx><navMap>");
    for i in 0..MAX_TOC_ENTRIES + 10 {
        ncx.push_str(&format!(
            "<navPoint><navLabel><text>E</text></navLabel>\
             <content src=\"c.xhtml#e{i}\"/></navPoint>"
        ));
    }
    ncx.push_str("</navMap></ncx>");
    assert_eq!(ncx_toc(&ncx).len(), MAX_TOC_ENTRIES);
}

#[test]
fn a_deep_table_of_contents_keeps_its_deepest_entries_on_the_last_level() {
    let depth = 2 * MAX_TOC_DEPTH as usize;
    let mut ncx = String::from("<ncx><navMap>");
    for i in 0..depth {
        ncx.push_str(&format!(
            "<navPoint><navLabel><text>E{i}</text></navLabel><content src=\"c.xhtml#e{i}\"/>"
        ));
    }
    ncx.push_str(&"</navPoint>".repeat(depth));
    ncx.push_str("</navMap></ncx>");
    let entries = ncx_toc(&ncx);
    assert_eq!(entries.len(), depth);
    assert_eq!(entries[1].2, 1);
    assert!(entries.iter().all(|(_, _, level)| *level < MAX_TOC_DEPTH));
    assert_eq!(entries[depth - 1].2, MAX_TOC_DEPTH - 1);

    let mut nav = String::from("<nav epub:type=\"toc\">");
    for i in 0..depth {
        nav.push_str(&format!("<ol><li><a href=\"c.xhtml#e{i}\">E{i}</a>"));
    }
    nav.push_str(&"</li></ol>".repeat(depth));
    nav.push_str("</nav>");
    let entries = nav_toc(&nav);
    assert_eq!(entries.len(), depth);
    assert_eq!(entries[depth - 1].2, MAX_TOC_DEPTH - 1);
}

/// A book of `chapters` chapters that each link the style sheet `s.css`, and the image
/// `zero.png` of zeros in the first chapter.
fn styled_book(dir: &Path, chapters: usize) -> PathBuf {
    let hrefs: Vec<String> = (0..chapters).map(|i| format!("c{i}.xhtml")).collect();
    let mut entries = vec![("c.opf".to_owned(), package(&hrefs, 0))];
    for href in &hrefs {
        let body = "<html><head><link rel=\"stylesheet\" href=\"s.css\"/></head>\
                    <body><p class=\"x\">Text<img src=\"zero.png\" alt=\"z\"/></p></body></html>";
        entries.push((href.clone(), body.as_bytes().to_vec()));
    }
    entries.push(("s.css".to_owned(), b"p.x { text-indent: 2em }".to_vec()));
    entries.push(("zero.png".to_owned(), vec![0u8; 4096]));
    write_book(dir, &entries)
}

#[test]
fn a_style_sheet_is_read_once_for_the_book() {
    let dir = tempfile::tempdir().unwrap();
    let book = styled_book(dir.path(), 3);
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
    doc.chapter(0).unwrap();
    assert_eq!(
        doc.sheets.borrow().texts.get("s.css"),
        Some(&Some("p.x { text-indent: 2em }".to_owned()))
    );
    // A later chapter takes the kept text: a sheet that the archive no longer gives
    // would not read.
    doc.sheets.borrow_mut().texts.insert(
        "s.css".to_owned(),
        Some("p.x { text-indent: 3em }".to_owned()),
    );
    let budget = Cell::new(0);
    assert_eq!(
        doc.style_sheet("s.css", &budget).as_deref(),
        Some("p.x { text-indent: 3em }")
    );
}

#[test]
fn a_style_sheet_over_the_css_limit_is_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let hrefs = vec!["a.xhtml".to_owned()];
    let mut sheet = b"p { text-indent: 2em }".to_vec();
    sheet.resize(css::MAX_CSS_BYTES + 1, b' ');
    let entries = vec![
        ("c.opf".to_owned(), package(&hrefs, 0)),
        ("a.xhtml".to_owned(), b"<p>Text</p>".to_vec()),
        ("big.css".to_owned(), sheet),
    ];
    let book = write_book(dir.path(), &entries);
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
    let budget = Cell::new(MAX_CHAPTER_CSS_BYTES);
    assert_eq!(doc.style_sheet("big.css", &budget), None);
}

#[test]
fn bytes_that_are_no_image_do_not_go_into_the_image_folder() {
    let dir = tempfile::tempdir().unwrap();
    let book = styled_book(dir.path(), 1);
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&book, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert_eq!(doc.image("c0.xhtml", "zero.png", &budget), None);
    assert!(!images.join("zero.png").exists());
}

#[test]
fn the_notes_of_a_chapter_share_one_budget() {
    // 40,000 footnote references to one note whose 40,000 back links use all the steps
    // of a note on each render.
    let dir = tempfile::tempdir().unwrap();
    let hrefs = vec!["a.xhtml".to_owned(), "n.xhtml".to_owned()];
    let mut chapter = String::from("<html><body><p>Start");
    for i in 0..40_000 {
        chapter.push_str(&format!(
            "<a epub:type=\"noteref\" id=\"r{i}\" href=\"n.xhtml#n\">1</a>"
        ));
    }
    chapter.push_str("</p></body></html>");
    let mut note = String::from("<html><body><div id=\"n\">");
    for _ in 0..40_000 {
        note.push_str("<a role=\"doc-backlink\" href=\"a.xhtml#r0\">x</a>");
    }
    note.push_str(" tail</div></body></html>");
    let entries = vec![
        ("c.opf".to_owned(), package(&hrefs, 0)),
        ("a.xhtml".to_owned(), chapter.into_bytes()),
        ("n.xhtml".to_owned(), note.into_bytes()),
    ];
    let book = write_book(dir.path(), &entries);
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
    let (chapter, spent) = ryn_test_rules::cpu::measure(|| doc.chapter(0));
    chapter.unwrap();
    assert!(
        spent < Duration::from_secs(10),
        "the chapter took {spent:?} of CPU time"
    );
    let spent = Cell::new(0);
    assert_eq!(doc.footnote("a.xhtml", "n.xhtml#n", None, &spent), None);
}
