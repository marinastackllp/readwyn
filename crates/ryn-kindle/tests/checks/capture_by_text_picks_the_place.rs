use ryn_device::{Capture, DeviceAnnotation};
use ryn_formats::BookText;
use ryn_kindle::capture::capture_by_text;

const UNIQUE: &str = "The long unique sentence stands here.";

fn clipping(id: &str, position: &str, text: &str) -> DeviceAnnotation {
    DeviceAnnotation {
        id: id.into(),
        book_path: "documents/Roses.kfx".into(),
        on_card: false,
        kind: ryn_api::AnnotationKind::Highlight,
        text: text.into(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position: position.into(),
        created: None,
        modified: None,
        chapter_entry: None,
        start: None,
        end: None,
        color: None,
        points: None,
    }
}

fn open(bytes: Vec<u8>) -> BookText {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), bytes).unwrap();
    BookText::open(file.path()).unwrap()
}

#[track_caller]
fn assert_place(library: &BookText, (capture, text): &(Capture, String), at: usize, quote: &str) {
    assert_eq!(text, quote);
    let anchor = capture.anchor.as_ref().expect("the capture has an anchor");
    let chapter = library.chapter(&anchor.chapter).unwrap();
    let range = anchor.start as usize..anchor.end as usize;
    assert_eq!(chapter.slice(range.clone()), quote);
    assert_eq!(chapter.slice(0..range.start).len(), at);
}

fn book_that_names_its_document_twice() -> BookText {
    let spine = r#"<itemref idref="c"/>"#.repeat(2);
    let files = [
        ("mimetype", "application/epub+zip".to_owned()),
        (
            "META-INF/container.xml",
            r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_owned(),
        ),
        (
            "package.opf",
            format!(
                r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>Roses</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine>{spine}</spine></package>"#
            ),
        ),
        (
            "c.xhtml",
            format!(
                r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>c</title></head><body><p>{UNIQUE}</p></body></html>"#
            ),
        ),
    ];
    let files = files.map(|(path, text)| (path.to_owned(), text.into_bytes()));
    open(ryn_fixtures::structure::archive(files.into()))
}

#[test]
fn a_document_that_the_spine_names_twice_has_each_text_once() {
    let library = book_that_names_its_document_twice();
    assert_eq!(library.spine().len(), 2);
    let highlight = clipping("page", "tolino-page:3", UNIQUE);
    let found = capture_by_text(&library, "e0e0", &[&highlight]);
    let place = found.get("page").expect("the book has the sentence once");
    assert_place(&library, place, 0, UNIQUE);
}
