use super::*;

use crate::test_zip::{break_checksums, file_of, stored_zip};

fn item(id: &str, href: &str) -> String {
    format!(r#"<item id="{id}" href="{href}" media-type="application/xhtml+xml"/>"#)
}

fn package(hrefs: &[String]) -> String {
    let mut manifest = String::new();
    let mut spine = String::new();
    for (i, href) in hrefs.iter().enumerate() {
        manifest.push_str(&item(&format!("d{i}"), href));
        spine.push_str(&format!("<itemref idref=\"d{i}\"/>"));
    }
    format!(
        "<package version=\"3.0\"><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
}

#[test]
fn the_documents_that_fail_count_against_the_budget() {
    const BROKEN: &[u8] = b"BROKEN-DOCUMENT-MARKER";
    let hrefs: Vec<String> = (0..10).map(|i| format!("b{i}.xhtml")).collect();
    let mut entries = vec![("OPS/content.opf".to_owned(), package(&hrefs).into_bytes())];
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
    let open = || Book::open_entries(file.path());
    let documents: Vec<String> = hrefs.iter().map(|h| format!("OPS/{h}")).collect();
    assert!(matches!(
        parse_documents(&open, &documents, false, 5_000),
        Err(FormatError::Unsupported(_))
    ));
    let parsed = parse_documents(&open, &documents, false, 100_000).unwrap();
    assert!(parsed.is_empty());
}

#[test]
fn a_path_that_the_book_does_not_have_is_a_lookup() {
    const PATHS: usize = 60;
    let book = |paths: usize| {
        let names: Vec<String> = (0..paths).map(|i| format!("text/c{i}.xhtml")).collect();
        let missing: Vec<String> = (0..paths).map(|i| format!("text/m{i}.xhtml")).collect();
        let text = BookText {
            chapter_lookup: PathIndex::new(&names),
            chapter_names: names,
            ..BookText::default()
        };
        (text, missing)
    };
    let (small, large) = (book(PATHS), book(4 * PATHS));
    ryn_test_rules::cpu::assert_linear(
        "the lookups of missing paths",
        PATHS,
        |paths| if paths == PATHS { &small } else { &large },
        |(text, missing)| {
            assert!(!missing.iter().any(|path| text.chapter_path(path).is_some()));
        },
    );
}

#[test]
fn a_path_in_another_form_or_case_still_finds_its_document() {
    let paths = [
        "OPS/a.xhtml",
        "OPS/B.xhtml",
        "OPS/Cafe\u{301}.xhtml",
        "ops/b.xhtml",
        "OPS/a.xhtml",
        "OPS/caf\u{e9}.xhtml",
    ]
    .map(str::to_owned);
    let index = PathIndex::new(&paths);
    for (case, path, expected) in [
        ("the first of two equal paths", "OPS/a.xhtml", Some(0)),
        ("another case", "ops/A.XHTML", Some(0)),
        (
            "the first of two paths in another case",
            "OPS/b.xhtml",
            Some(1),
        ),
        ("the exact path before another case", "ops/b.xhtml", Some(3)),
        ("a composed letter", "OPS/Caf\u{e9}.xhtml", Some(2)),
        (
            "the exact path of a decomposed letter",
            "OPS/Cafe\u{301}.xhtml",
            Some(2),
        ),
        (
            "another case beside a letter with an accent",
            "OPS/CAF\u{e9}.xhtml",
            Some(5),
        ),
        ("no such path", "OPS/missing.xhtml", None),
    ] {
        assert_eq!(index.find(path), expected, "{case}: {path:?}");
    }

    let href = "text/Caf\u{e9}.xhtml".to_owned();
    let file = file_of(&stored_zip(&[
        (
            "OPS/content.opf".to_owned(),
            package(std::slice::from_ref(&href)).into_bytes(),
        ),
        (format!("OPS/{href}"), b"<p>Text.</p>".to_vec()),
    ]));
    let text = BookText::open_for_reading(file.path()).unwrap();
    assert_eq!(
        text.chapter_path("ops/TEXT/Caf\u{e9}.xhtml"),
        Some("OPS/text/Caf\u{e9}.xhtml")
    );
}

#[test]
fn the_page_list_keeps_at_most_its_limit_of_short_labels() {
    let label = "x".repeat(MAX_PAGE_LABEL + 50);
    let nav: String = (0..5)
        .map(|i| format!("<li><a href=\"c.xhtml#p{i}\">{label}</a></li>"))
        .collect();
    let nav = format!("<nav epub:type=\"page-list\"><ol>{nav}</ol></nav>");
    let ncx: String = (0..5)
        .map(|i| {
            format!(
                "<pageTarget><navLabel><text>{label}</text></navLabel>\
                 <content src=\"c.xhtml#p{i}\"/></pageTarget>"
            )
        })
        .collect();
    let ncx = format!("<ncx><pageList>{ncx}</pageList></ncx>");
    let expected: Vec<(String, String)> = (0..3)
        .map(|i| (format!("c.xhtml#p{i}"), "x".repeat(MAX_PAGE_LABEL)))
        .collect();
    assert_eq!(nav_page_list(&nav, 3), expected);
    assert_eq!(ncx_page_list(&ncx, 3), expected);
}

#[test]
fn the_notes_of_one_caller_share_its_steps() {
    let chapter = ChapterText::parse_for_reading(
        "<aside epub:type=\"footnote\" id=\"n\"><p>A short note.</p></aside>",
    );
    let note = |steps: &mut usize| chapter.note_within("n", None, steps).map(|note| note.text);
    let mut steps = 1_000;
    assert_eq!(note(&mut steps).as_deref(), Some("A short note."));
    let one = 1_000 - steps;
    assert!(one >= "A short note.".len(), "{one}");

    let mut steps = 2 * one;
    assert_eq!(note(&mut steps).as_deref(), Some("A short note."));
    assert_eq!(steps, one);
    assert_eq!(note(&mut steps).as_deref(), Some("A short note."));
    assert_eq!(steps, 0);
    assert_eq!(note(&mut steps), None, "no steps are left");
}
