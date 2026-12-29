use super::*;

use std::io::Write;

#[test]
fn a_note_has_its_labels_and_links_and_ends_at_a_word() {
    let noteref = |label: &str| format!("<a epub:type=\"noteref\" href=\"#n\">{label}</a>");
    let words: String = (0..400)
        .map(|i| format!("word{i} {} ", noteref(&(i % 10).to_string())))
        .collect();
    let limit = "abcdefghi ".repeat(MAX_NOTE / 10 - 1) + "abcdefghij";
    let backlink = "<a role=\"doc-backlink\" href=\"#r\">↩</a>";
    for (case, note, reference, expected) in [
        (
            "a link with the role of a backlink goes out",
            format!("{backlink} A short note."),
            None,
            "A short note.".to_owned(),
        ),
        (
            "a link to the reference goes out",
            "<a href=\"#r%33\">back</a> A note.".to_owned(),
            Some("r3"),
            "A note.".to_owned(),
        ),
        (
            "a link to another place stays",
            "<a href=\"#r3\">back</a> A note.".to_owned(),
            None,
            "back A note.".to_owned(),
        ),
        (
            "a note at the limit is whole",
            limit.clone(),
            None,
            limit.clone(),
        ),
        (
            "a note over the limit ends before the word that passes it",
            format!("{limit}k"),
            None,
            "abcdefghi ".repeat(MAX_NOTE / 10 - 1).trim_end().to_owned() + "…",
        ),
        (
            "a label of digits is raised, and one without text shows nothing",
            format!(
                "one{} two{} three{} four{}",
                noteref("12"),
                noteref(" a "),
                noteref(" "),
                noteref("")
            ),
            None,
            "one¹² twoa three four".to_owned(),
        ),
    ] {
        let html = format!("<body><aside id=\"n\"><p>{note}</p></aside></body>");
        for chapter in [
            ChapterText::parse(&html),
            ChapterText::parse_for_reading(&html),
        ] {
            assert_eq!(
                chapter.note("n", reference),
                Some(expected.clone()),
                "{case}"
            );
        }
    }

    let chapter = ChapterText::parse(&format!("<aside id=\"n\"><p>{words}</p></aside>"));
    let note = chapter.note("n", None).unwrap();
    assert!(note.starts_with("word0 ⁰ word1 ¹ word2 ²"), "{note}");
    assert!(note.ends_with(" word109 ⁹ word110 ⁰…"), "{note}");
    assert_eq!(chapter.note("missing", None), None);
}

#[test]
fn a_long_note_without_word_spaces_keeps_its_text_up_to_the_limit() {
    let chapter = ChapterText::parse(&format!(
        "<body><aside id=\"n\"><p>1 {}</p></aside></body>",
        "注".repeat(1500)
    ));
    let note = chapter.note("n", None).unwrap();
    assert_eq!(note, format!("1 {}…", "注".repeat(MAX_NOTE - 2)));
}

#[test]
fn a_note_has_only_the_text_that_the_page_shows() {
    let chapter = ChapterText::parse(
        "<body>\
         <aside id=\"ruby\"><p><ruby>東京<rp>(</rp><rt>とうきょう</rt><rp>)</rp></ruby>へ</p></aside>\
         <aside id=\"math\"><p>So <math><semantics><mi>x</mi>\
         <annotation encoding=\"application/x-tex\">x^2</annotation></semantics></math> grows.</p></aside>\
         <p><a id=\"inline\"/><ruby>京<rt>きょう</rt></ruby>都</p>\
         </body>",
    );
    assert_eq!(chapter.note("ruby", None).as_deref(), Some("東京へ"));
    assert_eq!(chapter.note("math", None).as_deref(), Some("So x grows."));
    assert_eq!(chapter.note("inline", None).as_deref(), Some("京都"));
}

#[test]
fn a_note_that_the_page_hides_keeps_its_text_without_the_readings() {
    let ruby = "<ruby>東京<rt>とうきょう</rt></ruby>";
    let chapter = ChapterText::parse(&format!(
        "<body>\
         <aside id=\"own\" hidden=\"\"><p>{ruby}へ</p></aside>\
         <section hidden=\"\"><h2>Notes</h2><aside id=\"around\"><p>{ruby}に</p></aside></section>\
         <p>Text <span id=\"inline\" hidden=\"\">{ruby}で</span></p>\
         </body>"
    ));
    assert_eq!(chapter.note("own", None).as_deref(), Some("東京へ"));
    assert_eq!(chapter.note("around", None).as_deref(), Some("東京に"));
    assert_eq!(chapter.note("inline", None).as_deref(), Some("Text 東京で"));
}

