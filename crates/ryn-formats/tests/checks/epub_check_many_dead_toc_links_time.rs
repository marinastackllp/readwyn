//! The file checks of Library health report each missing target of a table of contents
//! once, with a set of the targets, so an EPUB whose NCX has very many dead links checks
//! in linear time (`docs/security.md`).

use std::fmt::Write as _;
use std::io::{Cursor, Write};
use std::time::Duration;

use ryn_formats::epub_check::check;
use zip::write::SimpleFileOptions;

/// The links of the NCX, each to its own missing file. The NCX has about 13 MB, under
/// `MAX_READ` (16 MiB), and fewer nodes than `MAX_NODES` (250,000).
const LINKS: usize = 140_000;

fn epub(files: &[(&str, &str)]) -> tempfile::NamedTempFile {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let mut file = tempfile::Builder::new().suffix(".epub").tempfile().unwrap();
    file.write_all(&bytes).unwrap();
    file
}

#[test]
fn sec_an_ncx_with_many_dead_links_checks_in_time() {
    let container = r#"<container><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>"#;
    let opf = r#"<package version="2.0"><manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/></manifest><spine toc="ncx"/></package>"#;
    // Paths of one length with a long shared folder, as a book with deep folders has.
    let folder = "chapters/".repeat(7);
    let mut ncx = String::from("<ncx><navMap>");
    for i in 0..LINKS {
        write!(ncx, r#"<content src="{folder}part{i:06}.xhtml"/>"#).unwrap();
    }
    ncx.push_str("</navMap></ncx>");
    assert!(ncx.len() < 16 * 1024 * 1024, "the NCX is under MAX_READ");
    let file = epub(&[
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", container),
        ("OEBPS/content.opf", opf),
        ("OEBPS/toc.ncx", &ncx),
    ]);
    let path = file.path().to_owned();

    // The CPU time (`ryn_test_rules::cpu`): the work took 2.8 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    // A check in which each link searches every earlier missing target
    // takes quadratic time.
    let broken = ryn_test_rules::cpu::within(
        Duration::from_secs(30),
        &format!("the file check of an EPUB whose NCX has {LINKS} links to missing files"),
        move || check(&path).map(|health| health.broken.len()).ok(),
    );
    // The check keeps the first 100 problems and one line with the count of the rest
    // (`MAX_PROBLEMS`, `docs/security.md`).
    assert_eq!(
        broken,
        Some(101),
        "100 dead links and a line with the count of the rest"
    );
    drop(file);
}
