#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::BookText;

fuzz_target!(|data: &[u8]| {
    let path = std::env::temp_dir().join(format!(
        "ryn-fuzz-{}-booktext_book_open_for_reading.epub",
        std::process::id()
    ));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    let Ok(book) = BookText::open_for_reading(&path) else {
        return;
    };
    for entry in book.spine().iter().take(8) {
        let _ = book.chapter_path(&entry.to_ascii_uppercase());
        let Some(chapter) = book.chapter(entry) else {
            continue;
        };
        let len = chapter.len();
        for position in [0, 1, len / 2, len.saturating_sub(1), len, len + 1] {
            let _ = book.location(entry, position);
        }
        let _ = book.context(entry, 0..len.min(64));
        let _ = book.context(entry, len / 2..len);
        let _ = book.context(entry, len..len + 1);
        let _ = book.chapter_by_text(chapter);
        for link in chapter.links().iter().take(8) {
            let _ = book.context(entry, link.range.clone());
        }
    }
});
