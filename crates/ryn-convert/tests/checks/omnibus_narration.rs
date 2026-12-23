//! "Merge into one book…" and "Split into books…" keep the recorded narration of a book
//! (EPUB 3 media overlays): each document keeps its SMIL file, each SMIL file its audio, and
//! a new book holds only the narration of its own text.

use std::io::{Read, Write};

use ryn_convert::omnibus::{
    MergeBook, MergeOptions, NewBook, SplitOptions, SplitPart, merge, split,
};
use ryn_fixtures::narration::{self, Voice};
use ryn_formats::Clip;

const CONTAINER: &str = "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

fn new_book(title: &str) -> NewBook {
    NewBook {
        title: title.into(),
        authors: vec!["Ann Author".into()],
        series: None,
        uid: format!("urn:uuid:{title}"),
    }
}

fn merged(books: Vec<Vec<u8>>) -> Vec<u8> {
    let books: Vec<MergeBook> = books
        .into_iter()
        .map(|epub| MergeBook {
            epub,
            title: "A book".into(),
            cover: None,
        })
        .collect();
    let options = MergeOptions {
        book: new_book("Merged"),
        cover: None,
        cover_pages: false,
    };
    merge(&books, &options).unwrap()
}

/// The book cut at its entries `entries`.
fn parts(epub: &[u8], entries: &[usize]) -> Vec<Vec<u8>> {
    let parts = entries
        .iter()
        .map(|&entry| SplitPart {
            entry,
            book: new_book(&format!("Part {entry}")),
        })
        .collect();
    split(epub, &SplitOptions { parts }).unwrap()
}

/// The clips of the narration of `epub`, as the reader reads them.
fn clips(epub: &[u8]) -> Vec<Clip> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, epub).unwrap();
    ryn_formats::read_media_overlays(&path).unwrap()
}

/// `(document, fragment, audio)` of each clip.
fn places(epub: &[u8]) -> Vec<(String, String, String)> {
    clips(epub)
        .into_iter()
        .map(|c| (c.document, c.fragment, c.audio))
        .collect()
}

fn names(epub: &[u8]) -> Vec<String> {
    let zip = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    zip.file_names().map(str::to_owned).collect()
}

fn entry(epub: &[u8], name: &str) -> Vec<u8> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    let mut data = Vec::new();
    zip.by_name(name).unwrap().read_to_end(&mut data).unwrap();
    data
}

fn text(epub: &[u8], name: &str) -> String {
    String::from_utf8(entry(epub, name)).unwrap()
}

/// An EPUB 3 book with a narration: `manifest`, `spine`, and `nav` as they stand in the
/// package and the navigation document, and the files under `OEBPS/`.
fn book(manifest: &str, spine: &str, nav: &str, files: &[(&str, String)]) -> Vec<u8> {
    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"uid\">urn:uuid:1</dc:identifier><dc:title>A book</dc:title><dc:language>en</dc:language><meta property=\"dcterms:modified\">2026-01-01T00:00:00Z</meta><meta property=\"media:duration\">6s</meta><meta property=\"media:duration\" refines=\"#ov\">6s</meta><meta property=\"media:active-class\">spoken</meta></metadata><manifest><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/><item id=\"ov\" href=\"smil/book.smil\" media-type=\"application/smil+xml\"/>{manifest}</manifest><spine>{spine}</spine></package>"
    );
    let nav = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>Contents</title></head><body><nav epub:type=\"toc\"><ol>{nav}</ol></nav></body></html>"
    );
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut put = |name: &str, data: &[u8]| {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    };
    put("mimetype", b"application/epub+zip");
    put("META-INF/container.xml", CONTAINER.as_bytes());
    put("OEBPS/content.opf", opf.as_bytes());
    put("OEBPS/nav.xhtml", nav.as_bytes());
    for (name, data) in files {
        put(&format!("OEBPS/{name}"), data.as_bytes());
    }
    zip.finish().unwrap().into_inner()
}

fn document(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>A chapter</title></head><body>{body}</body></html>"
    )
}

fn smil(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><smil xmlns=\"http://www.w3.org/ns/SMIL\" xmlns:epub=\"http://www.idpf.org/2007/ops\" version=\"3.0\"><body>{body}</body></smil>"
    )
}

/// A `par` of the text `text` with the clip from `begin` for two seconds of `audio`.
fn par(text: &str, audio: &str, begin: u32) -> String {
    let end = begin + 2;
    format!(
        "<par><text src=\"{text}\"/><audio src=\"{audio}\" clipBegin=\"{begin}s\" clipEnd=\"{end}s\"/></par>"
    )
}

