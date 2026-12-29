use super::*;
use crate::test_book::Book;
use crate::test_tree::{runs, texts};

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
    assert_eq!(
        bookmark_text(&format!("1 {}", "字".repeat(300))),
        format!("1 {}", "字".repeat(BOOKMARK_TEXT - 2)),
        "an early space is no end for a text without word spaces"
    );
    assert_eq!(bookmark_text(""), "");
}

#[test]
fn the_nav_toc_gives_titles_and_depths() {
    let nav = "<html><body><nav epub:type=\"landmarks\"><ol><li><a href=\"x.xhtml\">Skip</a></li></ol></nav>\
            <nav epub:type=\"toc\"><h1>Contents</h1><ol><li><a href=\"one.xhtml\">One</a>\
            <ol><li><a href=\"one.xhtml#s1\">  Part\n A </a></li></ol></li><li><a href=\"two.xhtml\">Two</a></li></ol></nav></body></html>";
    assert_eq!(
        nav_toc(nav, MAX_TOC_ENTRIES),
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
            <li><a href=\"end.xhtml\">End</a> <span>(short)</span></li></ol></nav>\
            <ol><li><span>No contents</span><a href=\"other.xhtml\"></a></li></ol>";
    assert_eq!(
        nav_toc(nav, MAX_TOC_ENTRIES),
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
    let toc = nav_toc(nav, MAX_TOC_ENTRIES);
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
        nav_toc(nav, MAX_TOC_ENTRIES),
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
        ncx_toc(ncx, MAX_TOC_ENTRIES),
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
        ncx_toc(ncx, MAX_TOC_ENTRIES),
        vec![
            ("a.xhtml".into(), "Chapter 1".into(), 0),
            ("b.xhtml".into(), "Tom and Jerry".into(), 0),
        ]
    );
}

#[test]
fn a_contents_entry_and_a_note_reference_go_to_an_old_anchor() {
    let book = Book::open(&[
        (
            "nav.xhtml",
            "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body><nav epub:type=\"toc\"><ol>\
             <li><a href=\"a.xhtml#ch2\">Two</a></li></ol></nav></body></html>",
        ),
        (
            "a.xhtml",
            "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body><h2>One</h2>\
             <h2><a name=\"ch2\"></a>Two</h2>\
             <p>See<a name=\"ref1\" epub:type=\"noteref\" href=\"#note1\">1</a></p>\
             <p><a name=\"note1\" href=\"#ref1\">1</a> The note.</p></body></html>",
        ),
    ]);
    let doc = &book.doc;
    let offsets: Vec<u32> = doc.toc().iter().map(|e| e.offset).collect();
    assert_eq!(offsets, [4]);
    let chapter = doc.chapter(0).unwrap();
    let note = texts(&chapter.blocks)
        .into_iter()
        .flat_map(runs)
        .find_map(|run| run.link.as_ref()?.footnote.clone());
    assert_eq!(note.as_deref(), Some("The note."));
}

const GOOD_PNG: &[u8; 24] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01";

fn book_with_bad_entries() -> Book {
    let mut bytes = ryn_fixtures::plain_book::epub(&[
        (
            "a.xhtml",
            b"<html><body><p>Text</p></body></html>".as_slice(),
        ),
        ("good.png", GOOD_PNG),
        ("bad.png", b"BROKEN-IMAGE-MARKER-A"),
        ("bad.css", b"BROKEN-SHEET-MARKER-A"),
    ]);
    for marker in [&b"BROKEN-IMAGE-MARKER-A"[..], &b"BROKEN-SHEET-MARKER-A"[..]] {
        let at = bytes
            .windows(marker.len())
            .position(|window| window == marker)
            .unwrap();
        bytes[at + marker.len() - 1] = b'B';
    }
    Book::of(&bytes)
}

#[test]
fn a_failed_read_takes_the_most_that_a_read_can_decompress() {
    let book = book_with_bad_entries();
    let doc = &book.doc;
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
    let book = book_with_bad_entries();
    let doc = &book.doc;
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
    let mut book = book_with_bad_entries();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let size = GOOD_PNG.len() as u64;
    fs::create_dir(book.images()).unwrap();
    fs::write(book.images().join("old"), b"1234567").unwrap();
    book.doc.limits.image_bytes = 7 + size - 1;
    for _ in 0..3 {
        assert_eq!(book.doc.image("a.xhtml", "good.png", &budget), None);
    }
    assert_eq!(budget.get(), MAX_CHAPTER_IMAGE_BYTES - size, "one read");
    assert_eq!(book.image_files(), 1);

    book.open_again();
    book.doc.limits.image_bytes = 7 + size;
    let info = book.doc.image("a.xhtml", "good.png", &budget).unwrap();
    assert!(info.path.is_file());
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
