use std::io::Write;
use std::time::Duration;

fn epub2_with_deep_container(levels: usize) -> Vec<u8> {
    let container = format!(
        "{}<rootfile full-path=\"OPS/package.opf\"/>",
        "<a>".repeat(levels)
    );
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in [
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", container.as_str()),
        ("OPS/package.opf", r#"<package version="2.0"/>"#),
    ] {
        zip.start_file(name, deflated).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// `classify` runs on the thread of the import, not on the conversion thread with its large stack.
#[test]
fn sec_deep_container_xml_does_not_overflow_the_stack() {
    let epub = epub2_with_deep_container(20_000);
    let kind = ryn_test_rules::cpu::within_on_stack(
        1024 * 1024,
        Duration::from_secs(1),
        "classify of an EPUB whose container.xml nests <a> 20,000 times",
        move || ryn_convert::classify(&epub).ok(),
    );
    assert_eq!(kind, Some(ryn_convert::SourceKind::Epub2("2.0".to_owned())));
}
