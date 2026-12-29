use super::*;
use ryn_formats::{BookText, ChapterText};

#[test]
fn sentences_keep_their_trailing_whitespace() {
    let split = |text| sentences(text).collect::<Vec<_>>();
    assert_eq!(
        split("One. Two!  \"Three?\" Four… five"),
        ["One. ", "Two!  ", "\"Three?\" ", "Four… ", "five"]
    );
    assert_eq!(split("One. Two!  "), ["One. ", "Two!  "]);
    assert_eq!(split("No end"), ["No end"]);
    assert_eq!(split("3.14 is pi."), ["3.14 is pi."]);
}

#[test]
fn spans_number_paragraphs_and_sentences_and_keep_the_text() {
    let html = "<html><head><title>T</title><style>p{}</style></head><body>\n\
            <h1>The Title</h1>\n<p>First one. Second <em>with stress</em> and more. Third &amp; last.</p>\n\
            <svg><g></g><text>No span.</text></svg><p>  Indented.</p></body></html>";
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
    let head = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
        <!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.1//EN\" \
        \"http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd\">\n";
    let html =
        format!("{head}<html><body><p>A&nbsp;b. </p><!-- c --></></body></html><b class=\"x");
    assert_eq!(
        convert_chapter(&html),
        format!(
            "{head}<html><body>\
             <div id=\"book-columns\"><div id=\"book-inner\"><p>\
             <span class=\"koboSpan\" id=\"kobo.1.1\">A&nbsp;b. </span></p><!-- c --></>\
             </div></div></body></html><b class=\"x"
        )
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

#[test]
fn a_chapter_in_another_encoding_gets_its_spans_and_declares_utf8() {
    let page = |encoding: &str| {
        format!(
            "<?xml version=\"1.0\" encoding=\"{encoding}\"?><html \
             xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title><meta \
             http-equiv=\"Content-Type\" content=\"text/html; charset={encoding}\"/></head>\
             <body><p>Привет, мир. Второе.</p></body></html>"
        )
    };
    let mut wide = vec![0xFF, 0xFE];
    wide.extend(page("UTF-16").encode_utf16().flat_map(u16::to_le_bytes));
    let unmarked = wide[2..].to_vec();
    let cyrillic: Vec<u8> = page("windows-1251")
        .chars()
        .map(|c| match c {
            '\u{410}'..='\u{44F}' => (u32::from(c) - 0x410 + 0xC0) as u8,
            c => u8::try_from(c).unwrap(),
        })
        .collect();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("b.epub");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let chapters = [
        ("wide.xhtml", &wide),
        ("unmarked.xhtml", &unmarked),
        ("cyrillic.xhtml", &cyrillic),
    ];
    for (name, data) in chapters {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
    let mut kepub = zip::ZipArchive::new(Cursor::new(convert(&path).unwrap())).unwrap();
    for (name, source) in chapters {
        let mut bytes = Vec::new();
        kepub
            .by_name(name)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        let text = ryn_formats::decode_text_file(&bytes);
        assert!(
            text.contains("<span class=\"koboSpan\" id=\"kobo.1.1\">Привет, мир. </span>"),
            "{name}: {text}"
        );
        assert_eq!(std::str::from_utf8(&bytes), Ok(text.as_str()), "{name}");
        assert!(
            text.contains("encoding=\"utf-8\"?>") && text.contains("charset=utf-8\"/>"),
            "{name}: {text}"
        );
        assert_eq!(
            ChapterText::parse(&text).text(),
            ChapterText::parse(&ryn_formats::decode_text_file(source)).text(),
            "{name}"
        );
    }
}

/// Other bytes would make the Kobo add the book again, without its reading state.
#[test]
fn a_chapter_in_utf8_keeps_its_byte_order_mark() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("b.epub");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    zip.start_file("a.xhtml", SimpleFileOptions::default())
        .unwrap();
    zip.write_all("\u{FEFF}<html><body><p>One.</p></body></html>".as_bytes())
        .unwrap();
    zip.finish().unwrap();
    let mut kepub = zip::ZipArchive::new(Cursor::new(convert(&path).unwrap())).unwrap();
    let mut text = String::new();
    kepub
        .by_name("a.xhtml")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert!(text.starts_with("\u{FEFF}<html>") && text.contains("kobo.1.1"));
}

#[test]
fn a_chapter_whose_head_has_no_end_tag_gets_its_spans() {
    let html = "<html><head><title>T<body><p>One.</p></body></html>";
    let kepub = convert_chapter(html);
    assert!(
        kepub.contains("<p><span class=\"koboSpan\" id=\"kobo.1.1\">One.</span></p>"),
        "{kepub}"
    );
    assert_eq!(
        ChapterText::parse(&kepub).text(),
        ChapterText::parse(html).text()
    );
}