#[test]
fn a_note_of_many_elements_without_text_uses_up_its_steps() {
    for (case, element) in [
        ("hidden elements", "<span hidden=\"\">x</span><b> </b>"),
        (
            "links that the note leaves out",
            "<a role=\"doc-backlink\" href=\"#r\">x</a>",
        ),
    ] {
        let html = format!(
            "<body><div id=\"n\">{} tail</div></body>",
            element.repeat(600)
        );
        let chapter = ChapterText::parse_for_reading(&html);
        let note = |steps: &mut usize| chapter.note_within("n", None, steps).map(|note| note.text);
        let mut enough = 10_000;
        assert_eq!(note(&mut enough).as_deref(), Some("tail"), "{case}");
        let mut few = 500;
        assert_eq!(note(&mut few), None, "{case}");
        assert_eq!(few, 0, "{case}");
    }
}

#[test]
fn fix_end_tags_close_as_before() {
    let chapter = ChapterText::parse(
        "<body><div id=\"d\"><span id=\"s\">x</div>y<i><b>z</i></b>w</x>v</body>",
    );
    assert_eq!(chapter.text(), "x yzwv");
    assert_eq!(chapter.element("d"), Some(0..1));
    assert_eq!(chapter.element("s"), Some(0..1));
    let nested = ChapterText::parse("<body><p><i id=\"a\"><i id=\"b\">one</i>two</i></p></body>");
    assert_eq!(nested.element("b"), Some(0..3));
    assert_eq!(nested.element("a"), Some(0..6));
}

