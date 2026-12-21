//! The file checks of Library health find each file of an EPUB by a lookup in a map, and
//! read each table of contents once, so an EPUB whose manifest lists very many tables of
//! contents in a large archive checks in linear time (`docs/security.md`).

use std::fmt::Write as _;
use std::io::{Cursor, Write};
use std::time::Duration;

use ryn_formats::epub_check::check;
use zip::write::SimpleFileOptions;

/// The manifest items that claim to be an NCX (all naming one missing file). The package
/// document has about 13 MB, under `MAX_READ` (16 MiB), and fewer nodes than
/// `MAX_NODES` (250,000).
const ITEMS: usize = 200_000;

/// The other entries of the archive.
const ENTRIES: usize = 60_000;

/// The budget of CPU time of the check. A run of the linear check under nextest took 4.7 s
/// to 5.1 s of CPU time (2026-12-18), so the budget is about ten times that.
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
        // The length of "OEBPS/missing.ncx", so each comparison looks at the bytes.
        write!(name, "OEBPS/m{i:06}.ncx").unwrap();
        zip.start_file(name.as_str(), stored).unwrap();
        zip.write_all(b"x").unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let mut file = tempfile::Builder::new().suffix(".epub").tempfile().unwrap();
    file.write_all(&bytes).unwrap();
    let path = file.path().to_owned();

    // Over the budget of CPU time (`ryn_test_rules::cpu`), each read searches every name of
    // the archive (items times entries).
    let broken = ryn_test_rules::cpu::within(
        TIME_LIMIT,
        "the file check of an EPUB with many table-of-contents items",
        move || check(&path).map(|health| health.broken.len()).ok(),
    );
    // Each other entry is not in the manifest, and the items name a missing file: more
    // than 100 problems, so the check keeps the first 100 and one line with the count of
    // the rest (`MAX_PROBLEMS`, `docs/security.md`).
    assert_eq!(broken, Some(101), "the check gives its reasons: {broken:?}");
    drop(file);
}
