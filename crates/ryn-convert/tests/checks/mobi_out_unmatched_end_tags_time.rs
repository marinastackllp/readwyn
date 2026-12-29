use std::io::Write;
use std::time::Duration;

use ryn_convert::{MobiMeta, epub_bytes_to_mobi6};

fn epub_with_document(html: &str) -> Vec<u8> {
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    out.start_file("mimetype", stored).unwrap();
    out.write_all(b"application/epub+zip").unwrap();
    out.start_file("META-INF/container.xml", deflated).unwrap();
    out.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .unwrap();
    out.start_file("OEBPS/content.opf", deflated).unwrap();
    out.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="id">s06-2</dc:identifier>
    <dc:title>Deep stack</dc:title>
    <dc:language>en</dc:language>
  </metadata>
  <manifest>
    <item id="text" href="text.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="text"/>
  </spine>
</package>"#,
    )
    .unwrap();
    out.start_file("OEBPS/text.xhtml", deflated).unwrap();
    out.write_all(html.as_bytes()).unwrap();
    out.finish().unwrap().into_inner()
}

#[test]
fn sec_unmatched_end_tags_after_deep_nesting_convert_in_linear_time() {
    const COUNT: usize = 20_000;
    let mut html = String::with_capacity(COUNT * 10 + 200);
    html.push_str(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>t</title></head><body><p>",
    );
    for _ in 0..COUNT {
        html.push_str("<span>");
    }
    html.push_str("text");
    for _ in 0..COUNT {
        html.push_str("</q>");
    }
    html.push_str("</p></body></html>");
    let epub = epub_with_document(&html);

    let book = ryn_test_rules::cpu::within(
        Duration::from_secs(2),
        "the MOBI 6 writer on many open elements and end tags that match none",
        move || epub_bytes_to_mobi6(&epub, &MobiMeta::default()).expect("a book"),
    );
    let text = ryn_convert::inspect::original(&book.bytes)
        .expect("a book")
        .text;
    assert_eq!(text, "text");
}
