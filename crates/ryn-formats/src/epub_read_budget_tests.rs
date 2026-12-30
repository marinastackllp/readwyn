use super::*;

use crate::test_zip::{break_checksums, file_of, set_declared_size, stored_zip};

const BROKEN: &[u8] = b"BROKEN-ENTRY-MARKER";

fn item(id: &str, href: &str) -> String {
    format!(r#"<item id="{id}" href="{href}" media-type="application/xhtml+xml"/>"#)
}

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
    let file = file_of(&book(10, 1_000, true));
    assert!(matches!(
        extract_text_within(file.path(), 5_000),
        Err(FormatError::Unsupported(_))
    ));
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
    let text = extract_text_within(file.path(), 100).unwrap();
    assert!(text.contains("THE-FIRST-ROOM"), "{text}");
}

#[test]
fn the_overlay_of_each_spine_document_is_found_by_a_lookup() {
    const CHAPTERS: usize = 60;
    const REPEATS_FOR_EACH_CHAPTER: usize = 4;
    let book = |chapters: usize| {
        let mut manifest = String::new();
        let mut spine = String::new();
        for i in 0..chapters {
            manifest.push_str(&format!(
                "<item id=\"m{i}\" href=\"mo/c{i}.smil\" media-type=\"application/smil+xml\"/>\
                 <item id=\"c{i}\" href=\"text/c{i}.xhtml\" media-type=\"application/xhtml+xml\" \
                 media-overlay=\"m{i}\"/>"
            ));
            spine.push_str(&format!("<itemref idref=\"c{i}\"/>"));
        }
        let last = chapters - 1;
        spine.push_str(
            &format!("<itemref idref=\"c{last}\"/>").repeat(REPEATS_FOR_EACH_CHAPTER * chapters),
        );
        let opf = format!(
            "<package version=\"3.0\"><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
        );
        let zip = stored_zip(&[("OPS/content.opf".to_owned(), opf.into_bytes())]);
        (chapters, Book::from_bytes(zip).unwrap())
    };
    let (small, large) = (book(CHAPTERS), book(4 * CHAPTERS));
    ryn_test_rules::cpu::assert_linear(
        "the overlays of many itemrefs of many chapters",
        CHAPTERS,
        |chapters| if chapters == CHAPTERS { &small } else { &large },
        |(chapters, book)| {
            let overlays = book.overlay_files();
            assert_eq!(overlays.len(), chapters * (1 + REPEATS_FOR_EACH_CHAPTER));
            let last = chapters - 1;
            for (at, chapter) in [(0, 0), (last, last), (overlays.len() - 1, last)] {
                assert_eq!(overlays[at], format!("OPS/mo/c{chapter}.smil"));
            }
        },
    );
}
