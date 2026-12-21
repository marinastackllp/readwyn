use std::io::Write;

use ryn_convert::{MobiMeta, epub_bytes_to_mobi6};

fn epub_with_repeated_spine(document: &str, repeats: usize) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("OPS/c.xhtml", deflated).unwrap();
    zip.write_all(document.as_bytes()).unwrap();
    let spine: String = (0..repeats).map(|_| r#"<itemref idref="c"/>"#).collect();
    zip.start_file("OPS/package.opf", deflated).unwrap();
    write!(
        zip,
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine>{spine}</spine></package>"#
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn sec_repeated_spine_entries_do_not_multiply_the_mobi_text() {
    let paragraph = "<p>All work and no play makes a dull book. </p>";
    let body: String = (0..90).map(|_| paragraph).collect();
    let document = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>c</title></head><body>{body}</body></html>"#
    );
    let repeats = 500;
    let epub = epub_with_repeated_spine(&document, repeats);
    let meta = MobiMeta {
        title: "T".into(),
        ..MobiMeta::default()
    };
    match epub_bytes_to_mobi6(&epub, &meta) {
        // Refusing the book is safe.
        Err(_) => {}
        Ok(output) => {
            let text_length = output
                .sections
                .iter()
                .map(|section| section.end as usize)
                .max()
                .unwrap_or(0);
            // Each distinct document once, with room for the markup of the MOBI.
            let bound = 16 * document.len() + 64 * 1024;
            assert!(
                text_length <= bound,
                "an EPUB of {} bytes with one document of {} bytes, listed {repeats} times by \
                 the spine, gave a MOBI text of {text_length} bytes ({} sections); the bound \
                 is {bound} bytes",
                epub.len(),
                document.len(),
                output.sections.len(),
            );
        }
    }
}
