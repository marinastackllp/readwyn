use super::*;
use ryn_fixtures::books::{BookSpec, epub, kepub};

const TEXT: [&str; 4] = [
    "The first paragraph. It has two sentences.",
    "I must not fear. Fear is the mind-killer. Fear is the little-death.",
    "Fear is the mind-killer. Again, in another paragraph.",
    "The last paragraph.",
];

fn spec(paragraphs: &[&str]) -> BookSpec {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![paragraphs.iter().map(|p| p.to_string()).collect()];
    spec
}

fn open(bytes: Vec<u8>) -> (tempfile::NamedTempFile, BookText) {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), bytes).unwrap();
    let text = BookText::open(file.path()).unwrap();
    (file, text)
}

fn highlight(start: (&str, u32), end: (&str, u32), text: &str) -> DeviceAnnotation {
    DeviceAnnotation {
        id: "h".into(),
        book_path: "Dune.kepub.epub".into(),
        on_card: false,
        kind: ryn_api::AnnotationKind::Highlight,
        text: text.into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        position: String::new(),
        created: None,
        modified: None,
        chapter_entry: Some("OEBPS/text/chapter1.xhtml".into()),
        start: Some((start.0.into(), start.1)),
        end: Some((end.0.into(), end.1)),
        color: Some(ryn_api::HighlightColor::Yellow),
        points: None,
    }
}

#[test]
fn the_span_decides_which_occurrence_it_is() {
    let (_file, book) = open(kepub(&spec(&TEXT), "OEBPS"));
    let chapter = book.chapter("OEBPS/text/chapter1.xhtml").unwrap();
    let text = chapter.text();
    let quote = "Fear is the mind-killer.";
    let first = locate(chapter, ("kobo.2.2", 0), ("kobo.2.2", 24), quote).unwrap();
    let second = locate(chapter, ("kobo.3.1", 0), ("kobo.3.1", 24), quote).unwrap();
    assert_eq!(first.start, text.find("Fear is the mind").unwrap());
    assert_eq!(second.start, text.rfind("Fear is the mind").unwrap());
    let across = locate(
        chapter,
        ("kobo.2.3", 12),
        ("kobo.3.1", 4),
        "little-death. Fear",
    );
    assert!(across.is_some());
    let other = "Fear is the mind killer.";
    assert!(locate(chapter, ("kobo.2.2", 0), ("kobo.2.2", 24), other).is_none());
    assert!(locate(chapter, ("kobo.2.2", 4), ("kobo.2.2", 0), "").is_none());
}

#[test]
fn a_highlight_anchors_in_the_library_epub() {
    let (_k, kobo_book) = open(kepub(&spec(&TEXT), "OEBPS"));
    let (_e, library) = open(epub(&spec(&TEXT)));
    let quote = "Fear is the mind-killer.";
    let annotation = highlight(("kobo.3.1", 0), ("kobo.3.1", 24), quote);
    let capture = capture(&kobo_book, Some((&library, "e0e0")), &annotation, None).unwrap();
    let anchor = capture.anchor.unwrap();
    assert_eq!(anchor.chapter, "OEBPS/text/chapter1.xhtml");
    assert_eq!(anchor.rules, ryn_formats::CANONICAL_RULES);
    assert_eq!(anchor.book_hash, "e0e0");
    assert_eq!(anchor.before, "ller. Fear is the little-death. ");
    assert_eq!(anchor.after, " Again, in another paragraph. Th");
    let chapter = library.chapter(&anchor.chapter).unwrap();
    let range = anchor.start as usize..anchor.end as usize;
    assert_eq!(chapter.slice(range.clone()), quote);
    assert_eq!(
        range.start,
        chapter.text().rfind("Fear is the mind").unwrap()
    );
    assert_eq!(
        capture.context.after,
        " Again, in another paragraph.\nThe last paragraph."
    );
    assert!(capture.location.unwrap().position > 0.5);
}

#[test]
fn a_difference_elsewhere_in_the_chapter_still_anchors() {
    // The converter garbled an ellipsis in the first paragraph of the KEPUB.
    let mut garbled = TEXT;
    garbled[0] = "The first paragraph\u{e2}\u{20ac}\u{a6} It has two sentences.";
    let mut clean = TEXT;
    clean[0] = "The first paragraph… It has two sentences.";
    let (_k, kobo_book) = open(kepub(&spec(&garbled), "OEBPS"));
    let (_e, library) = open(epub(&spec(&clean)));
    let quote = "Fear is the mind-killer.";
    let after = highlight(("kobo.3.1", 0), ("kobo.3.1", 24), quote);
    let anchor = capture(&kobo_book, Some((&library, "e0e0")), &after, None)
        .unwrap()
        .anchor
        .unwrap();
    let chapter = library.chapter(&anchor.chapter).unwrap();
    assert_eq!(
        chapter.slice(anchor.start as usize..anchor.end as usize),
        quote
    );
    let over = highlight(
        ("kobo.1.1", 0),
        ("kobo.1.1", 22),
        "The first paragraph\u{e2}\u{20ac}\u{a6}",
    );
    let captured = capture(&kobo_book, Some((&library, "e0e0")), &over, None).unwrap();
    assert_eq!(captured.anchor, None);
    assert!(captured.context.after.starts_with(" It has two"));
}

