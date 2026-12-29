use super::*;

#[test]
fn counts_have_a_thousands_separator() {
    assert_eq!(count(7), "7");
    assert_eq!(count(1206), "1,206");
    assert_eq!(count(60000), "60,000");
    assert_eq!(count(1234567), "1,234,567");
    assert_eq!(books_line(1), "1 book");
}

#[test]
fn a_download_name_has_the_title_and_the_first_author() {
    let name = |title: &str, authors: &[&str]| {
        let book = serde_json::json!({
            "row": {
                "id": 1, "title": title, "authors": authors, "shelves": [], "date_added": 0,
                "languages": [], "formats": [],
            },
            "identifiers": {}, "genres": [], "tags": [], "reads": [], "annotations": [],
            "files": [], "extra": {},
        });
        download_name(&serde_json::from_value(book).unwrap(), "epub")
    };
    assert_eq!(
        name("Klara and the Sun", &["Kazuo Ishiguro", "Another"]),
        "Klara and the Sun - Kazuo Ishiguro.epub"
    );
    assert_eq!(name("What? 1/2: \n", &[]), "What_ 1_2_ _.epub");
    let long = name(&"a".repeat(500), &["Author"]);
    assert_eq!(long, format!("{}.epub", "a".repeat(120)));
}

#[test]
fn each_reader_app_gets_a_download_name_that_it_can_read() {
    assert_eq!(
        disposition("Klara and the Sun - Kazuo Ishiguro.epub"),
        "attachment; filename=\"Klara and the Sun - Kazuo Ishiguro.epub\"; filename*=UTF-8''Klara%20and%20the%20Sun%20-%20Kazuo%20Ishiguro.epub"
    );
    assert_eq!(
        disposition("அறம் \"2\".epub"),
        "attachment; filename=\"____ _2_.epub\"; filename*=UTF-8''%E0%AE%85%E0%AE%B1%E0%AE%AE%E0%AF%8D%20%222%22.epub"
    );
}

#[test]
fn a_whole_number_in_a_series_has_no_decimal_point() {
    assert_eq!(series_number(2.0), "2");
    assert_eq!(series_number(2.5), "2.5");
}

#[test]
fn a_comic_downloads_with_the_type_of_its_archive() {
    assert_eq!(mime(Format::Cbz), "application/vnd.comicbook+zip");
    assert_eq!(mime(Format::Cb7), "application/x-cb7");
    assert_eq!(mime(Format::Cbt), "application/x-cbt");
}

#[test]
fn plain_text_becomes_paragraphs() {
    assert_eq!(
        description_html("One.\n\nTwo & three."),
        "<p>One.</p><p>Two &amp; three.</p>"
    );
    assert_eq!(description_html("<p>Already</p>"), "<p>Already</p>");
}

#[test]
fn a_description_keeps_only_plain_formatting() {
    assert_eq!(
        description_html(
            "<div class=\"x\"><p style=\"color:red\">A <b>bold</b> <a href=\"javascript:alert(1)\">link</a><br>line</p><script>alert(2)</script><img src=x onerror=y></div>"
        ),
        "<p>A <b>bold</b> link<br/>line</p>"
    );
    assert_eq!(
        description_html("a < b and <i>c</i>"),
        "a &lt; b and <i>c</i>"
    );
    assert_eq!(
        description_html("<style>p{}</style><EM>x</EM><strong>y</strong>"),
        "<em>x</em><strong>y</strong>"
    );
}
