#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::Format;
use ryn_formats::comic;

fuzz_target!(|data: &[u8]| {
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let path = dir.join(format!("ryn-fuzz-{pid}-comic_write_cbz.in"));
    let out = dir.join(format!("ryn-fuzz-{pid}-comic_write_cbz.out.cbz"));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    // The copy overwrites `out` on each run (by a rename); the target never deletes it.
    for format in [Format::Cbz, Format::Cb7, Format::Cbt] {
        let _ = comic::write_cbz(&path, format, &out);
    }
});
