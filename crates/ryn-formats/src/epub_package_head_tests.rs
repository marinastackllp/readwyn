use std::io::{Cursor, Write};

use super::*;

const OPF: &str = r#"<package version="3.0" xmlns="http://www.idpf.org/2007/opf">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:title>The Long Road</dc:title><dc:creator>Ada Lane</dc:creator>
<dc:identifier>urn:isbn:9780000000002</dc:identifier>
</metadata><manifest><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/>
</manifest><spine><itemref idref="c1"/></spine></package>"#;

fn book(container: &str, text_len: usize) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default();
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file(container, deflated).unwrap();
    zip.write_all(
        br#"<container><rootfiles><rootfile full-path="OPS/book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("OPS/book.opf", deflated).unwrap();
    zip.write_all(OPF.as_bytes()).unwrap();
    // Without the container, the package file is the one nearest to the root.
    zip.start_file("other.opf", deflated).unwrap();
    zip.write_all(OPF.replace("The Long Road", "Another Book").as_bytes())
        .unwrap();
    zip.start_file("OPS/c1.xhtml", stored).unwrap();
    zip.write_all(&vec![b'a'; text_len]).unwrap();
    zip.start_file("OPS/cover.png", stored).unwrap();
    zip.write_all(&[0u8; 1000]).unwrap();
    zip.finish().unwrap().into_inner()
}

fn names(head: &[u8]) -> Vec<String> {
    let archive = zip::ZipArchive::new(Cursor::new(head.to_vec())).unwrap();
    archive.file_names().map(str::to_owned).collect()
}

fn metadata_of(bytes: &[u8]) -> EmbeddedMetadata {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, bytes).unwrap();
    read_metadata(&path).unwrap()
}

#[test]
fn the_head_holds_the_three_entries_and_gives_the_same_metadata() {
    let book = book("META-INF/container.xml", 200_000);
    let head = package_head(Cursor::new(book.clone())).unwrap();
    let mut found = names(&head);
    found.sort();
    assert_eq!(
        found,
        ["META-INF/container.xml", "OPS/book.opf", "mimetype"]
    );
    assert!(head.len() < 4_000, "the head has {} bytes", head.len());
    let (from_head, from_book) = (metadata_of(&head), metadata_of(&book));
    assert_eq!(from_head.title.as_deref(), Some("The Long Road"));
    assert_eq!(from_head.title, from_book.title);
    assert_eq!(from_head.authors, from_book.authors);
    assert_eq!(from_head.identifiers, from_book.identifiers);
}

#[test]
fn the_container_matches_in_any_ascii_case() {
    let head = package_head(Cursor::new(book("meta-inf/CONTAINER.xml", 10))).unwrap();
    assert_eq!(metadata_of(&head).title.as_deref(), Some("The Long Road"));
}

#[test]
fn a_file_that_is_no_zip_gives_an_error() {
    assert!(package_head(Cursor::new(b"not a zip at all".to_vec())).is_err());
}

#[test]
fn a_container_that_is_a_link_counts_as_missing_as_in_the_book() {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    zip.add_symlink("META-INF/container.xml", "/etc/passwd", options)
        .unwrap();
    zip.start_file("OPS/book.opf", options).unwrap();
    zip.write_all(OPF.as_bytes()).unwrap();
    let book = zip.finish().unwrap().into_inner();
    assert_eq!(metadata_of(&book).title.as_deref(), Some("The Long Road"));
    let head = package_head(Cursor::new(book)).unwrap();
    assert_eq!(names(&head), ["OPS/book.opf"]);
    assert_eq!(metadata_of(&head).title.as_deref(), Some("The Long Road"));
}
