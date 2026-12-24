use super::*;

#[test]
fn the_text_of_a_bookmark_is_one_line_of_whole_words() {
    assert_eq!(bookmark_text("  Two  hours\nlater. "), "Two hours later.");
    let long = "word ".repeat(80);
    let text = bookmark_text(&long);
    assert!(text.chars().count() <= BOOKMARK_TEXT);
    assert!(text.ends_with("word"), "{text}");
    assert_eq!(
        bookmark_text(&"字".repeat(300)).chars().count(),
        BOOKMARK_TEXT
    );
    assert_eq!(bookmark_text(""), "");
}

#[test]
fn the_text_of_a_bookmark_without_word_spaces_keeps_its_length() {
    let text = bookmark_text(&format!("1 {}", "字".repeat(300)));
    assert_eq!(text, format!("1 {}", "字".repeat(BOOKMARK_TEXT - 2)));
}

#[test]
fn the_nav_toc_gives_titles_and_depths() {
    let nav = "<html><body><nav epub:type=\"landmarks\"><ol><li><a href=\"x.xhtml\">Skip</a></li></ol></nav>\
            <nav epub:type=\"toc\"><h1>Contents</h1><ol><li><a href=\"one.xhtml\">One</a>\
            <ol><li><a href=\"one.xhtml#s1\">  Part\n A </a></li></ol></li><li><a href=\"two.xhtml\">Two</a></li></ol></nav></body></html>";
    assert_eq!(
        nav_toc(nav),
        vec![
            ("one.xhtml".into(), "One".into(), 0),
            ("one.xhtml#s1".into(), "Part A".into(), 1),
            ("two.xhtml".into(), "Two".into(), 0),
        ]
    );
}

#[test]
fn a_heading_without_a_link_in_the_nav_toc_goes_to_its_first_link() {
    let nav = "<nav epub:type=\"toc\"><ol><li><a href=\"intro.xhtml\">Introduction</a></li>\
            <li><span>Part <i>One</i></span><ol><li><span>Book 1</span><ol>\
            <li><a href=\"ch1.xhtml\"><span>Chapter 1</span></a></li></ol></li>\
            <li><a href=\"ch2.xhtml\">Chapter 2</a></li></ol></li>\
            <li><span>Notes</span></li><li><span>Empty part</span><ol></ol></li>\
            <li><a href=\"end.xhtml\">End</a> <span>(short)</span></li></ol></nav>";
    assert_eq!(
        nav_toc(nav),
        vec![
            ("intro.xhtml".into(), "Introduction".into(), 0),
            ("ch1.xhtml".into(), "Part One".into(), 0),
            ("ch1.xhtml".into(), "Book 1".into(), 1),
            ("ch1.xhtml".into(), "Chapter 1".into(), 2),
            ("ch2.xhtml".into(), "Chapter 2".into(), 1),
            ("end.xhtml".into(), "End".into(), 0),
        ]
    );
}

#[test]
fn a_heading_with_a_span_in_it_keeps_all_its_text() {
    let nav = "<nav epub:type=\"toc\"><ol><li><span><span class=\"num\">Part I</span> The Beginning</span>\
            <ol><li><a href=\"ch1.xhtml\">One</a></li></ol></li>\
            <li><span>P<span class=\"sc\">ART <span>TW</span></span>O</span><ol><li><a href=\"ch2.xhtml\">Two</a></li></ol></li>\
            <li><span><span>Open</span><ol><li><a href=\"ch3.xhtml\">Three</a></li></ol></li>\
            <li><span>Part IV</span><ol><li><a href=\"ch4.xhtml\">Four</a></li></ol></li></ol></nav>";
    let toc = nav_toc(nav);
    for entry in [
        ("ch1.xhtml", "Part I The Beginning", 0),
        ("ch1.xhtml", "One", 1),
        ("ch2.xhtml", "PART TWO", 0),
        ("ch3.xhtml", "Three", 1),
        ("ch4.xhtml", "Part IV", 0),
    ] {
        let entry = (entry.0.to_owned(), entry.1.to_owned(), entry.2);
        assert!(toc.contains(&entry), "{entry:?} in {toc:?}");
    }
}

