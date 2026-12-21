#![no_main]

// The input is the content of two segments, `000001.jsonl` and `000002.jsonl`, separated
// by the first NUL byte. Without a NUL byte, the second segment is empty. The writer
// creates no file at open.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let root = std::env::temp_dir().join(format!(
        "ryn-store-fuzz-log_writer_open-{}",
        std::process::id()
    ));
    let log = root.join("log");
    if std::fs::create_dir_all(&log).is_err() {
        return;
    }
    let (first, second) = match data.iter().position(|b| *b == 0) {
        Some(at) => (&data[..at], &data[at + 1..]),
        None => (data, &data[data.len()..]),
    };
    if std::fs::write(log.join("000001.jsonl"), first).is_err()
        || std::fs::write(log.join("000002.jsonl"), second).is_err()
    {
        return;
    }
    if let Ok(writer) = ryn_store::SegmentWriter::open(&log, "owner-1") {
        let _ = writer.last_seq();
        let _ = writer.segment_path();
    }
});
