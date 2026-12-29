use std::io::{Cursor, Write};
use std::time::Duration;

use ryn_api::Format;
use ryn_formats::comic;

fn cbz_with_unmatched_page_entries(pages: usize, entries: usize) -> Vec<u8> {
    let xml = format!(
        "<ComicInfo><Pages>{}</Pages></ComicInfo>",
        "<Page Image=\"-1\"/>".repeat(entries)
    );
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("ComicInfo.xml", stored).unwrap();
    zip.write_all(xml.as_bytes()).unwrap();
    for i in 0..pages {
        zip.start_file(format!("{i}.jpg"), stored).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn sec_comic_info_page_lookup_is_not_quadratic() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("many-pages.cbz");
    std::fs::write(&path, cbz_with_unmatched_page_entries(5_000, 100_000)).unwrap();
    let pages = ryn_test_rules::cpu::within(
        Duration::from_secs(3),
        "the scan of 5,000 pages with 100,000 Page elements",
        move || comic::scan(&path, Format::Cbz).unwrap().pages.len(),
    );
    assert_eq!(pages, 5_000);
}
