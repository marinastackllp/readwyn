#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_dict::record::Recorded;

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
