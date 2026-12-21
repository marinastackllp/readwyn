use std::fs;
use std::io::Write;

use zip::write::SimpleFileOptions;

/// The size of the bomb entry after decompression: larger than the 256 MB limit of
/// `ryn-formats` (`crates/ryn-formats/src/epub.rs`, `MAX_ENTRY_SIZE`).
const BOMB_SIZE: usize = 300 * 1024 * 1024;

/// The bomb is an image that the chapter does not use:
/// the KEPUB leaves it out and keeps the rest of the book.
#[test]
fn sec_kepubify_leaves_out_an_entry_that_decompresses_past_the_limit() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-kobo-sec-s28-3-{}-kepubify-bomb",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    let epub_path = dir.join("bomb.epub");

    {
        let file = fs::File::create(&epub_path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let deflated =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        writer.start_file("mimetype", stored).unwrap();
        writer.write_all(b"application/epub+zip").unwrap();
        writer
            .start_file("META-INF/container.xml", deflated)
            .unwrap();
        writer
            .write_all(
                b"<?xml version=\"1.0\"?>\
                  <container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\
                  <rootfiles><rootfile full-path=\"OEBPS/content.opf\" \
                  media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
            )
            .unwrap();
        writer.start_file("OEBPS/content.opf", deflated).unwrap();
        writer
            .write_all(
                b"<?xml version=\"1.0\"?>\
                  <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\">\
                  <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
                  <dc:identifier id=\"id\">bomb</dc:identifier><dc:title>Bomb</dc:title>\
                  <dc:language>en</dc:language></metadata>\
                  <manifest><item id=\"c1\" href=\"text/c1.xhtml\" media-type=\"application/xhtml+xml\"/>\
                  <item id=\"img\" href=\"images/a.jpg\" media-type=\"image/jpeg\"/></manifest>\
                  <spine><itemref idref=\"c1\"/></spine></package>",
            )
            .unwrap();
        writer.start_file("OEBPS/text/c1.xhtml", deflated).unwrap();
        writer
            .write_all(
                b"<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>C</title></head>\
                  <body><p>One sentence.</p></body></html>",
            )
            .unwrap();
        // The bomb: about 300 KB deflated, 300 MB after decompression.
        writer.start_file("OEBPS/images/a.jpg", deflated).unwrap();
        let chunk = vec![0u8; 1024 * 1024];
        let mut written = 0;
        while written < BOMB_SIZE {
            writer.write_all(&chunk).unwrap();
            written += chunk.len();
        }
        writer.finish().unwrap();
    }

    let compressed = fs::metadata(&epub_path).unwrap().len();
    assert!(
        compressed < 16 * 1024 * 1024,
        "the test EPUB must be small on disk, it is {compressed} bytes"
    );

    let kepub = ryn_kobo::kepubify::convert(&epub_path).unwrap_or_else(|e| {
        panic!(
            "kepubify::convert refused the book because of an entry of {BOMB_SIZE} bytes after \
             decompression that no chapter uses: {e}"
        )
    });
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(kepub)).unwrap();
    assert!(
        archive.by_name("OEBPS/images/a.jpg").is_err(),
        "the KEPUB holds the entry over the limit"
    );
    let mut chapter = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("OEBPS/text/c1.xhtml").unwrap(),
        &mut chapter,
    )
    .unwrap();
    assert!(chapter.contains("One sentence."), "{chapter}");
}
