use std::io::Write;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use ryn_convert::{MobiMeta, epub_bytes_to_mobi6};

fn epub(css: &str, xhtml: &str) -> Vec<u8> {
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
    <dc:identifier id="id">s06-1</dc:identifier>
    <dc:title>Many links</dc:title>
    <dc:language>en</dc:language>
  </metadata>
  <manifest>
    <item id="text" href="text.xhtml" media-type="application/xhtml+xml"/>
    <item id="css" href="s.css" media-type="text/css"/>
  </manifest>
  <spine>
    <itemref idref="text"/>
  </spine>
</package>"#,
    )
    .unwrap();
    out.start_file("OEBPS/s.css", deflated).unwrap();
    out.write_all(css.as_bytes()).unwrap();
    out.start_file("OEBPS/text.xhtml", deflated).unwrap();
    out.write_all(xhtml.as_bytes()).unwrap();
    out.finish().unwrap().into_inner()
}

/// 1,000 rules in one sheet, 1,000 links to that sheet, and 50,000 paragraphs: about
/// 600 KB of EPUB text. The sheet holds 1,000 distinct rules, so a correct writer checks
/// at most 1,000 rules for each paragraph. A writer that copies the rules of the sheet for
/// each link keeps 1,000,000 rules and does 5e10 rule checks.
#[test]
fn sec_repeated_stylesheet_links_do_not_multiply_the_rules() {
    let mut css = String::new();
    for i in 0..1_000 {
        css.push_str(&format!(".c{i}{{font-weight:bold}}\n"));
    }
    let mut xhtml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>t</title>\n",
    );
    for _ in 0..1_000 {
        xhtml.push_str("<link rel=\"stylesheet\" href=\"s.css\"/>\n");
    }
    xhtml.push_str("</head><body>\n");
    for _ in 0..50_000 {
        xhtml.push_str("<p>x</p>\n");
    }
    xhtml.push_str("</body></html>\n");
    let bytes = epub(&css, &xhtml);

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let meta = MobiMeta {
            title: "Many links".to_owned(),
            ..MobiMeta::default()
        };
        let result = epub_bytes_to_mobi6(&bytes, &meta).map(|output| output.bytes.len());
        let _ = tx.send(result.is_ok());
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(_) => {}
        Err(RecvTimeoutError::Timeout) => panic!(
            "the MOBI 6 writer took more than 10 s for 1,000 links to one style sheet of \
             1,000 rules and 50,000 paragraphs: it copies the rules once for each link and \
             checks every copy for each element"
        ),
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the MOBI 6 writer panicked on repeated style sheet links")
        }
    }
}
