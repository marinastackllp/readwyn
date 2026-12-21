use std::io::Write;
use std::time::Duration;

use ryn_api::Format;
use ryn_formats::comic;

const PAGES: usize = 30_000;
/// The number of `<Page Image="-1"/>` entries of `ComicInfo.xml` (about 9 MB of XML, under
/// the 16 MB that the reader reads).
const INFO_PAGES: usize = 500_000;

fn write_crafted_cbz(path: &std::path::Path) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut zip = zip::ZipWriter::new(file);
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let mut xml = String::with_capacity(INFO_PAGES * 20 + 64);
    xml.push_str("<?xml version=\"1.0\"?><ComicInfo><Pages>");
    for _ in 0..INFO_PAGES {
        xml.push_str("<Page Image=\"-1\"/>");
    }
    xml.push_str("</Pages></ComicInfo>");
    zip.start_file("ComicInfo.xml", deflated).unwrap();
    zip.write_all(xml.as_bytes()).unwrap();

    for i in 0..PAGES {
        zip.start_file(format!("p{i:06}.jpg"), stored).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn sec_comic_info_page_lookup_is_not_quadratic() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-formats-sec-s11-1-{}-comic_info_page_lookup",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("crafted.cbz");
    write_crafted_cbz(&path);

    let scan_path = path.clone();
    // Over the budget of CPU time (`ryn_test_rules::cpu`), the page lookup is quadratic.
    // A run under nextest took 1.5 s to 1.6 s of CPU time (2026-12-18), so the budget is
    // about ten times that.
    let result = ryn_test_rules::cpu::within(
        Duration::from_secs(20),
        "the scan of a CBZ with many ComicInfo page entries",
        move || comic::scan(&scan_path, Format::Cbz).map(|scan| scan.pages.len()),
    );
    match result {
        Ok(pages) => assert_eq!(pages, PAGES),
        Err(e) => panic!("the scan failed: {e}"),
    }
}
