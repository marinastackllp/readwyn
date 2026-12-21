use std::io::Write;
use std::time::Duration;

use ryn_formats::BookText;

/// The number of itemrefs in the spine. All of them name the same document.
const SPINE: usize = 10_000;
/// The number of links in the page list. All of them name a document outside the spine.
const PAGES: usize = 10_000;
/// The length of the folder name of the documents. The spine path and the page path have
/// the same length and differ only in their last name, so each compare reads the whole
/// path.
const FOLDER: usize = 300;

fn write_crafted_epub(path: &std::path::Path) {
    let folder = "d".repeat(FOLDER);
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut zip = zip::ZipWriter::new(file);
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();

    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(
        b"<?xml version=\"1.0\"?>\
<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\
<rootfiles><rootfile full-path=\"OEBPS/content.opf\" \
media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    )
    .unwrap();

    let mut opf = String::with_capacity(SPINE * 24 + 1024);
    opf.push_str(
        "<?xml version=\"1.0\"?>\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\">\
<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
<dc:identifier id=\"id\">s10-4</dc:identifier><dc:title>Pages</dc:title>\
<dc:language>en</dc:language></metadata><manifest>",
    );
    opf.push_str(&format!(
        "<item id=\"c\" href=\"{folder}/c.xhtml\" media-type=\"application/xhtml+xml\"/>"
    ));
    opf.push_str(
        "<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" \
properties=\"nav\"/></manifest><spine>",
    );
    for _ in 0..SPINE {
        opf.push_str("<itemref idref=\"c\"/>");
    }
    opf.push_str("</spine></package>");
    zip.start_file("OEBPS/content.opf", deflated).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();

    zip.start_file(format!("OEBPS/{folder}/c.xhtml"), deflated)
        .unwrap();
    zip.write_all(
        b"<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\">\
<head><title>C</title></head><body><p>Some text of the chapter.</p></body></html>",
    )
    .unwrap();

    let mut nav = String::with_capacity(PAGES * (FOLDER + 40) + 1024);
    nav.push_str(
        "<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" \
xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>Nav</title></head><body>\
<nav epub:type=\"page-list\"><ol>",
    );
    for i in 0..PAGES {
        nav.push_str(&format!(
            "<li><a href=\"{folder}/m.xhtml\">{}</a></li>",
            i + 1
        ));
    }
    nav.push_str("</ol></nav></body></html>");
    zip.start_file("OEBPS/nav.xhtml", deflated).unwrap();
    zip.write_all(nav.as_bytes()).unwrap();

    zip.finish().unwrap();
}

#[test]
fn sec_page_list_of_missing_paths_over_a_repeated_spine_resolves_in_time() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-formats-sec-s10-4-{}-page_list_resolution",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pages.epub");
    write_crafted_epub(&path);

    let book = path.clone();
    let spine = ryn_test_rules::cpu::within(
        Duration::from_secs(10),
        "BookText::open_for_reading of an EPUB with 10,000 repeated itemrefs and 10,000 \
         page links to a path outside the spine",
        move || BookText::open_for_reading(&book).map(|text| text.spine().len()),
    )
    .expect("the crafted EPUB opens");
    assert!(spine >= 1, "the crafted EPUB has a spine document");
}