fn aliased_book() -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut zip = zip::ZipWriter::new(file.reopen().unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let files: [(&str, &str); 4] = [
        (
            "META-INF/container.xml",
            "<container><rootfiles><rootfile full-path=\"OPS/content.opf\" \
             media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "OPS/content.opf",
            "<package><manifest>\
             <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
             <item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>\
             <item id=\"c\" href=\"A.xhtml\" media-type=\"application/xhtml+xml\"/>\
             </manifest><spine><itemref idref=\"a\"/><itemref idref=\"b\"/>\
             <itemref idref=\"c\"/></spine></package>",
        ),
        (
            "OPS/a.xhtml",
            "<html><body><p>The first chapter.</p></body></html>",
        ),
        (
            "OPS/b.xhtml",
            "<html><body><p>The second chapter.</p></body></html>",
        ),
    ];
    for (name, content) in files {
        zip.start_file(name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    file
}

#[test]
fn fix_a_second_path_of_one_entry_is_an_alias() {
    let file = aliased_book();
    let book = BookText::open(file.path()).unwrap();
    assert_eq!(book.chapters.len(), 2, "one entry is read once");
    assert_eq!(book.spine(), ["OPS/a.xhtml", "OPS/b.xhtml", "OPS/A.xhtml"]);
    assert_eq!(book.chapter_path("OPS/A.xhtml"), Some("OPS/A.xhtml"));
    assert_eq!(book.chapter_path("OPS/a.xhtml"), Some("OPS/a.xhtml"));
    assert_eq!(
        book.chapter("OPS/A.xhtml")
            .map(ChapterText::text)
            .as_deref(),
        Some("The first chapter.")
    );
    let first = "The first chapter.".chars().count() + 1;
    let second = "The second chapter.".chars().count() + 1;
    assert_eq!(book.total, first + second + first);
    let location = book.location("OPS/A.xhtml", 0).unwrap();
    let expected = (first + second) as f64 / book.total as f64;
    assert!((f64::from(location.position) - expected).abs() < 1e-6);
    assert_eq!(
        book.chapter_by_text(&ChapterText::parse("<p>The first chapter.</p>")),
        Some("OPS/a.xhtml")
    );
}

fn epub_of(files: &[(String, Vec<u8>)]) -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut zip = zip::ZipWriter::new(file.reopen().unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("META-INF/container.xml", options).unwrap();
    zip.write_all(
        b"<container><rootfiles><rootfile full-path=\"OPS/content.opf\" \
          media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    )
    .unwrap();
    for (name, content) in files {
        zip.start_file(name.as_str(), options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
    file
}

fn repeated_book() -> tempfile::NamedTempFile {
    let opf = "<package><manifest>\
         <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
         <item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>\
         <item id=\"c\" href=\"A.xhtml\" media-type=\"application/xhtml+xml\"/>\
         </manifest><spine><itemref idref=\"a\"/><itemref idref=\"a\"/><itemref idref=\"a\"/>\
         <itemref idref=\"b\"/><itemref idref=\"c\"/></spine></package>";
    let first = "<html><body><p><span epub:type=\"pagebreak\" title=\"1\"/>Page 1.</p>\
         <p><span epub:type=\"pagebreak\" title=\"2\"/>Page 2.</p></body></html>";
    let second = "<html><body><p><span epub:type=\"pagebreak\" title=\"b\"/>End.</p></body></html>";
    epub_of(&[
        ("OPS/content.opf".to_owned(), opf.as_bytes().to_vec()),
        ("OPS/a.xhtml".to_owned(), first.as_bytes().to_vec()),
        ("OPS/b.xhtml".to_owned(), second.as_bytes().to_vec()),
    ])
}

#[test]
fn fix_a_repeated_document_gives_its_page_breaks_once() {
    let file = repeated_book();
    let book = BookText::open(file.path()).unwrap();
    assert_eq!(book.spine().len(), 5);
    let labels: Vec<(usize, &str)> = book
        .pages
        .iter()
        .map(|(index, _, label)| (*index, label.as_str()))
        .collect();
    assert_eq!(labels, vec![(0, "1"), (0, "2"), (3, "b")]);
    let end = book.chapter("OPS/a.xhtml").unwrap().len();
    let page = |path: &str, at: usize| book.location(path, at).unwrap().print_page;
    assert_eq!(page("OPS/a.xhtml", 0).as_deref(), Some("1"));
    assert_eq!(page("OPS/a.xhtml", end).as_deref(), Some("2"));
    assert_eq!(page("OPS/A.xhtml", end).as_deref(), Some("2"));
    assert_eq!(page("OPS/b.xhtml", 0).as_deref(), Some("b"));
    assert_eq!(book.page_spine, vec![0, 0, 0, 3, 0]);
}

#[test]
fn fix_the_label_of_a_page_break_from_its_text_is_bounded() {
    let short =
        ChapterText::parse("<body><p>a <span epub:type=\"pagebreak\">12</span> b</p></body>");
    assert_eq!(short.page_breaks.len(), 1);
    assert_eq!(short.page_breaks[0].1, "12");

    let long = "x".repeat(MAX_PAGE_LABEL + 50);
    let one = ChapterText::parse(&format!(
        "<body><p><span epub:type=\"pagebreak\">{long}</span></p></body>"
    ));
    assert_eq!(one.page_breaks.len(), 1);
    assert_eq!(one.page_breaks[0].1, "x".repeat(MAX_PAGE_LABEL));

    let depth = 200;
    let html = format!(
        "<body><p>{}{}{}</p></body>",
        "<span role=\"doc-pagebreak\">".repeat(depth),
        "y".repeat(1_000),
        "</span>".repeat(depth)
    );
    let nested = ChapterText::parse(&html);
    assert_eq!(nested.page_breaks.len(), depth);
    let copied: usize = nested
        .page_breaks
        .iter()
        .map(|(_, label)| label.chars().count())
        .sum();
    assert_eq!(copied, depth * MAX_PAGE_LABEL);
}

#[test]
fn fix_a_book_of_too_many_document_bytes_does_not_open() {
    let opf = "<package><manifest>\
               <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
               </manifest><spine><itemref idref=\"a\"/></spine></package>";
    let limits = DocumentLimits {
        reading: 2_000,
        file_text: 500,
    };
    let opens = |bytes: usize, file_text: bool| {
        let mut document = b"<html><body><!--".to_vec();
        document.resize(bytes - 17, b'a');
        document.extend_from_slice(b"--></body></html>");
        let file = epub_of(&[
            ("OPS/content.opf".to_owned(), opf.as_bytes().to_vec()),
            ("OPS/a.xhtml".to_owned(), document),
        ]);
        let open = || Book::open_entries(file.path());
        match BookText::read_within(&open, file_text, limits) {
            Ok(_) => true,
            Err(FormatError::Unsupported(_)) => false,
            Err(error) => panic!("{error}"),
        }
    };
    assert!(opens(400, true));
    assert!(!opens(600, true));
    assert!(opens(600, false), "a text for reading has its own limit");
    assert!(!opens(2_100, false));
}
