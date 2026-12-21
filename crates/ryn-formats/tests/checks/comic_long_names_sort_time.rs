use std::io::{Cursor, Write};
use std::time::Duration;

use ryn_api::Format;
use ryn_formats::comic;

/// A CBZ of `count` empty pages whose names share a prefix of `runs` runs of digits
/// (`01a` each time), then a window of 6 digits that puts the names out of order, then
/// the number of the entry. A natural order that parses both names again for each
/// comparison walks the whole prefix in each of about `count` x log2(`count`)
/// comparisons.
fn cbz_of_long_names(count: usize, runs: usize) -> Vec<u8> {
    let prefix = "01a".repeat(runs);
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

/// 3,000 names of 750 runs of digits each: the scan sorts them by keys made once
/// (`natural_order`), so it ends in time. A comparison that parses both names again
/// takes about 2 x log2(3,000), some 23 times, as long; 6,000 names of 1,500 runs measured
/// 40 times. The size changes the cost, not that ratio, and 6,000 names of 1,500 runs took
/// four times the CPU time (12.1 s). The scan of 3,000 names took 1.9 s of CPU time under
/// nextest (2026-12-18), so the budget is about ten times that (`ryn_test_rules::cpu`).
#[test]
fn fuzz_scan_of_long_names_with_many_digit_runs_finishes_in_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long-names.cbz");
    std::fs::write(&path, cbz_of_long_names(3_000, 750)).unwrap();
    let scan_path = path.clone();
    let pages = ryn_test_rules::cpu::within(
        Duration::from_secs(20),
        "the scan of 3,000 long names",
        move || comic::scan(&scan_path, Format::Cbz).map(|scan| scan.pages),
    )
    .unwrap();
    assert_eq!(pages.len(), 3_000);
    for pair in pages.windows(2) {
        assert_ne!(
            comic::natural_cmp(&pair[0].name, &pair[1].name),
            std::cmp::Ordering::Greater
        );
    }
}
