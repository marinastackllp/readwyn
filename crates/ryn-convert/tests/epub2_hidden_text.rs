//! An EPUB 2 converts to an EPUB 3 that hides the text that the original hides: the reader
//! hides an element with the attribute `hidden` (`ryn_formats::hidden_by_markup`), and the
//! conversion keeps it.

use std::io::{Cursor, Read, Write};

use ryn_formats::ChapterText;

/// The words that the reader shows of a chapter: its canonical text without the hidden
/// text.
fn shown(html: &str) -> String {
    let text = ChapterText::parse(html);
    text.shown_slice(0..text.len())
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn canonical(html: &str) -> String {
    ChapterText::parse(html).text()
}

/// Each entry of a ZIP archive, in order: its name and its bytes.
fn entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip)).unwrap();
    let mut out = Vec::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i).unwrap();
        let mut data = Vec::new();
        f.read_to_end(&mut data).unwrap();
        out.push((f.name().to_owned(), data));
    }
    out
}

fn zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        let method = if name == "mimetype" {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        };
        let options = zip::write::SimpleFileOptions::default().compression_method(method);
        zip.start_file(name.as_str(), options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// The chapters of a converted EPUB, by path.
fn chapters(epub: &[u8]) -> Vec<(String, String)> {
    entries(epub)
        .into_iter()
        .filter(|(name, _)| {
            let lower = name.to_ascii_lowercase();
            (lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm"))
                && !lower.ends_with("nav.xhtml")
        })
        .map(|(name, data)| (name, String::from_utf8(data).unwrap()))
        .collect()
}

/// Converts the EPUB 2 `book` and checks that no converted chapter shows the words of
/// `hidden`, and that the converted EPUB 3 still holds them.
fn assert_hidden_after_conversion(book: &[u8], hidden: &[&str]) {
    assert!(
        matches!(
            ryn_convert::classify(book).unwrap(),
            ryn_convert::SourceKind::Epub2(_)
        ),
        "the test book is an EPUB 2 book"
    );
    let conversion = ryn_convert::convert(book).unwrap();
    let chapters = chapters(&conversion.epub);
    assert!(!chapters.is_empty(), "the converted EPUB 3 has chapters");
    for words in hidden {
        let holder = chapters
            .iter()
            .find(|(_, html)| canonical(html).contains(words))
            .unwrap_or_else(|| {
                panic!("the converted EPUB 3 lost the hidden text {words:?}: no character is lost")
            });
        for (path, html) in &chapters {
            assert!(
                !shown(html).contains(words),
                "the reader shows the text {words:?} of the converted chapter {path}, which the \
                 EPUB 2 hides (the conversion dropped the attribute `hidden`); the chapter that \
                 holds it is {}",
                holder.0
            );
        }
    }
}

const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles>
<rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
</rootfiles>
</container>
"#;

const OPF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="bookid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">
<dc:title>The Quiz</dc:title>
<dc:creator opf:role="aut">Ann Author</dc:creator>
<dc:language>en</dc:language>
<dc:identifier id="bookid">urn:uuid:4d2c1b0a-9e8f-4a7b-8c6d-5e4f3a2b1c0d</dc:identifier>
</metadata>
<manifest>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
<item id="ch1" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/>
</manifest>
<spine toc="ncx">
<itemref idref="ch1"/>
</spine>
</package>
"#;

const NCX: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
<head><meta name="dtb:uid" content="urn:uuid:4d2c1b0a-9e8f-4a7b-8c6d-5e4f3a2b1c0d"/></head>
<docTitle><text>The Quiz</text></docTitle>
<navMap>
<navPoint id="p1" playOrder="1"><navLabel><text>The Questions</text></navLabel><content src="Text/ch1.xhtml"/></navPoint>
</navMap>
</ncx>
"#;

/// A chapter with the answers of a quiz hidden, as a book hides text until the reader
/// asks for it.
const CHAPTER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd">
<html xmlns="http://www.w3.org/1999/xhtml">
<head><title>The Questions</title></head>
<body>
<h1>The Questions</h1>
<p>Which planet is the largest?</p>
<p hidden="hidden">Answer one is Jupiter.</p>
<p>Which ocean is the deepest? <span hidden="hidden">Answer two is the Pacific.</span></p>
<div hidden="hidden"><p>Answer three is the whale.</p></div>
<p>That is the end of the quiz.</p>
</body>
</html>
"#;

#[test]
fn the_converted_epub3_of_a_small_epub2_hides_the_text_that_the_epub2_hides() {
    let book = zip(&[
        ("mimetype".to_owned(), b"application/epub+zip".to_vec()),
        (
            "META-INF/container.xml".to_owned(),
            CONTAINER.as_bytes().to_vec(),
        ),
        ("OEBPS/content.opf".to_owned(), OPF.as_bytes().to_vec()),
        ("OEBPS/toc.ncx".to_owned(), NCX.as_bytes().to_vec()),
        (
            "OEBPS/Text/ch1.xhtml".to_owned(),
            CHAPTER.as_bytes().to_vec(),
        ),
    ]);
    // Precondition: the reader hides the answers of the original chapter.
    let original = shown(CHAPTER);
    assert!(
        original.contains("largest") && !original.contains("Answer"),
        "{original}"
    );

    assert_hidden_after_conversion(
        &book,
        &[
            "Answer one is Jupiter.",
            "Answer two is the Pacific.",
            "Answer three is the whale.",
        ],
    );
    // The text that the original shows stays shown.
    let conversion = ryn_convert::convert(&book).unwrap();
    let all: String = chapters(&conversion.epub)
        .iter()
        .map(|(_, html)| shown(html))
        .collect::<Vec<_>>()
        .join(" ");
    for words in [
        "Which planet is the largest?",
        "That is the end of the quiz.",
    ] {
        assert!(all.contains(words), "{words:?} is not shown: {all}");
    }
}

/// The EPUB 2 of the corpus: Pride and Prejudice (`corpus/epub2.0/`), with hidden text put
/// in its first chapter.
#[test]
fn the_converted_epub3_of_a_corpus_epub2_hides_the_text_that_the_epub2_hides() {
    let Some(path) =
        ryn_test_rules::private::file("corpus/epub2.0/pride-and-prejudice-pg1342wb20090324.epub")
    else {
        return;
    };
    let source = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let first = "<p>It is a truth universally acknowledged";
    let mut put = false;
    let changed: Vec<(String, Vec<u8>)> = entries(&source)
        .into_iter()
        .map(|(name, data)| {
            if !name.to_ascii_lowercase().ends_with(".htm") {
                return (name, data);
            }
            let html = String::from_utf8(data).unwrap();
            let Some(at) = html.find(first) else {
                return (name, html.into_bytes());
            };
            put = true;
            let hidden = "<p hidden=\"hidden\">A hidden note of the publisher.</p>\n\
                          <p>A shown line <span hidden=\"hidden\">and a hidden aside</span> \
                          of the test.</p>\n";
            let html = format!("{}{hidden}{}", &html[..at], &html[at..]);
            (name, html.into_bytes())
        })
        .collect();
    assert!(
        put,
        "the first chapter of {} starts with {first:?}",
        path.display()
    );
    let book = zip(&changed);

    assert_hidden_after_conversion(
        &book,
        &["A hidden note of the publisher.", "and a hidden aside"],
    );
    let conversion = ryn_convert::convert(&book).unwrap();
    let all: String = chapters(&conversion.epub)
        .iter()
        .map(|(_, html)| shown(html))
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        all.contains("A shown line of the test."),
        "the shown words stay"
    );
    assert!(all.contains("It is a truth universally acknowledged"));
}
