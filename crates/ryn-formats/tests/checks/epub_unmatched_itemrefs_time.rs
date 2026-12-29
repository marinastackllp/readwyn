use std::io::Write;
use std::time::Duration;

use ryn_formats::Epub;

const ITEMS: usize = 5_000;
const ITEMREFS: usize = 10_000;

fn crafted_epub() -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut zip = zip::ZipWriter::new(std::io::BufWriter::new(file.reopen().unwrap()));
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

    let mut opf = String::with_capacity(ITEMS * 32 + ITEMREFS * 24 + 1024);
    opf.push_str(
        "<?xml version=\"1.0\"?>\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\">\
<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
<dc:identifier id=\"id\">s12-2</dc:identifier><dc:title>Spine</dc:title>\
<dc:language>en</dc:language></metadata><manifest>",
    );
    for _ in 0..ITEMS {
        opf.push_str("<item id=\"a\" href=\"a.xhtml\"/>");
    }
    opf.push_str("</manifest><spine>");
    for _ in 0..ITEMREFS {
        opf.push_str("<itemref idref=\"b\"/>");
    }
    opf.push_str("</spine></package>");
    zip.start_file("OEBPS/content.opf", deflated).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();

    zip.start_file("OEBPS/a.xhtml", deflated).unwrap();
    zip.write_all(
        b"<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\">\
<head><title>A</title></head><body><p>Some text.</p></body></html>",
    )
    .unwrap();

    zip.finish().unwrap();
    file
}

#[test]
fn sec_spine_lookup_is_not_quadratic_in_unmatched_itemrefs() {
    let file = crafted_epub();
    let book = Epub::open(file.path()).expect("the crafted EPUB opens");
    let len = ryn_test_rules::cpu::within(
        Duration::from_millis(150),
        "spine_documents of 5,000 items and 10,000 unmatched itemrefs",
        move || book.spine_documents().len(),
    );
    assert_eq!(len, 0, "no itemref names a manifest item");
}
