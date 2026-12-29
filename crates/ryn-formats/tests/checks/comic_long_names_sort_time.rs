use std::io::{Cursor, Write};
use std::time::Duration;

use ryn_api::Format;
use ryn_formats::comic;

const RUNS: usize = 750;

fn cbz_of_long_names(count: usize) -> Vec<u8> {
    let prefix = "01a".repeat(RUNS);
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut seed: u64 = 2026;
    for i in 0..count {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let window = (seed >> 33) % 1_000_000;
        zip.start_file(format!("{prefix}{window:06}-{i}.png"), options)
            .unwrap();
        zip.write_all(b"").unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn fuzz_scan_of_long_names_with_many_digit_runs_finishes_in_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long-names.cbz");
    std::fs::write(&path, cbz_of_long_names(300)).unwrap();
    let scan_path = path.clone();
    let pages = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the scan of 300 long names",
        move || comic::scan(&scan_path, Format::Cbz).map(|scan| scan.pages),
    )
    .unwrap();
    assert_eq!(pages.len(), 300);
    let order: Vec<(u32, u32)> = pages
        .iter()
        .map(|page| {
            let (window, i) = page.name[3 * RUNS..].split_once('-').unwrap();
            let i = i.trim_end_matches(".png");
            (window.parse().unwrap(), i.parse().unwrap())
        })
        .collect();
    assert!(order.is_sorted(), "{order:?}");
}
