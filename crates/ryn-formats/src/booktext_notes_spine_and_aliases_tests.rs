use super::*;

use std::io::Write;

fn whole_render(
    chapter: &ChapterText,
    range: Range<usize>,
    skip: &dyn Fn(&Link) -> bool,
) -> String {
    let mut out = String::new();
    let mut at = range.start;
    while at < range.end {
        let link = chapter
            .links
            .iter()
            .find(|l| l.range.start == at && l.range.end > at && l.range.end <= range.end);
        match link {
            Some(link) if skip(link) => {
                at = link.range.end;
                continue;
            }
            Some(link) if link.noteref => {
                out.push_str(&note_label(&chapter.slice(link.range.clone())));
                at = link.range.end;
                continue;
            }
            _ => {}
        }
        let c = chapter.chars[at];
        out.push(if c == ' ' && chapter.breaks.contains(&at) {
            '\n'
        } else {
            c
        });
        at += 1;
    }
    out
}

fn whole_note(chapter: &ChapterText, id: &str, reference: Option<&str>) -> Option<String> {
    if chapter.duplicated.contains(id) {
        return None;
    }
    let extent = chapter.elements.get(id)?;
    let range = if extent.block {
        extent.start..extent.end
    } else {
        chapter.paragraph_start(extent.start)..chapter.paragraph_end(extent.end)
    };
    let back = |link: &Link| {
        link.backlink
            || reference.is_some_and(|r| {
                link.href
                    .split_once('#')
                    .is_some_and(|(_, fragment)| ryn_parse::percent::decode(fragment) == r)
            })
    };
    let text = whole_render(chapter, range, &back);
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if text.chars().count() <= MAX_NOTE {
        return Some(text.to_owned());
    }
    Some(format!("{}…", cut_at_word(text, MAX_NOTE)))
}

