use ryn_kobo::kepubify::convert_chapter;

/// A text node that ends with a sentence and whitespace gives one span with the
/// whitespace in it, and no empty span after it.
#[test]
fn mut_a_text_that_ends_with_a_sentence_and_whitespace_gets_one_span() {
    let html = "<html><body><p>End. </p></body></html>";
    assert_eq!(
        convert_chapter(html),
        "<html><body><div id=\"book-columns\"><div id=\"book-inner\"><p>\
         <span class=\"koboSpan\" id=\"kobo.1.1\">End. </span></p></div></div></body></html>"
    );
    let html = "<html><body><p>One. Two!  </p></body></html>";
    let kepub = convert_chapter(html);
    assert!(kepub.contains("<span class=\"koboSpan\" id=\"kobo.1.1\">One. </span>"));
    assert!(kepub.contains("<span class=\"koboSpan\" id=\"kobo.1.2\">Two!  </span></p>"));
    assert!(!kepub.contains("kobo.1.3"));
}

#[test]
fn mut_convert_chapter_keeps_the_doctype() {
    let html = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
        <!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.1//EN\" \"http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd\">\n\
        <html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head>\
        <body><p>A&nbsp;b.</p></body></html>";
    let kepub = convert_chapter(html);
    assert!(
        kepub.contains("<!DOCTYPE html PUBLIC"),
        "the DOCTYPE is gone: {kepub}"
    );
}
