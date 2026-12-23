use super::*;

use std::io::Write;

const ENTRY: &str = "OPS/text/aaaaaaaaaaaaaaaaaaaa.xhtml";

const VARIANTS: usize = 64;

fn variant(i: usize) -> String {
    let name: String = (0..20)
        .map(|k| if i >> k & 1 == 1 { 'A' } else { 'a' })
        .collect();
    format!("text/{name}.xhtml")
}

fn crafted_book() -> (tempfile::NamedTempFile, usize) {
    let mut items = String::new();
    let mut spine = String::new();
    for i in 0..VARIANTS {
        items.push_str(&format!(
            "<item id=\"c{i}\" href=\"{}\" media-type=\"application/xhtml+xml\"/>",
            variant(i)
        ));
        spine.push_str(&format!("<itemref idref=\"c{i}\"/>"));
    }
    let opf = format!(
        "<package version=\"3.0\"><manifest>{items}</manifest><spine>{spine}</spine></package>"
    );
    let container = "<container><rootfiles><rootfile full-path=\"OPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>";
    let document = format!(
        "<html><body><p>{}</p></body></html>",
        "a".repeat(100 * 1024)
    );
    let files = [
        ("META-INF/container.xml", container.to_owned()),
        ("OPS/content.opf", opf),
        (ENTRY, document),
    ];
    let total = files.iter().map(|(_, content)| content.len()).sum();
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut zip = zip::ZipWriter::new(file.reopen().unwrap());
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, content) in &files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    (file, total)
}

#[test]
fn sec_case_variant_hrefs_do_not_reparse_one_entry() {
    let (file, archive_bytes) = crafted_book();
    let text = BookText::open_for_reading(file.path()).unwrap();
    let parsed_chars: usize = text.chapters.values().map(|c| c.len()).sum();
    assert!(
        parsed_chars <= archive_bytes,
        "{} chapters hold {parsed_chars} characters, more than the {archive_bytes} bytes \
         of the uncompressed archive: one entry was parsed once for each case variant",
        text.chapters.len()
    );
}