#[test]
fn fix_a_bounded_note_equals_the_whole_note() {
    let mut long = String::new();
    for i in 0..400 {
        long.push_str(&format!(
            "word{i} <a epub:type=\"noteref\" href=\"#n\">{}</a> ",
            i % 10
        ));
    }
    let mut exact = String::new();
    for _ in 0..(MAX_NOTE / 10) {
        exact.push_str("abcdefghi ");
    }
    let over = format!("{exact}x");
    let html = format!(
        "<body>\
         <aside id=\"short\"><p><a role=\"doc-backlink\" href=\"#r1\">↩</a> A short note.</p></aside>\
         <aside id=\"long\"><p><a role=\"doc-backlink\" href=\"#r2\">↩</a> {long}</p></aside>\
         <aside id=\"exact\"><p>{exact}</p></aside>\
         <aside id=\"over\"><p>{over}</p></aside>\
         <aside id=\"refs\"><p><a href=\"#r3\">back</a> {long}</p></aside>\
         <p>Before <span id=\"inline\">the mark</span> {long}</p>\
         <aside id=\"labels\"><p><a epub:type=\"noteref\" href=\"#x\"> a b </a><a epub:type=\"noteref\" href=\"#x\"> </a> rest</p></aside>\
         </body>"
    );
    for chapter in [
        ChapterText::parse(&html),
        ChapterText::parse_for_reading(&html),
    ] {
        for (id, reference) in [
            ("short", None),
            ("long", None),
            ("exact", None),
            ("over", None),
            ("refs", Some("r3")),
            ("refs", None),
            ("inline", None),
            ("labels", None),
            ("missing", None),
        ] {
            assert_eq!(
                chapter.note(id, reference),
                whole_note(&chapter, id, reference),
                "{id}"
            );
        }
        let all = |_: &Link| false;
        assert_eq!(
            chapter.render(0..chapter.len(), &all),
            whole_render(&chapter, 0..chapter.len(), &all)
        );
    }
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
fn a_note_with_many_hidden_elements_is_bounded() {
    let mut html = String::from("<body><div id=\"n\">");
    html.push_str(&"<span hidden=\"\">x</span><b> </b>".repeat(2 * NOTE_STEPS));
    html.push_str(" tail</div></body>");
    let chapter = ChapterText::parse_for_reading(&html);
    let mut steps = 4 * NOTE_STEPS;
    chapter.note_within("n", None, &mut steps);
    assert_eq!(steps, 3 * NOTE_STEPS);
}

#[test]
fn fix_a_note_of_many_skipped_links_is_bounded() {
    let count = 100_000;
    let mut html = String::with_capacity(count * 48 + 256);
    html.push_str("<body><div id=\"n\">");
    for _ in 0..count {
        html.push_str("<a role=\"doc-backlink\" href=\"#r\">x</a>");
    }
    html.push_str(" tail</div></body>");
    let chapter = ChapterText::parse_for_reading(&html);
    assert_eq!(chapter.links().len(), count);
    let mut out = Rendered::new(MAX_NOTE, NOTE_STEPS);
    let skip = |link: &Link| link.backlink;
    chapter.render_into(0..chapter.len(), &skip, chapter.hidden_from(0), &mut out);
    assert!(out.more, "the render stopped before the end");
    assert_eq!(out.steps, 0, "the render stopped because its steps ran out");
    assert_eq!(out.text, "");
    assert_eq!(chapter.note("n", None), None);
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

#[test]
fn fix_the_spine_index_equals_a_search_of_the_spine() {
    let decomposed = "OPS/Cafe\u{301}.xhtml".to_owned();
    let composed = "OPS/Caf\u{e9}.xhtml".to_owned();
    let spine = vec![
        "OPS/a.xhtml".to_owned(),
        "OPS/B.xhtml".to_owned(),
        decomposed.clone(),
        "ops/b.xhtml".to_owned(),
        "OPS/a.xhtml".to_owned(),
        "OPS/caf\u{e9}.xhtml".to_owned(),
    ];
    let search = |path: &str| {
        spine
            .iter()
            .position(|p| p == path)
            .or_else(|| spine.iter().position(|p| same_path(p, path)))
    };
    let index = PathIndex::new(&spine);
    for path in [
        "OPS/a.xhtml",
        "ops/A.XHTML",
        "OPS/b.xhtml",
        "ops/b.xhtml",
        composed.as_str(),
        decomposed.as_str(),
        "OPS/CAF\u{e9}.xhtml",
        "OPS/missing.xhtml",
    ] {
        assert_eq!(index.find(path), search(path), "{path:?}");
    }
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

fn repeated_book(repeats: usize, breaks: usize) -> tempfile::NamedTempFile {
    let mut opf = String::from(
        "<package><manifest>\
         <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
         <item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>\
         <item id=\"c\" href=\"A.xhtml\" media-type=\"application/xhtml+xml\"/>\
         </manifest><spine>",
    );
    for _ in 0..repeats {
        opf.push_str("<itemref idref=\"a\"/>");
    }
    opf.push_str("<itemref idref=\"b\"/><itemref idref=\"c\"/></spine></package>");
    let mut first = String::from("<html><body>");
    for k in 1..=breaks {
        first.push_str(&format!(
            "<p><span epub:type=\"pagebreak\" title=\"{k}\"/>Page {k}.</p>"
        ));
    }
    first.push_str("</body></html>");
    let second = "<html><body><p><span epub:type=\"pagebreak\" title=\"b\"/>End.</p></body></html>";
    epub_of(&[
        ("OPS/content.opf".to_owned(), opf.into_bytes()),
        ("OPS/a.xhtml".to_owned(), first.into_bytes()),
        ("OPS/b.xhtml".to_owned(), second.as_bytes().to_vec()),
    ])
}

#[test]
fn fix_a_repeated_document_gives_its_page_breaks_once() {
    let file = repeated_book(3, 2);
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
fn fix_the_pages_of_a_repeated_document_do_not_multiply() {
    let file = repeated_book(2_000, 2_000);
    let book = BookText::open_for_reading(file.path()).unwrap();
    assert_eq!(book.pages.len(), 2_001);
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

    let depth = 2_000;
    let html = format!(
        "<body><p>{}{}{}</p></body>",
        "<span role=\"doc-pagebreak\">".repeat(depth),
        "y".repeat(10_000),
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
    let mut document = Vec::with_capacity(MAX_BOOK_TEXT_BYTES + 64);
    document.extend_from_slice(b"<html><body><!--");
    document.resize(MAX_BOOK_TEXT_BYTES + 32, b'a');
    document.extend_from_slice(b"--></body></html>");
    let file = epub_of(&[
        ("OPS/content.opf".to_owned(), opf.as_bytes().to_vec()),
        ("OPS/a.xhtml".to_owned(), document),
    ]);
    assert!(matches!(
        BookText::open_for_reading(file.path()),
        Err(FormatError::Unsupported(_))
    ));
}
