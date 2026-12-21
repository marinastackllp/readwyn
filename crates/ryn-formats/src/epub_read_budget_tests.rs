//! The reads of an entry against a budget (`Book::read_entry_charged`), and the budget of
//! the text of a book: a read that fails costs what it decompressed, and an entry that its
//! header puts over the limit costs nothing.

use super::*;

use crate::test_zip::{break_checksums, file_of, set_declared_size, stored_zip};

/// The bytes of an entry whose read fails: its checksum is broken.
const BROKEN: &[u8] = b"BROKEN-ENTRY-MARKER";

/// A manifest item of an XHTML document.
fn item(id: &str, href: &str) -> String {
    format!(r#"<item id="{id}" href="{href}" media-type="application/xhtml+xml"/>"#)
}

/// A book whose spine is `first.xhtml`, then `count` documents `b{i}.xhtml` of `size`
/// bytes each. `broken` documents hold [`BROKEN`] and fail their read.
fn book(count: usize, size: usize, broken: bool) -> Vec<u8> {
    let mut manifest = item("first", "first.xhtml");
    let mut spine = String::from("<itemref idref=\"first\"/>");
    let mut entries = vec![(
        "OPS/first.xhtml".to_owned(),
        b"<html><body><p>THE-FIRST-ROOM</p></body></html>".to_vec(),
    )];
    for i in 0..count {
        manifest.push_str(&item(&format!("b{i}"), &format!("b{i}.xhtml")));
        spine.push_str(&format!("<itemref idref=\"b{i}\"/>"));
        let mut document = b"<html><body><p>".to_vec();
        document.resize(size - BROKEN.len() - 18, b'x');
        if broken {
            document.extend_from_slice(BROKEN);
        } else {
            document.resize(document.len() + BROKEN.len(), b'y');
        }
        document.extend_from_slice(b"</p></body></html>");
        entries.push((format!("OPS/b{i}.xhtml"), document));
    }
    let opf = format!(
        "<package version=\"3.0\"><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    );
    entries.insert(0, ("OPS/content.opf".to_owned(), opf.into_bytes()));
    let mut bytes = stored_zip(&entries);
    if broken {
        break_checksums(&mut bytes, BROKEN);
    }
    bytes
}

#[test]
fn an_entry_that_its_header_puts_over_the_limit_costs_nothing() {
    let mut bytes = book(1, 1_000, false);
    set_declared_size(&mut bytes, "OPS/b0.xhtml", 0x2000_0000);
    let file = file_of(&bytes);
    let mut book = Book::open(file.path()).unwrap();
    let mut budget = ReadBudget::new(10_000);
    assert!(matches!(
        book.read_entry_charged("OPS/b0.xhtml", MAX_ENTRY_SIZE, &mut budget),
        Err(FormatError::Unsupported(_))
    ));
    assert_eq!(
        budget.spent(),
        0,
        "the header refused the entry before a read"
    );
    assert!(!budget.is_spent());
}

#[test]
fn a_read_that_fails_takes_what_it_decompressed() {
    let file = file_of(&book(1, 1_000, true));
    let mut book = Book::open(file.path()).unwrap();
    let mut budget = ReadBudget::new(10_000);
    assert!(
        book.read_entry_charged("OPS/b0.xhtml", MAX_ENTRY_SIZE, &mut budget)
            .is_err()
    );
    assert_eq!(budget.spent(), 1_000);
    assert_eq!(budget.left(), 9_000);
    // A missing entry costs nothing.
    assert!(matches!(
        book.read_entry_charged("OPS/none.xhtml", MAX_ENTRY_SIZE, &mut budget),
        Ok(None)
    ));
    assert_eq!(budget.spent(), 1_000);
}

#[test]
fn a_read_past_the_budget_stops_one_byte_after_it() {
    let file = file_of(&book(1, 1_000, false));
    let mut book = Book::open(file.path()).unwrap();
    let mut budget = ReadBudget::new(400);
    assert!(
        book.read_entry_charged("OPS/b0.xhtml", MAX_ENTRY_SIZE, &mut budget)
            .is_err()
    );
    assert_eq!(budget.spent(), 401);
    assert!(budget.is_spent());
    assert_eq!(budget.left(), 0);
}

#[test]
fn the_documents_that_fail_count_against_the_text_of_the_book() {
    // Ten documents of 1,000 bytes that each fail after their whole read. Without a
    // charge for a failed read, they cost nothing, and a book of many large ones makes
    // the import decompress gigabytes.
    let file = file_of(&book(10, 1_000, true));
    assert!(matches!(
        extract_text_within(file.path(), 5_000),
        Err(FormatError::Unsupported(_))
    ));
    // The control: with room for all of them, the book gives the text of the document
    // that reads.
    let text = extract_text_within(file.path(), 100_000).unwrap();
    assert!(text.contains("THE-FIRST-ROOM"), "{text}");
}

#[test]
fn the_documents_that_their_headers_put_over_the_limit_are_skipped_for_free() {
    let mut bytes = book(10, 1_000, false);
    for i in 0..10 {
        set_declared_size(&mut bytes, &format!("OPS/b{i}.xhtml"), 0x2000_0000);
    }
    let file = file_of(&bytes);
    // A budget that only the first document fits in: the others cost nothing.
    let text = extract_text_within(file.path(), 100).unwrap();
    assert!(text.contains("THE-FIRST-ROOM"), "{text}");
}

#[test]
fn the_overlay_of_each_spine_document_is_found_by_a_lookup() {
    // 50,000 chapters, each with its own overlay, whose items come before the chapters.
    // A search of the manifest for each spine document compares about 3.75 x 10^9 paths.
    const CHAPTERS: usize = 50_000;
    let mut manifest = String::new();
    for i in 0..CHAPTERS {
        manifest.push_str(&format!(
            "<item id=\"m{i}\" href=\"mo/c{i}-mo.smil\" media-type=\"application/smil+xml\"/>"
        ));
    }
    let mut spine = String::new();
    for i in 0..CHAPTERS {
        manifest.push_str(&format!(
            "<item id=\"c{i}\" href=\"text/c{i}.xhtml\" media-type=\"application/xhtml+xml\" \
             media-overlay=\"m{i}\"/>"
        ));
        spine.push_str(&format!("<itemref idref=\"c{i}\"/>"));
    }
    let opf = format!(
        "<package version=\"3.0\"><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    );
    let file = file_of(&stored_zip(&[(
        "OPS/content.opf".to_owned(),
        opf.into_bytes(),
    )]));
    let book = Book::open(file.path()).unwrap();
    let (overlays, spent) = ryn_test_rules::cpu::measure(|| book.overlay_files());
    eprintln!("the overlays took {spent:?} of CPU time");
    assert_eq!(overlays.len(), CHAPTERS);
    assert_eq!(
        overlays[CHAPTERS - 1],
        format!("OPS/mo/c{}-mo.smil", CHAPTERS - 1)
    );
    assert!(
        spent < std::time::Duration::from_secs(5),
        "the overlays took {spent:?} of CPU time"
    );
}
