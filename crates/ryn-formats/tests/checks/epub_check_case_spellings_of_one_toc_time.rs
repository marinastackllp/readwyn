//! The file check of Library health reads each table of contents once
//! (`docs/security.md`), also when the manifest names one file in many ASCII case
//! spellings: the check finds a file in any ASCII case, so each spelling names the same
//! archive entry.
//!
//! The book: one NCX of about 1.8 MB with 20,000 entries, and a manifest with 3,000 NCX
//! items whose hrefs are 3,000 case spellings of the name of that one file. A check that
//! reads the file once takes well under a second, also in a debug build.

use std::io::{Cursor, Write};
use std::sync::mpsc;
use std::time::Duration;

use ryn_formats::epub_check::check;
use zip::write::SimpleFileOptions;

/// The name of the NCX in the archive, in lowercase. It has 18 letters, so it has more
/// than 3,000 case spellings.
const NCX: &str = "tableofcontents.ncx";
/// The manifest items that name the NCX, each in another case spelling.
const SPELLINGS: usize = 3_000;
/// The entries of the NCX.
const ENTRIES: usize = 20_000;
const TIME_LIMIT: Duration = Duration::from_secs(30);

/// The `i`-th case spelling of `name`: letter `j` is upper case if bit `j` of `i` is set.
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
    let path = file.path().to_owned();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(check(&path).map(|health| health.broken).ok());
    });
    let broken = rx.recv_timeout(TIME_LIMIT).unwrap_or_else(|_| {
        panic!(
            "the file check of an EPUB whose manifest names one table of contents of \
             {ENTRIES} entries in {SPELLINGS} case spellings did not end in {TIME_LIMIT:?}: \
             the check reads, parses, and walks the same file once for each spelling"
        )
    });
    // Every spelling names a file of the archive, and every entry names the chapter.
    assert_eq!(
        broken,
        Some(Vec::new()),
        "the book has no missing file, no unlisted file, and no dead link"
    );
    drop(file);
}
