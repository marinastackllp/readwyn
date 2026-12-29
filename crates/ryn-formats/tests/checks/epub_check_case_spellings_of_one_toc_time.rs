use std::io::{Cursor, Write};
use std::time::Duration;

use ryn_formats::epub_check::check;
use zip::write::SimpleFileOptions;

const NCX: &str = "tableofcontents.ncx";
const SPELLINGS: usize = 200;
const ENTRIES: usize = 1_000;

fn spelling(name: &str, i: usize) -> String {
    let mut letter = 0;
    name.chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let upper = (i >> letter) & 1 == 1;
                letter += 1;
                if upper { c.to_ascii_uppercase() } else { c }
            } else {
                c
            }
        })
        .collect()
}

#[test]
fn sec_case_spellings_of_one_table_of_contents_check_in_bounded_time() {
    let container = r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;
    let mut opf = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">urn:uuid:00000000-0000-4000-8000-000000000902</dc:identifier><dc:title>Spellings</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/>"#,
    );
    let mut names = std::collections::HashSet::new();
    for i in 0..SPELLINGS {
        let name = spelling(NCX, i);
        assert!(names.insert(name.clone()), "each spelling is new");
        opf.push_str(&format!(
            r#"<item id="ncx{i}" href="{name}" media-type="application/x-dtbncx+xml"/>"#
        ));
    }
    opf.push_str(r#"</manifest><spine toc="ncx0"><itemref idref="c"/></spine></package>"#);

    let mut ncx = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head></head><docTitle><text>Spellings</text></docTitle><navMap>"#,
    );
    for i in 0..ENTRIES {
        ncx.push_str(&format!(
            r#"<navPoint id="p{i}" playOrder="{i}"><navLabel><text>Part {i}</text></navLabel><content src="c.xhtml"/></navPoint>"#
        ));
    }
    ncx.push_str("</navMap></ncx>");

    let chapter = r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>C</title></head><body><p>Text.</p></body></html>"#;
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let ncx_path = format!("OEBPS/{NCX}");
    for (name, body) in [
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", container),
        ("OEBPS/content.opf", opf.as_str()),
        (ncx_path.as_str(), ncx.as_str()),
        ("OEBPS/c.xhtml", chapter),
    ] {
        let options = if name == "mimetype" {
            stored
        } else {
            SimpleFileOptions::default()
        };
        zip.start_file(name, options).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let mut file = tempfile::Builder::new().suffix(".epub").tempfile().unwrap();
    file.write_all(&bytes).unwrap();

    let broken = ryn_test_rules::cpu::within(
        Duration::from_millis(500),
        "the check of an EPUB whose manifest names one table of contents of 1,000 entries in \
         200 case spellings",
        move || check(file.path()).map(|health| health.broken).ok(),
    );
    assert_eq!(broken, Some(Vec::new()));
}