#[test]
fn without_a_library_epub_the_kepub_gives_context_and_page() {
    let (_k, kobo_book) = open(kepub(&spec(&TEXT), "OEBPS"));
    let quote = "Fear is the mind-killer.";
    let annotation = highlight(("kobo.2.2", 0), ("kobo.2.2", 24), quote);
    let captured = capture(&kobo_book, None, &annotation, None).unwrap();
    assert_eq!(captured.anchor, None);
    assert_eq!(
        captured.context.before,
        "The first paragraph. It has two sentences.\nI must not fear. "
    );
    assert!(captured.location.is_some());
    let wrong = highlight(
        ("kobo.2.2", 0),
        ("kobo.2.2", 24),
        "Fear is the mind killer.",
    );
    assert_eq!(capture(&kobo_book, None, &wrong, None), None);
}

#[test]
fn a_percent_sign_before_a_multibyte_character_gives_no_capture() {
    let (_k, kobo_book) = open(kepub(&spec(&TEXT), "OEBPS"));
    let mut annotation = highlight(
        ("kobo.2.2", 0),
        ("kobo.2.2", 24),
        "Fear is the mind-killer.",
    );
    annotation.chapter_entry = Some("OEBPS!Text/50%xÄ.xhtml".into());
    assert_eq!(capture(&kobo_book, None, &annotation, None), None);
}

fn book_with_a_control_character_in_a_path() -> (tempfile::NamedTempFile, BookText) {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries: [(&str, &str); 4] = [
        ("mimetype", "application/epub+zip"),
        (
            "META-INF/container.xml",
            r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        ),
        (
            "book.opf",
            r#"<package version="2.0" xmlns="http://www.idpf.org/2007/opf"><metadata/><manifest><item id="c" href="a%04b.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#,
        ),
        (
            "a\u{4}b.xhtml",
            "<html><body><p>The chapter.</p></body></html>",
        ),
    ];
    for (name, text) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    open(zip.finish().unwrap().into_inner())
}

#[test]
fn percent_decoding_never_splits_a_character() {
    assert_eq!(decoded_entry("50%xÄ.xhtml"), "50%xÄ.xhtml");
    assert_eq!(decoded_entry("%Ä"), "%Ä");
    assert_eq!(decoded_entry("a%"), "a%");
    assert_eq!(decoded_entry("a%4"), "a%4");
    assert_eq!(decoded_entry("a%41"), "aA");
    assert_eq!(decoded_entry("%C3%84b"), "Äb");
}

#[test]
fn an_escape_of_a_chapter_entry_may_have_a_sign_before_its_one_digit() {
    let (_file, book) = book_with_a_control_character_in_a_path();
    assert_eq!(chapter_path(&book, "a%04b.xhtml"), Some("a\u{4}b.xhtml"));
    assert_eq!(chapter_path(&book, "a%+4b.xhtml"), Some("a\u{4}b.xhtml"));
    assert_eq!(chapter_path(&book, "a%-4b.xhtml"), None);
    assert_eq!(chapter_path(&book, "a%4b.xhtml"), None);
}

#[test]
fn footnotes_and_the_printed_page_come_with_the_capture() {
    let mut spec = spec(&TEXT);
    spec.page_breaks = vec![(0, 2, "143".into())];
    spec.footnotes = vec![(0, 2, "Said twice on purpose.".into())];
    let (_k, kobo_book) = open(kepub(&spec, "OEBPS"));
    let (_e, library) = open(epub(&spec));
    let quote = "Fear is the mind-killer.";
    let second = highlight(("kobo.3.1", 0), ("kobo.3.1", 24), quote);
    let captured = capture(&kobo_book, Some((&library, "e0e0")), &second, None).unwrap();
    assert!(captured.anchor.is_some());
    assert_eq!(
        captured.location.unwrap().print_page.as_deref(),
        Some("143")
    );
    assert_eq!(
        captured.context.after,
        " Again, in another paragraph.¹\nThe last paragraph."
    );
    assert_eq!(
        captured.context.notes,
        vec![ryn_api::Footnote {
            label: "¹".into(),
            text: "Said twice on purpose.".into(),
            place: Some(ryn_api::LabelPlace::After(29)),
        }]
    );
    // Before the first page break, the book gives no printed page.
    let first = highlight(("kobo.2.2", 0), ("kobo.2.2", 24), quote);
    let captured = capture(&kobo_book, Some((&library, "e0e0")), &first, None).unwrap();
    assert_eq!(captured.location.unwrap().print_page, None);
}

#[test]
fn chapter_ids_name_the_file_in_the_kepub() {
    let book = "/mnt/onboard/A/B.kepub.epub";
    assert_eq!(
        chapter_entry(book, &format!("{book}!!OEBPS/x.htm")).as_deref(),
        Some("OEBPS/x.htm")
    );
    assert_eq!(
        chapter_entry(book, &format!("{book}!OEBPS!text/x.htm#p3")).as_deref(),
        Some("OEBPS/text/x.htm")
    );
    assert_eq!(
        chapter_entry(book, &format!("{book}!!Text/a!b.htm")).as_deref(),
        Some("Text/a!b.htm")
    );
    assert_eq!(chapter_entry(book, "/mnt/onboard/other.epub!!x.htm"), None);
}
