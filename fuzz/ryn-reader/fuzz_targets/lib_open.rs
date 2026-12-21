#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_reader::ReaderDoc;

fuzz_target!(|data: &[u8]| {
    let dir = std::env::temp_dir().join(format!("ryn-fuzz-{}-lib_open", std::process::id()));
    let path = dir.join("book.epub");
    if std::fs::create_dir_all(&dir).is_err() || std::fs::write(&path, data).is_err() {
        return;
    }
    let Ok(doc) = ReaderDoc::open(&path, &dir.join("images")) else {
        return;
    };
    let _ = doc.chapter_lengths();
    for index in 0..doc.chapters().len().min(4) {
        let _ = doc.chapter(index);
        let _ = doc.chapter_title(index, 0);
    }
    // The images of a run do not fill the disk over a long run.
    let _ = std::fs::remove_dir_all(dir.join("images"));
});
