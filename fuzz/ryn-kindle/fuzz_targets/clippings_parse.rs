#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::clippings;

fuzz_target!(|data: &[u8]| {
    let file = String::from_utf8_lossy(data);
    for clip in clippings::parse(&file) {
        let _ = clippings::title_key(&clip.title);
        if let Some(author) = clip.author.as_deref() {
            let _ = clippings::author_name(author);
        }
    }
});
