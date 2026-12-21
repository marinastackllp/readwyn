#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_dict::record::Recorded;

// Input: the bytes of a `.terms` file. The target writes them to one temporary file,
// overwrites it on each run, and never deletes it.
fuzz_target!(|data: &[u8]| {
    let path = std::env::temp_dir().join(format!(
        "ryn-dict-fuzz-{}-parse_recorded_load.terms",
        std::process::id()
    ));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    let _ = Recorded::load(&path);
});
