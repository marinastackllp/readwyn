#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::Format;
use ryn_formats::comic::{self, ZipPages};

/// The most entries that one run reads, so that a run stays short.
const MAX_READS: usize = 32;

fuzz_target!(|data: &[u8]| {
    let path = std::env::temp_dir().join(format!(
        "ryn-fuzz-{}-comic_zip_pages.cbz",
        std::process::id()
    ));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    let Ok(mut pages) = ZipPages::open(&path) else {
        return;
    };
    let mut names: Vec<String> = ["ComicInfo.xml", "", "../p1.jpg", "p1.jpg"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    if let Ok(scan) = comic::scan(&path, Format::Cbz) {
        names.extend(scan.pages.into_iter().map(|p| p.name));
    }
    for name in names.iter().take(MAX_READS) {
        let _ = pages.read(name);
    }
});
