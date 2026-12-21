#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::clippings;

// Input: the bytes of `documents/My Clippings.txt`. `KindleDevice::clippings` reads the
// file with `String::from_utf8_lossy`, so the target does the same.
fuzz_target!(|data: &[u8]| {
    let file = String::from_utf8_lossy(data);
    for clip in clippings::parse(&file) {
        let _ = clippings::title_key(&clip.title);
        if let Some(author) = clip.author.as_deref() {
            let _ = clippings::author_name(author);
        }
    }
});
