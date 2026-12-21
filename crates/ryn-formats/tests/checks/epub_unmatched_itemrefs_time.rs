use std::io::Write;
use std::time::Duration;

use ryn_formats::Epub;

/// The number of manifest items. All of them have the id "a".
const ITEMS: usize = 150_000;
/// The number of itemrefs in the spine. All of them name the id "b", which no item has.
const ITEMREFS: usize = 150_000;

fn write_crafted_epub(path: &std::path::Path) {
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
}

#[test]
fn sec_spine_lookup_is_not_quadratic_in_unmatched_itemrefs() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-hardening-sec-s12-2-{}-spine-lookup",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("crafted.epub");
    write_crafted_epub(&path);

    // The open parses the OPF once, in linear time. Only the spine lookup is timed.
    let book = Epub::open(&path).expect("the crafted EPUB opens");

    // Over the budget of CPU time (`ryn_test_rules::cpu`), each itemref scans every
    // manifest item.
    // A quiet run under nextest took 0.14 s of CPU time (2026-12-18).
    let len = ryn_test_rules::cpu::within(
        Duration::from_secs(10),
        "spine_documents of many unmatched itemrefs",
        move || book.spine_documents().len(),
    );
    assert_eq!(len, 0, "no itemref names a manifest item");
}
