#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::clippings::{self, Clipping};

// Input: the bytes of `documents/My Clippings.txt`. The target gives every clipping of
// the file to one book, as `KindleDevice::read_annotations` does for the clippings of a
// book, and reads the location of each annotation back.
fuzz_target!(|data: &[u8]| {
    let file = String::from_utf8_lossy(data);
    let clips = clippings::parse(&file);
    let refs: Vec<&Clipping> = clips.iter().collect();
    for annotation in clippings::annotations("documents/Book_B000000000.azw", &refs) {
        let _ = clippings::location_of(&annotation);
    }
});
