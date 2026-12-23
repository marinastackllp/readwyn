use std::io::{Cursor, Write};
use std::time::Duration;

use ryn_api::Format;
use ryn_formats::comic;

fn cbz_with_unmatched_page_entries(pages: usize, entries: usize) -> Vec<u8> {
    let mut xml = String::with_capacity(entries * 20 + 64);
    xml.push_str("<ComicInfo><Pages>");
    for _ in 0..entries {
        xml.push_str("<Page Image=\"-1\"/>");
    }
    xml.push_str("</Pages></ComicInfo>");
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("ComicInfo.xml", options).unwrap();
    zip.write_all(xml.as_bytes()).unwrap();
    for i in 0..pages {
        zip.start_file(format!("{i}.jpg"), options).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn fuzz_scan_with_many_unmatched_comic_info_pages_finishes_in_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("many-pages.cbz");
    std::fs::write(&path, cbz_with_unmatched_page_entries(40_000, 250_000)).unwrap();
    let scan_path = path.clone();
    let result = ryn_test_rules::cpu::within(
        Duration::from_secs(20),
        "the scan of 40,000 pages with 250,000 Page elements",
        move || comic::scan(&scan_path, Format::Cbz).map(|scan| scan.pages.len()),
    );
    if let Ok(pages) = result {
        assert_eq!(pages, 40_000);
    }
}