#[test]
fn a_line_break_in_a_title_of_the_nav_toc_keeps_its_words_apart() {
    let nav = "<nav epub:type=\"toc\"><ol><li><span>Part I<br></br>The Sea</span><ol>\
            <li><a href=\"ch1.xhtml\">Chapter 1<br/>The Boy</a></li></ol></li></ol></nav>";
    assert_eq!(
        nav_toc(nav),
        vec![
            ("ch1.xhtml".into(), "Part I The Sea".into(), 0),
            ("ch1.xhtml".into(), "Chapter 1 The Boy".into(), 1),
        ]
    );
}

#[test]
fn the_ncx_toc_gives_titles_and_depths() {
    let ncx = "<ncx><navMap><navPoint id=\"a\"><navLabel><text>One</text></navLabel><content src=\"one.xhtml\"/>\
            <navPoint id=\"b\"><navLabel><text>Inner</text></navLabel><content src=\"one.xhtml#x\"/></navPoint></navPoint>\
            <navPoint id=\"c\"><navLabel><text>Two</text></navLabel><content src=\"two.xhtml\"/></navPoint></navMap></ncx>";
    assert_eq!(
        ncx_toc(ncx),
        vec![
            ("one.xhtml".into(), "One".into(), 0),
            ("one.xhtml#x".into(), "Inner".into(), 1),
            ("two.xhtml".into(), "Two".into(), 0),
        ]
    );
}

#[test]
fn a_label_of_the_ncx_toc_keeps_each_part_of_its_text() {
    let ncx = "<ncx><navMap><navPoint><navLabel><text>\n<![CDATA[Chapter 1]]>\n</text></navLabel><content src=\"a.xhtml\"/></navPoint>\
            <navPoint><navLabel><text>Tom <!-- x --> and Jerry</text></navLabel><navLabel><text>Tom et Jerry</text></navLabel><content src=\"b.xhtml\"/></navPoint></navMap></ncx>";
    assert_eq!(
        ncx_toc(ncx),
        vec![
            ("a.xhtml".into(), "Chapter 1".into(), 0),
            ("b.xhtml".into(), "Tom and Jerry".into(), 0),
        ]
    );
}

#[test]
fn a_contents_entry_and_a_note_reference_go_to_an_old_anchor() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.epub");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let entries = [
        (
            "META-INF/container.xml",
            "<container><rootfiles><rootfile full-path=\"c.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "c.opf",
            "<package version=\"3.0\"><manifest><item id=\"n\" href=\"nav.xhtml\" properties=\"nav\" media-type=\"application/xhtml+xml\"/><item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"a\"/></spine></package>",
        ),
        (
            "nav.xhtml",
            "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body><nav epub:type=\"toc\"><ol><li><a href=\"a.xhtml#ch2\">Two</a></li></ol></nav></body></html>",
        ),
        (
            "a.xhtml",
            "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body><h2>One</h2><h2><a name=\"ch2\"></a>Two</h2><p>See<a name=\"ref1\" epub:type=\"noteref\" href=\"#note1\">1</a></p><p><a name=\"note1\" href=\"#ref1\">1</a> The note.</p></body></html>",
        ),
    ];
    for (name, content) in entries {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    let doc = ReaderDoc::open(&path, dir.path()).unwrap();
    let offsets: Vec<u32> = doc.toc().iter().map(|e| e.offset).collect();
    assert_eq!(offsets, [4]);
    let chapter = doc.chapter(0).unwrap();
    let note = chapter.blocks.iter().find_map(|block| match block {
        ryn_api::RenderBlock::Text(block) => block.inlines.iter().find_map(|run| match run {
            ryn_api::Inline::Text(run) => run.link.as_ref()?.footnote.clone(),
            _ => None,
        }),
        _ => None,
    });
    assert_eq!(note.as_deref(), Some("The note."));
}

