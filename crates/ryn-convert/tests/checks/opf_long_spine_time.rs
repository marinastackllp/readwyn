use std::io::Write;
use std::time::Duration;

fn epub2_with_long_spine(items: usize, itemrefs: usize) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    for i in 0..items {
        zip.start_file(format!("OPS/t{i:06}.txt"), stored).unwrap();
        zip.write_all(b"x").unwrap();
    }
    let mut manifest = String::with_capacity(items * 64);
    for i in 0..items {
        manifest.push_str(&format!(
            r#"<item id="i{i:06}" href="t{i:06}.txt" media-type="text/plain"/>"#
        ));
    }
    let last = format!(r#"<itemref idref="i{:06}"/>"#, items - 1);
    let mut spine = String::with_capacity(itemrefs * last.len());
    for _ in 0..itemrefs {
        spine.push_str(&last);
    }
    zip.start_file("OPS/package.opf", deflated).unwrap();
    write!(
        zip,
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn sec_long_epub2_spine_over_a_large_manifest_converts_in_linear_time() {
    // 10,000 manifest items and 500,000 itemrefs: about 12 MB of package document that
    // deflates to a small file. With a linear search for each itemref, the conversion
    // does about 10^10 string comparisons.
    let items = 10_000;
    let itemrefs = 500_000;
    let epub = epub2_with_long_spine(items, itemrefs);
    // Over the budget, the spine lookups are quadratic (opf.rs, spine_docs and the spine
    // loop). A conversion or a refusal within the budget is safe. The linear conversion
    // took 6.2 s to 6.5 s of CPU time in a work container (2026-12-18), so the budget is
    // about ten times that.
    let _ = ryn_test_rules::cpu::within(
        Duration::from_secs(65),
        "the conversion of an EPUB 2 with a long spine over a large manifest",
        move || ryn_convert::convert(&epub).map(|c| c.epub.len()),
    );
}
