//! The KEPUB of a hostile EPUB holds no script, no event attribute, no form or frame, and
//! no URL that leaves the book (`docs/security.md`, "Files that the app writes from a
//! book").

use super::*;
use ryn_formats::BookText;

const CHAPTER: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:svg=\"http://www.w3.org/2000/svg\"><head><title>T</title><script>document.title = \"ZOO-RAN\";</script><base href=\"https://zoo.invalid/\"/></head><body onload=\"x()\"><p onclick=\"x()\">Visible one.</p><svg:svg><svg:script><![CDATA[ alert(\"ZOO-RAN\"); ]]></svg:script></svg:svg><form action=\"https://zoo.invalid/post\"><button>Send</button></form><iframe src=\"https://zoo.invalid/frame\"></iframe><p><a href=\"javascript:alert(1)\">Visible two.</a></p></body></html>";

const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(\"ZOO-RAN\")</script><image href=\"../../../etc/passwd\"/><rect width=\"1\" height=\"1\"/></svg>";

const CSS: &str = "@import url(https://zoo.invalid/a.css);\np { color: red; }\n";

fn epub() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    for (name, data) in [
        ("mimetype", "application/epub+zip"),
        (
            "META-INF/container.xml",
            "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "OEBPS/content.opf",
            "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"uid\">urn:uuid:1</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest><item id=\"c1\" href=\"text/ch1.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"pic\" href=\"images/pic.svg\" media-type=\"image/svg+xml\"/><item id=\"css\" href=\"styles/a.css\" media-type=\"text/css\"/></manifest><spine><itemref idref=\"c1\"/></spine></package>",
        ),
        ("OEBPS/text/ch1.xhtml", CHAPTER),
        ("OEBPS/images/pic.svg", SVG),
        ("OEBPS/styles/a.css", CSS),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn entry(archive: &mut zip::ZipArchive<Cursor<Vec<u8>>>, name: &str) -> String {
    let mut out = String::new();
    archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    out
}

#[test]
fn the_kepub_of_a_hostile_book_runs_nothing_and_loads_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hostile.epub");
    std::fs::write(&path, epub()).unwrap();
    let bytes = convert(&path).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.clone())).unwrap();

    let chapter = entry(&mut archive, "OEBPS/text/ch1.xhtml");
    let lower = chapter.to_ascii_lowercase();
    for gone in [
        "<script",
        "svg:script",
        "zoo-ran",
        "onload",
        "onclick",
        "<form",
        "<iframe",
        "<base",
        "zoo.invalid",
        "javascript:",
    ] {
        assert!(!lower.contains(gone), "{gone} in {chapter}");
    }
    assert!(chapter.contains("koboSpan"), "{chapter}");
    assert!(chapter.contains("Visible one.") && chapter.contains("Visible two."));

    let svg = entry(&mut archive, "OEBPS/images/pic.svg");
    assert!(!svg.contains("script") && !svg.contains("passwd"), "{svg}");
    assert!(svg.contains("<rect width=\"1\" height=\"1\"/>"), "{svg}");

    let css = entry(&mut archive, "OEBPS/styles/a.css");
    assert!(!css.contains("zoo.invalid"), "{css}");
    assert!(css.contains("p { color: red; }"), "{css}");

    // The text of the book stays: the chapter of the KEPUB has the text of the EPUB
    // without the script.
    let kepub_path = dir.path().join("hostile.kepub.epub");
    std::fs::write(&kepub_path, &bytes).unwrap();
    let kepub = BookText::open(&kepub_path).unwrap();
    let text = kepub.chapter("OEBPS/text/ch1.xhtml").unwrap().text();
    assert!(
        text.contains("Visible one.") && text.contains("Send") && text.contains("Visible two.")
    );
    assert!(!text.contains("ZOO-RAN"), "{text}");
}
