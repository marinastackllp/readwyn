use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

const ITEMS: usize = 25_000;
const SPINE: usize = 250_000;
const BUDGET: Duration = Duration::from_secs(16);

fn write_book(path: &Path) {
    let prefix = "chapter-".repeat(24);
    let last = ITEMS - 1;
    let mut opf = String::with_capacity(ITEMS * 280 + SPINE * 26 + 1024);
    opf.push_str(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\">\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
         <dc:identifier id=\"uid\">urn:uuid:00000000-0000-4000-8000-000000000007</dc:identifier>\
         <dc:title>Long manifest</dc:title><dc:language>en</dc:language></metadata><manifest>",
    );
    for i in 0..ITEMS {
        opf.push_str(&format!(
            "<item id=\"i{i:05}\" href=\"{prefix}{i:05}.xhtml\" media-type=\"application/xhtml+xml\"/>"
        ));
    }
    opf.push_str("</manifest><spine>");
    for _ in 0..SPINE {
        opf.push_str(&format!("<itemref idref=\"i{last:05}\"/>"));
    }
    opf.push_str("</spine></package>");
    assert!(
        opf.len() < 16 * 1024 * 1024,
        "the package file fits the limit"
    );

    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let chapter = format!("{prefix}{last:05}.xhtml");
    let entries: [(&str, &[u8]); 4] = [
        ("mimetype", b"application/epub+zip"),
        (
            "META-INF/container.xml",
            b"<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        ("content.opf", opf.as_bytes()),
        (
            chapter.as_str(),
            b"<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><p>A page to listen to.</p></body></html>",
        ),
    ];
    for (name, content) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn sec_the_media_overlays_of_a_long_manifest_and_spine_read_in_bounded_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long-manifest.epub");
    write_book(&path);

    let clips = ryn_test_rules::cpu::within(
        BUDGET,
        &format!(
            "the media overlays of a book of {ITEMS} manifest items and {SPINE} spine references"
        ),
        move || ryn_formats::read_media_overlays(&path).map(|clips| clips.len()),
    );
    assert_eq!(
        clips.ok(),
        Some(0),
        "the book has no media overlays: the reader gives no clips"
    );
}
