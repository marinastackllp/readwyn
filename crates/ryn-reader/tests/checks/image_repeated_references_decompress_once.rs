use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use ryn_reader::ReaderDoc;

/// The size of the image entry after decompression: 64 MB, mostly zeros.
const IMAGE_SIZE: usize = 64 * 1024 * 1024;
const REFERENCES: usize = 1000;

fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-reader-hardening-{}-{test}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes an EPUB with one chapter that refers `REFERENCES` times to `z.png`, a PNG
/// header followed by zeros (`IMAGE_SIZE` bytes in all, deflated to a few tens of KB).
fn write_book(path: &std::path::Path) {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut chapter = String::from("<html><body><p>Start.</p>");
    for _ in 0..REFERENCES {
        chapter.push_str("<img src=\"z.png\" alt=\"z\"/>");
    }
    chapter.push_str("<p>End.</p></body></html>");
    for (name, content) in [
        (
            "META-INF/container.xml",
            "<container><rootfiles><rootfile full-path=\"c.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>"
                .to_owned(),
        ),
        (
            "c.opf",
            "<package><manifest><item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
             <item id=\"z\" href=\"z.png\" media-type=\"image/png\"/></manifest>\
             <spine><itemref idref=\"a\"/></spine></package>"
                .to_owned(),
        ),
        ("a.xhtml", chapter),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.start_file("z.png", options).unwrap();
    let mut header = Vec::new();
    header.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    header.extend_from_slice(&13u32.to_be_bytes());
    header.extend_from_slice(b"IHDR");
    header.extend_from_slice(&1u32.to_be_bytes());
    header.extend_from_slice(&1u32.to_be_bytes());
    zip.write_all(&header).unwrap();
    let zeros = vec![0u8; 1024 * 1024];
    let mut written = header.len();
    while written < IMAGE_SIZE {
        let n = zeros.len().min(IMAGE_SIZE - written);
        zip.write_all(&zeros[..n]).unwrap();
        written += n;
    }
    zip.finish().unwrap();
}

#[test]
fn sec_repeated_images_are_not_decompressed_for_every_reference() {
    let dir = scratch("repeated_images");
    let book = dir.join("bomb.epub");
    write_book(&book);
    let images = dir.join("img");

    // A work over the budget decompresses the entry again for every <img>.
    let thread_book = book.clone();
    let thread_images = images.clone();
    ryn_test_rules::cpu::within(
        Duration::from_secs(10),
        &format!(
            "the open of a chapter with {REFERENCES} references to one {IMAGE_SIZE}-byte \
             image entry"
        ),
        move || {
            let doc = ReaderDoc::open(&thread_book, &thread_images).unwrap();
            doc.chapter(0).map(|c| c.blocks.len()).is_ok()
        },
    );
    let _ = std::fs::remove_dir_all(&dir);
}