#[test]
fn a_merged_book_plays_the_narration_of_each_of_its_books() {
    let source = narration::epub(&Voice::Tone).unwrap();
    let new = merged(vec![source.clone(), source.clone()]);
    let mut expected = Vec::new();
    for number in 1..=2 {
        for clip in clips(&source) {
            expected.push(Clip {
                document: format!("book-{number}/{}", clip.document),
                audio: format!("book-{number}/{}", clip.audio),
                ..clip
            });
        }
    }
    assert!(!expected.is_empty());
    assert_eq!(clips(&new), expected);
    for clip in &expected {
        assert!(names(&new).contains(&clip.audio), "{}", clip.audio);
    }
    // EPUB 3 asks for the length of each SMIL file and of the book, and allows one name of
    // the class of the active text.
    let opf = text(&new, "content.opf");
    assert_eq!(opf.matches("property=\"media:duration\"").count(), 5);
    assert_eq!(opf.matches("refines=\"#b2-mo1\"").count(), 1, "{opf}");
    assert_eq!(opf.matches("media:active-class").count(), 1, "{opf}");
}

#[test]
fn each_book_of_a_split_plays_the_narration_of_its_own_chapters() {
    let source = narration::epub(&Voice::Tone).unwrap();
    let new = parts(&source, &[0, 1]);
    let all = clips(&source);
    for (book, n) in new.iter().zip(1..) {
        let chapter = format!("OEBPS/text/chapter{n}.xhtml");
        let expected: Vec<Clip> = all
            .iter()
            .filter(|c| c.document == chapter)
            .cloned()
            .collect();
        assert!(!expected.is_empty());
        assert_eq!(clips(book), expected);
        let audio = format!("OEBPS/audio/chapter{n}.wav");
        assert_eq!(entry(book, &audio), entry(&source, &audio));
        let other = format!("OEBPS/audio/chapter{}.wav", 3 - n);
        assert!(!names(book).contains(&other), "{other}");
    }
}

#[test]
fn a_split_in_the_middle_of_a_chapter_cuts_its_narration_at_the_same_place() {
    let chapter = document(
        "<section id=\"all\"><h2 id=\"one\">One</h2><p id=\"p1\">First words.</p><h2 id=\"two\">Two</h2><p id=\"p2\">Second words.</p></section>",
    );
    let at = |id: &str, begin| par(&format!("../ch1.xhtml#{id}"), "../voice.mp3", begin);
    let narration = smil(&format!(
        "<seq epub:textref=\"../ch1.xhtml#all\">{}<seq epub:textref=\"../ch1.xhtml#p1\">{}</seq>{}</seq>",
        at("one", 0),
        at("p1", 2),
        at("p2", 4)
    ));
    let source = book(
        "<item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\" media-overlay=\"ov\"/><item id=\"a\" href=\"voice.mp3\" media-type=\"audio/mpeg\"/>",
        "<itemref idref=\"c1\"/>",
        "<li><a href=\"ch1.xhtml#one\">One</a></li><li><a href=\"ch1.xhtml#two\">Two</a></li>",
        &[
            ("ch1.xhtml", chapter),
            ("voice.mp3", "a sound".into()),
            ("smil/book.smil", narration),
        ],
    );
    let new = parts(&source, &[0, 1]);
    let of = |id: &str| {
        (
            "OEBPS/ch1.xhtml".to_owned(),
            id.to_owned(),
            "OEBPS/voice.mp3".to_owned(),
        )
    };
    assert_eq!(places(&new[0]), [of("one"), of("p1")]);
    assert_eq!(places(&new[1]), [of("p2")]);
    // No reference of the narration points to a text of the other book, and the length is
    // the length of the clips that stay.
    let second = text(&new[1], "OEBPS/smil/book.smil");
    assert!(
        !second.contains("#one") && !second.contains("#p1"),
        "{second}"
    );
    assert!(
        second.contains("<seq epub:textref=\"../ch1.xhtml\">"),
        "{second}"
    );
    assert_eq!(second.matches("<seq").count(), 1, "{second}");
    let opf = text(&new[1], "OEBPS/content.opf");
    assert_eq!(opf.matches(">2.000s</meta>").count(), 2, "{opf}");
}