const GOOD_PNG: &[u8; 24] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01";

fn book_with_bad_entries(dir: &Path) -> PathBuf {
    use std::io::Write;
    let path = dir.join("bad.epub");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries: [(&str, &[u8]); 6] = [
        (
            "META-INF/container.xml",
            b"<container><rootfiles><rootfile full-path=\"c.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "c.opf",
            b"<package><manifest><item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"a\"/></spine></package>",
        ),
        ("a.xhtml", b"<html><body><p>Text</p></body></html>"),
        ("good.png", GOOD_PNG),
        ("bad.png", b"BROKEN-IMAGE-MARKER-A"),
        ("bad.css", b"BROKEN-SHEET-MARKER-A"),
    ];
    for (name, content) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
    let mut bytes = fs::read(&path).unwrap();
    for marker in [&b"BROKEN-IMAGE-MARKER-A"[..], &b"BROKEN-SHEET-MARKER-A"[..]] {
        let at = bytes
            .windows(marker.len())
            .position(|window| window == marker)
            .unwrap();
        bytes[at + marker.len() - 1] = b'B';
    }
    fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn a_failed_read_takes_the_most_that_a_read_can_decompress() {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_bad_entries(dir.path());
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();

    let budget = Cell::new(10 * FAILED_READ_COST);
    assert_eq!(
        doc.read_charged("bad.css", u64::MAX, &budget).unwrap(),
        None
    );
    assert_eq!(budget.get(), 9 * FAILED_READ_COST);
    assert_eq!(
        doc.read_charged("missing.css", u64::MAX, &budget).unwrap(),
        None
    );
    assert_eq!(
        budget.get(),
        9 * FAILED_READ_COST,
        "a missing entry costs nothing"
    );
    assert_eq!(
        doc.read_charged("good.png", u64::MAX, &budget)
            .unwrap()
            .as_deref(),
        Some(&GOOD_PNG[..])
    );
    assert_eq!(budget.get(), 9 * FAILED_READ_COST - 24);
}

#[test]
fn images_that_fail_to_read_use_up_the_budget_of_the_chapter() {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_bad_entries(dir.path());
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();

    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    for src in ["bad.png", "BAD.png", "Bad.png", "bAd.png"] {
        assert_eq!(doc.image("a.xhtml", src, &budget), None);
    }
    assert_eq!(budget.get(), MAX_CHAPTER_IMAGE_BYTES - FAILED_READ_COST);
    let spent = Cell::new(0);
    assert_eq!(doc.image("a.xhtml", "good.png", &spent), None);
    let next = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert!(doc.image("a.xhtml", "good.png", &next).is_some());
}

#[test]
fn a_full_image_folder_takes_no_new_image() {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_bad_entries(dir.path());
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&book, &images).unwrap();

    doc.write_room.set(Some(10));
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert_eq!(doc.image("a.xhtml", "good.png", &budget), None);
    assert_eq!(folder_files(&images), 0);
    assert_eq!(doc.write_room.get(), Some(10));

    let other = ReaderDoc::open(&book, &images).unwrap();
    other.write_room.set(Some(24));
    let info = other.image("a.xhtml", "good.png", &budget).unwrap();
    assert!(info.path.is_file());
    assert_eq!(other.write_room.get(), Some(0));
}

#[test]
fn the_room_of_the_image_folder_counts_the_files_that_it_holds() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a"), [0u8; 7]).unwrap();
    fs::write(dir.path().join("b"), [0u8; 5]).unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    assert_eq!(folder_size(dir.path()), 12);
    assert_eq!(folder_size(&dir.path().join("none")), 0);
}

#[test]
fn links_with_a_scheme_leave_the_book() {
    assert!(leaves_the_book("https://example.com/a"));
    assert!(leaves_the_book("mailto:a@b"));
    assert!(!leaves_the_book("text/a.xhtml#x:y"));
    assert!(!leaves_the_book("#n1"));
}
