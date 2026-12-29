use super::*;
use crate::test_book::Book;
use crate::test_tree::{runs, texts};

use ryn_api::toc::MAX_TOC_DEPTH;

#[test]
fn a_chapter_that_does_not_read_is_empty() {
    let package =
        ryn_fixtures::plain_book::package(["a.xhtml", "gone.xhtml"], ["a.xhtml", "gone.xhtml"]);
    let book = Book::open(&[("a.xhtml", "<p>Text</p>"), ("c.opf", &package)]);
    let doc = &book.doc;
    assert_eq!(doc.chapters().len(), 2);
    let chapter = doc.chapter(1).unwrap();
    assert!(chapter.blocks.is_empty());
    assert_eq!(chapter.length, 0);
}

#[test]
fn the_table_of_contents_keeps_at_most_its_limit_of_entries() {
    let titles = |entries: Vec<(String, String, u32)>| -> Vec<String> {
        entries.into_iter().map(|(_, title, _)| title).collect()
    };
    let nav: String = (0..5)
        .map(|i| format!("<li><a href=\"c.xhtml#e{i}\">E{i}</a></li>"))
        .collect();
    let nav = format!("<nav epub:type=\"toc\"><ol>{nav}</ol></nav>");
    assert_eq!(titles(nav_toc(&nav, 3)), ["E0", "E1", "E2"]);

    let point = |i: u32, inside: &str| {
        format!(
            "<navPoint><navLabel><text>E{i}</text></navLabel>\
             <content src=\"c.xhtml#e{i}\"/>{inside}</navPoint>"
        )
    };
    let nested = point(1, &point(2, &point(3, &point(4, ""))));
    let ncx = format!(
        "<ncx><navMap>{}{nested}{}</navMap></ncx>",
        point(0, ""),
        point(5, "")
    );
    assert_eq!(titles(ncx_toc(&ncx, 3)), ["E0", "E1", "E2"]);
    assert_eq!(ncx_toc(&ncx, 6).len(), 6);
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
    let entries = ncx_toc(&ncx, MAX_TOC_ENTRIES);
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
    let entries = nav_toc(&nav, MAX_TOC_ENTRIES);
    assert_eq!(entries.len(), depth);
    assert_eq!(entries[depth - 1].2, MAX_TOC_DEPTH - 1);
}

#[test]
fn a_style_sheet_is_read_once_for_the_book() {
    let chapter = "<html><head><link rel=\"stylesheet\" href=\"s.css\"/></head>\
                   <body><p>Text</p></body></html>";
    let css = "p { text-indent: 2em }";
    let book = Book::open(&[("a.xhtml", chapter), ("s.css", css)]);
    let doc = &book.doc;
    let chapter = doc.chapter(0).unwrap();
    assert_eq!(texts(&chapter.blocks)[0].text_indent, 2.0);
    let no_budget = Cell::new(0);
    assert_eq!(doc.style_sheet("s.css", &no_budget).as_deref(), Some(css));
}

#[test]
fn a_style_sheet_over_the_css_limit_is_not_read() {
    let css = "p { text-indent: 2em }";
    let long = format!("{css} ");
    let mut book = Book::open(&[
        ("a.xhtml", "<p>Text</p>"),
        ("one.css", css),
        ("two.css", css),
        ("long.css", &long),
    ]);
    book.doc.limits.sheet_bytes = css.len();
    let doc = &book.doc;
    let budget = Cell::new(MAX_CHAPTER_CSS_BYTES);
    assert_eq!(doc.style_sheet("long.css", &budget), None);
    assert_eq!(doc.style_sheet("one.css", &budget).as_deref(), Some(css));
    assert_eq!(doc.style_sheet("two.css", &budget).as_deref(), Some(css));
    let no_budget = Cell::new(0);
    assert!(doc.style_sheet("one.css", &no_budget).is_some());
    assert_eq!(
        doc.style_sheet("two.css", &no_budget),
        None,
        "the reader keeps the text of the sheets up to the limit"
    );
}

#[test]
fn bytes_that_are_no_image_do_not_go_into_the_image_folder() {
    let book = Book::of_picture("zero.png", &[0u8; 4096]);
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert_eq!(book.doc.image("c0.xhtml", "zero.png", &budget), None);
    // The time of the first look at the bytes also counts.
    let left = budget.get();
    assert!(left <= MAX_CHAPTER_IMAGE_BYTES - 4096);
    assert_eq!(book.doc.image("c0.xhtml", "zero.png", &budget), None);
    assert_eq!(budget.get(), left, "one read");
    assert_eq!(book.image_files(), 0);
}

#[test]
fn the_notes_of_a_chapter_share_one_budget() {
    let reference = "<a epub:type=\"noteref\" href=\"n.xhtml#n\">1</a> ";
    let chapter = format!("<html><body><p>{}</p></body></html>", reference.repeat(10));
    let note = format!("<p id=\"n\">{}</p>", "word ".repeat(100));
    let mut book = Book::open(&[
        ("a.xhtml", &chapter),
        ("b.xhtml", &chapter),
        ("n.xhtml", &note),
    ]);
    let notes = |doc: &ReaderDoc, index: usize| -> usize {
        let chapter = doc.chapter(index).unwrap();
        let links = texts(&chapter.blocks).into_iter().flat_map(runs);
        links
            .filter(|run| {
                run.link
                    .as_ref()
                    .is_some_and(|link| link.footnote.is_some())
            })
            .count()
    };
    assert_eq!(notes(&book.doc, 0), 10);
    book.doc.limits.note_steps = 3_000;
    let shown = notes(&book.doc, 0);
    assert!(
        (1..10).contains(&shown),
        "{shown} of 10 notes of 500 letters"
    );
    assert_eq!(
        notes(&book.doc, 1),
        shown,
        "each chapter has its own budget"
    );
}
