use super::*;
use ryn_formats::{BookText, ChapterText};

#[test]
fn sentences_keep_their_trailing_whitespace() {
    assert_eq!(
        sentences("One. Two!  \"Three?\" Four… five"),
        ["One. ", "Two!  ", "\"Three?\" ", "Four… ", "five"]
    );
    assert_eq!(sentences("No end"), ["No end"]);
    assert_eq!(sentences("3.14 is pi."), ["3.14 is pi."]);
}

#[test]
fn spans_number_paragraphs_and_sentences_and_keep_the_text() {
    let html = "<html><head><title>T</title><style>p{}</style></head><body>\n\
            <h1>The Title</h1>\n<p>First one. Second <em>with stress</em> and more. Third &amp; last.</p>\n\
            <p>  Indented.</p><svg><text>No span.</text></svg></body></html>";
    let kepub = convert_chapter(html);
    assert!(kepub.contains("<body><div id=\"book-columns\"><div id=\"book-inner\">\n"));
    assert!(kepub.contains("</div></div></body>"));
    assert!(kepub.contains("<span class=\"koboSpan\" id=\"kobo.1.1\">The Title</span>"));
    assert!(kepub.contains("<span class=\"koboSpan\" id=\"kobo.2.1\">First one. </span>"));
    assert!(kepub.contains("<em><span class=\"koboSpan\" id=\"kobo.2.3\">with stress</span></em>"));
    assert!(kepub.contains("<span class=\"koboSpan\" id=\"kobo.2.5\">Third &amp; last.</span>"));
    assert!(kepub.contains("<p>  <span class=\"koboSpan\" id=\"kobo.3.1\">Indented.</span>"));
    assert!(kepub.contains("<title>T</title>") && kepub.contains("<text>No span.</text>"));
    assert_eq!(
        ChapterText::parse(&kepub).text(),
        ChapterText::parse(html).text()
    );
}

#[test]
fn markup_without_a_token_is_copied_unchanged() {
    let html = "<?xml version=\"1.0\"?>\n<!DOCTYPE html>\n<html><body><p>A.</p>\
            <!-- c --></></body></html><b class=\"x";
    assert_eq!(
        convert_chapter(html),
        "<?xml version=\"1.0\"?>\n<!DOCTYPE html>\n<html><body>\
             <div id=\"book-columns\"><div id=\"book-inner\"><p>\
             <span class=\"koboSpan\" id=\"kobo.1.1\">A.</span></p><!-- c --></>\
             </div></div></body></html><b class=\"x"
    );
}

#[test]
fn a_whole_book_converts_with_the_same_canonical_text() {
    let dir = tempfile::tempdir().unwrap();
    let epub_path = dir.path().join("b.epub");
    let spec = ryn_fixtures::books::showcase("Piranesi", "Susanna Clarke");
    std::fs::write(&epub_path, ryn_fixtures::books::epub(&spec)).unwrap();
    let bytes = convert(&epub_path).unwrap();
    assert_eq!(bytes, convert(&epub_path).unwrap());
    let kepub_path = dir.path().join("b.kepub.epub");
    std::fs::write(&kepub_path, &bytes).unwrap();
    let epub = BookText::open(&epub_path).unwrap();
    let kepub = BookText::open(&kepub_path).unwrap();
    for path in [
        "OEBPS/text/chapter1.xhtml",
        "OEBPS/text/chapter2.xhtml",
        "OEBPS/text/notes.xhtml",
    ] {
        assert_eq!(
            kepub.chapter(path).unwrap().text(),
            epub.chapter(path).unwrap().text(),
            "{path}"
        );
    }
    let mut original =
        zip::ZipArchive::new(Cursor::new(std::fs::read(&epub_path).unwrap())).unwrap();
    let mut converted = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    assert_eq!(converted.by_index(0).unwrap().name(), "mimetype");
    for name in [
        "OEBPS/images/hall.jpg",
        "OEBPS/styles/book.css",
        "OEBPS/content.opf",
    ] {
        let read = |archive: &mut zip::ZipArchive<_>| {
            let mut out = Vec::new();
            archive
                .by_name(name)
                .unwrap()
                .read_to_end(&mut out)
                .unwrap();
            out
        };
        assert_eq!(read(&mut converted), read(&mut original), "{name}");
    }
    let chapter = kepub.chapter("OEBPS/text/chapter1.xhtml").unwrap();
    assert!(chapter.element("kobo.2.1").is_some());
    assert!(chapter.element("kobo.2.5").is_some());
}
