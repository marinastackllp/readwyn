use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_api::Format;

/// The number of distinct subjects of the OPF (about 5 MB of XML). A de-duplication with
/// `Vec::contains` takes about 1.1e10 string compares.
const SUBJECTS: usize = 150_000;

fn scratch_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-formats-sec_s12_3-{}-many_subjects",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_crafted_epub(path: &Path) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut zip = zip::ZipWriter::new(file);
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();

    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .unwrap();

    let mut opf = String::with_capacity(SUBJECTS * 40 + 1024);
    opf.push_str(
        "<?xml version=\"1.0\"?>\
         <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"2.0\" unique-identifier=\"id\">\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
         <dc:title>Many subjects</dc:title>\
         <dc:creator>An Author</dc:creator>\
         <dc:language>en</dc:language>\
         <dc:identifier id=\"id\">urn:uuid:s12-3</dc:identifier>",
    );
    for i in 0..SUBJECTS {
        opf.push_str(&format!("<dc:subject>subject-{i:08}</dc:subject>"));
    }
    opf.push_str(
        "</metadata>\
         <manifest><item id=\"c1\" href=\"c1.xhtml\" media-type=\"application/xhtml+xml\"/></manifest>\
         <spine><itemref idref=\"c1\"/></spine>\
         </package>",
    );
    zip.start_file("OEBPS/content.opf", stored).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();

    zip.start_file("OEBPS/c1.xhtml", stored).unwrap();
    zip.write_all(b"<html><body><p>Text.</p></body></html>")
        .unwrap();
    zip.finish().unwrap();
}

#[test]
fn sec_epub_metadata_with_many_subjects_reads_in_time() {
    let path = scratch_dir().join("many-subjects.epub");
    write_crafted_epub(&path);

    let reader_path = path.clone();
    // The CPU time (`ryn_test_rules::cpu`): the work took 0.77 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    let meta = ryn_test_rules::cpu::within(
        Duration::from_secs(8),
        "the metadata of an EPUB with 150,000 subjects",
        move || ryn_formats::read_metadata(&reader_path, Format::Epub),
    )
    .expect("the crafted EPUB did not read");
    assert_eq!(meta.title.as_deref(), Some("Many subjects"));
    assert_eq!(meta.authors, vec!["An Author".to_owned()]);
    assert_eq!(
        meta.subjects.first().map(String::as_str),
        Some("subject-00000000")
    );
    let mut unique = meta.subjects.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(
        unique.len(),
        meta.subjects.len(),
        "the subjects have duplicates"
    );
}