#[test]
fn a_split_shares_the_narration_of_one_file_between_its_books() {
    let narration = smil(&format!(
        "<seq epub:textref=\"../ch1.xhtml\">{}</seq><seq epub:textref=\"../ch2.xhtml\">{}</seq>",
        par("../ch1.xhtml#p", "../one.mp3", 0),
        par("../ch2.xhtml#p", "../two.mp3", 0)
    ));
    let source = book(
        "<item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\" media-overlay=\"ov\"/><item id=\"c2\" href=\"ch2.xhtml\" media-type=\"application/xhtml+xml\" media-overlay=\"ov\"/><item id=\"a1\" href=\"one.mp3\" media-type=\"audio/mpeg\"/><item id=\"a2\" href=\"two.mp3\" media-type=\"audio/mpeg\"/>",
        "<itemref idref=\"c1\"/><itemref idref=\"c2\"/>",
        "<li><a href=\"ch1.xhtml\">One</a></li><li><a href=\"ch2.xhtml\">Two</a></li>",
        &[
            ("ch1.xhtml", document("<p id=\"p\">First words.</p>")),
            ("ch2.xhtml", document("<p id=\"p\">Second words.</p>")),
            ("one.mp3", "a sound".into()),
            ("two.mp3", "another sound".into()),
            ("smil/book.smil", narration),
        ],
    );
    let new = parts(&source, &[0, 1]);
    for (book, (chapter, audio, other)) in new
        .iter()
        .zip([("ch1", "one", "two"), ("ch2", "two", "one")])
    {
        assert_eq!(
            places(book),
            [(
                format!("OEBPS/{chapter}.xhtml"),
                "p".to_owned(),
                format!("OEBPS/{audio}.mp3")
            )]
        );
        assert!(!names(book).contains(&format!("OEBPS/{other}.mp3")));
        let smil = text(book, "OEBPS/smil/book.smil");
        assert_eq!(smil.matches("<seq").count(), 1, "{smil}");
    }
}

/// A file name with a hidden letter gets a clean name in a new book, and the narration
/// follows it.
#[test]
fn the_narration_follows_a_file_that_gets_a_clean_name() {
    let narration = smil(&format!(
        "<seq epub:textref=\"../ch%E2%80%8B1.xhtml\">{}</seq>",
        par("../ch%E2%80%8B1.xhtml#p", "../vo%E2%80%8Bice.mp3", 0)
    ));
    let source = book(
        "<item id=\"c1\" href=\"ch%E2%80%8B1.xhtml\" media-type=\"application/xhtml+xml\" media-overlay=\"ov\"/><item id=\"a\" href=\"vo%E2%80%8Bice.mp3\" media-type=\"audio/mpeg\"/>",
        "<itemref idref=\"c1\"/>",
        "<li><a href=\"ch%E2%80%8B1.xhtml\">One</a></li>",
        &[
            (
                "ch\u{200B}1.xhtml",
                document("<p id=\"p\">First words.</p>"),
            ),
            ("vo\u{200B}ice.mp3", "a sound".into()),
            ("smil/book.smil", narration),
        ],
    );
    let new = merged(vec![source.clone(), source]);
    let of = |n: u32| {
        (
            format!("book-{n}/OEBPS/ch1.xhtml"),
            "p".to_owned(),
            format!("book-{n}/OEBPS/voice.mp3"),
        )
    };
    assert_eq!(places(&new), [of(1), of(2)]);
    let smil = text(&new, "book-1/OEBPS/smil/book.smil");
    assert!(smil.contains("epub:textref=\"../ch1.xhtml\""), "{smil}");
}

/// The first page of a merged book goes if it shows only its cover. Its narration goes too.
#[test]
fn a_cover_page_that_goes_takes_its_narration() {
    let narration = smil(&format!(
        "{}{}",
        par("../cover.xhtml#c", "../voice.mp3", 0),
        par("../ch1.xhtml#p", "../voice.mp3", 2)
    ));
    let source = book(
        "<item id=\"cover\" href=\"cover.xhtml\" media-type=\"application/xhtml+xml\" media-overlay=\"ov\"/><item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\" media-overlay=\"ov\"/><item id=\"i\" href=\"cover.svg\" media-type=\"image/svg+xml\"/><item id=\"a\" href=\"voice.mp3\" media-type=\"audio/mpeg\"/>",
        "<itemref idref=\"cover\"/><itemref idref=\"c1\"/>",
        "<li><a href=\"ch1.xhtml\">One</a></li>",
        &[
            (
                "cover.xhtml",
                document("<div id=\"c\"><img src=\"cover.svg\" alt=\"\"/></div>"),
            ),
            (
                "cover.svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\"/>".into(),
            ),
            ("ch1.xhtml", document("<p id=\"p\">First words.</p>")),
            ("voice.mp3", "a sound".into()),
            ("smil/book.smil", narration),
        ],
    );
    let new = merged(vec![source.clone(), source]);
    assert!(!names(&new).contains(&"book-1/OEBPS/cover.xhtml".to_owned()));
    let of = |n: u32| {
        (
            format!("book-{n}/OEBPS/ch1.xhtml"),
            "p".to_owned(),
            format!("book-{n}/OEBPS/voice.mp3"),
        )
    };
    assert_eq!(places(&new), [of(1), of(2)]);
}
