use std::fmt::Write as _;
use std::io::{Cursor, Write};
use std::time::Duration;

use ryn_formats::epub_check::check;
use zip::write::SimpleFileOptions;

const ITEMS: usize = 200_000;

const ENTRIES: usize = 60_000;

const TIME_LIMIT: Duration = Duration::from_secs(50);

#[test]
fn sec_many_toc_items_in_a_large_archive_check_in_time() {
    let container = r#"<container><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>"#;
    let mut opf = String::from(r#"<package version="2.0"><manifest>"#);
    for _ in 0..ITEMS {
        opf.push_str(r#"<item href="missing.ncx" media-type="application/x-dtbncx+xml"/>"#);
    }
    opf.push_str("</manifest></package>");
    assert!(
        opf.len() < 16 * 1024 * 1024,
        "the package document is under MAX_READ"
    );

    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, body) in [
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", container),
        ("OEBPS/content.opf", opf.as_str()),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    let mut name = String::new();
    for i in 0..ENTRIES {
        name.clear();
        write!(name, "OEBPS/m{i:06}.ncx").unwrap();
        zip.start_file(name.as_str(), stored).unwrap();
        zip.write_all(b"x").unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let mut file = tempfile::Builder::new().suffix(".epub").tempfile().unwrap();
    file.write_all(&bytes).unwrap();
    let path = file.path().to_owned();

    let broken = ryn_test_rules::cpu::within(
        TIME_LIMIT,
        "the file check of an EPUB with many table-of-contents items",
        move || check(&path).map(|health| health.broken.len()).ok(),
    );
    assert_eq!(broken, Some(101), "the check gives its reasons: {broken:?}");
    drop(file);
}
