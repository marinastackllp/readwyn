#![no_main]

// The input is the book path, a NUL byte, and the chapter ID.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let (book, chapter_id) = text.split_once('\0').unwrap_or(("", &*text));
    let _ = ryn_kobo::kepub::chapter_entry(book, chapter_id);
    // The device stores the book path as the prefix of the chapter ID.
    let _ = ryn_kobo::kepub::chapter_entry(book, &format!("{book}{chapter_id}"));
});
