#![no_main]

// The input is the content of one segment file. A segment that reads must encode again
// without a panic, because compaction writes the records of a segment again.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let path = std::env::temp_dir().join(format!(
        "ryn-store-fuzz-log_read_segment-{}.jsonl",
        std::process::id()
    ));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    let Ok(segment) = ryn_store::log::read_segment(&path) else {
        return;
    };
    assert_eq!(segment.len, data.len() as u64);
    assert_eq!(segment.offsets.len(), segment.records.len());
    assert!(segment.offsets.windows(2).all(|w| w[0] < w[1]));
    for record in &segment.records {
        let _ = ryn_store::log::encode_line(record.seq, record.ts, &record.by, &record.event);
    }
});
