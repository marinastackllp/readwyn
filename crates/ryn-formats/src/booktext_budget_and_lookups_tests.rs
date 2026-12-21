//! The limits of the text of a book against a hostile file: the documents that fail
//! count against the budget, a path that the book does not have is found by a lookup, the
//! page list keeps a bounded number of short labels, and the notes of a chapter share
//! one budget of work.

use super::*;

use std::time::Duration;

use crate::test_zip::{break_checksums, file_of, stored_zip};

/// A manifest item of an XHTML document.
fn item(id: &str, href: &str) -> String {
    format!(r#"<item id="{id}" href="{href}" media-type="application/xhtml+xml"/>"#)
}

/// A package of the documents `hrefs` in spine order, and `missing` itemrefs of items
/// whose files the archive does not have, after them.
fn package(hrefs: &[String], missing: usize) -> String {
    let mut manifest = String::new();
    let mut spine = String::new();
    for (i, href) in hrefs.iter().enumerate() {
        manifest.push_str(&item(&format!("d{i}"), href));
        spine.push_str(&format!("<itemref idref=\"d{i}\"/>"));
    }
    for i in 0..missing {
        manifest.push_str(&item(&format!("m{i}"), &format!("gone/m{i}.xhtml")));
        spine.push_str(&format!("<itemref idref=\"m{i}\"/>"));
    }
    format!(
        "<package version=\"3.0\"><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
}

#[test]
fn the_documents_that_fail_count_against_the_budget() {
    const BROKEN: &[u8] = b"BROKEN-DOCUMENT-MARKER";
    let hrefs: Vec<String> = (0..10).map(|i| format!("b{i}.xhtml")).collect();
    let mut entries = vec![(
        "OPS/content.opf".to_owned(),
        package(&hrefs, 0).into_bytes(),
    )];
    for href in &hrefs {
        let mut document = b"<html><body><p>".to_vec();
        document.resize(900, b'x');
        document.extend_from_slice(BROKEN);
        document.extend_from_slice(b"</p></body></html>");
        entries.push((format!("OPS/{href}"), document));
    }
    let mut bytes = stored_zip(&entries);
    break_checksums(&mut bytes, BROKEN);
    let file = file_of(&bytes);
    let documents: Vec<String> = hrefs.iter().map(|h| format!("OPS/{h}")).collect();
    // Ten reads of about 940 bytes that each fail: without a charge for a failed read,
    // they cost nothing.
    assert!(matches!(
        parse_documents_within(file.path(), &documents, false, 5_000),
        Err(FormatError::Unsupported(_))
    ));
    // The control: with room for all of them, the failed documents are left out.
    let parsed = parse_documents_within(file.path(), &documents, false, 100_000).unwrap();
    assert!(parsed.is_empty());
}

#[test]
fn a_path_that_the_book_does_not_have_is_a_lookup() {
    // 2,000 documents, then 40,000 spine entries whose files are missing. A comparison of
    // each missing path with each document makes each lookup 2,000 comparisons in NFC.
    const DOCUMENTS: usize = 2_000;
    const MISSING: usize = 40_000;
    let hrefs: Vec<String> = (0..DOCUMENTS).map(|i| format!("text/c{i}.xhtml")).collect();
    let mut entries = vec![(
        "OPS/content.opf".to_owned(),
        package(&hrefs, MISSING).into_bytes(),
    )];
    for (i, href) in hrefs.iter().enumerate() {
        let document = format!("<html><body><p>Chapter {i}.</p></body></html>");
        entries.push((format!("OPS/{href}"), document.into_bytes()));
    }
    let file = file_of(&stored_zip(&entries));
    let text = BookText::open_for_reading(file.path()).unwrap();
    assert_eq!(text.spine().len(), DOCUMENTS + MISSING);
    let (found, spent) = ryn_test_rules::cpu::measure(|| {
        text.spine()
            .iter()
            .filter(|path| text.chapter_path(path).is_some())
            .count()
    });
    eprintln!("the lookups took {spent:?} of CPU time");
    assert_eq!(found, DOCUMENTS);
    assert!(
        spent < Duration::from_secs(5),
        "the lookups took {spent:?} of CPU time"
    );
}

#[test]
fn a_path_in_another_form_or_case_still_finds_its_document() {
    let hrefs = vec![
        "text/Caf\u{e9}.xhtml".to_owned(),
        "text/Two.xhtml".to_owned(),
    ];
    let mut entries = vec![(
        "OPS/content.opf".to_owned(),
        package(&hrefs, 0).into_bytes(),
    )];
    for href in &hrefs {
        entries.push((format!("OPS/{href}"), b"<p>Text.</p>".to_vec()));
    }
    let file = file_of(&stored_zip(&entries));
    let text = BookText::open_for_reading(file.path()).unwrap();
    assert_eq!(
        text.chapter_path("OPS/text/Cafe\u{301}.xhtml"),
        Some("OPS/text/Caf\u{e9}.xhtml")
    );
    assert_eq!(
        text.chapter_path("ops/TEXT/two.xhtml"),
        Some("OPS/text/Two.xhtml")
    );
    assert_eq!(text.chapter_path("OPS/text/Three.xhtml"), None);
}

#[test]
fn the_page_list_keeps_at_most_its_limit_of_short_labels() {
    let label = "x".repeat(150);
    let mut nav = String::from("<nav epub:type=\"page-list\"><ol>");
    for i in 0..MAX_PAGE_LIST + 10 {
        nav.push_str(&format!("<li><a href=\"c.xhtml#p{i}\">{label}</a></li>"));
    }
    nav.push_str("</ol></nav>");
    let pages = nav_page_list(&nav);
    assert_eq!(pages.len(), MAX_PAGE_LIST);
    assert!(
        pages
            .iter()
            .all(|(_, label)| label.chars().count() == MAX_PAGE_LABEL)
    );

    let mut ncx = String::from("<ncx><pageList>");
    for i in 0..MAX_PAGE_LIST + 10 {
        ncx.push_str(&format!(
            "<pageTarget><navLabel><text>{label}</text></navLabel>\
             <content src=\"c.xhtml#p{i}\"/></pageTarget>"
        ));
    }
    ncx.push_str("</pageList></ncx>");
    let pages = ncx_page_list(&ncx);
    assert_eq!(pages.len(), MAX_PAGE_LIST);
    assert!(
        pages
            .iter()
            .all(|(_, label)| label.chars().count() == MAX_PAGE_LABEL)
    );
}

#[test]
fn the_notes_of_one_caller_share_its_steps() {
    // A note that leaves out many back links uses all of its steps on each render.
    let mut html = String::from("<body><div id=\"n\">");
    for _ in 0..40_000 {
        html.push_str("<a role=\"doc-backlink\" href=\"#r\">x</a>");
    }
    html.push_str(" tail</div></body>");
    let chapter = ChapterText::parse_for_reading(&html);
    let mut steps = 3 * NOTE_STEPS;
    let mut renders = 0;
    while steps > 0 && renders < 10 {
        chapter.note_within("n", Some("r0"), &mut steps);
        renders += 1;
    }
    assert_eq!(steps, 0, "each render takes the steps that it used");
    assert_eq!(renders, 3);
    assert_eq!(chapter.note_within("n", Some("r0"), &mut steps), None);
    // A plain note takes a few steps and gives its text.
    let note = "<aside epub:type=\"footnote\" id=\"m\"><p>A short note.</p></aside>";
    let plain = ChapterText::parse_for_reading(note);
    let mut steps = 1_000;
    assert_eq!(
        plain.note_within("m", None, &mut steps).as_deref(),
        Some("A short note.")
    );
    assert!(steps < 1_000);
}
