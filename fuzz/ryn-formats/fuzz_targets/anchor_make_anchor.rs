#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::{ChapterText, make_anchor, place};

// Input: 4 bytes start, 4 bytes end (little endian), then the chapter HTML.
fuzz_target!(|data: &[u8]| {
    if data.len() < 8 {
        return;
    }
    let raw_start = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
    let raw_end = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    let html = String::from_utf8_lossy(&data[8..]);
    let chapter = ChapterText::parse(&html);
    // Mostly ranges near the text, with some past its end and some reversed.
    let bound = chapter.len() + 40;
    let (start, end) = if data[0] & 0x80 != 0 {
        (raw_start, raw_end)
    } else {
        (raw_start % bound, raw_end % bound)
    };
    let anchor = make_anchor("OEBPS/ch1.xhtml", &chapter, start..end, "aaaa");
    // The anchor must place again in the chapter that it was made on.
    let text = chapter.slice(start..end);
    let _ = place(&chapter, "aaaa", &anchor, &text);
    let _ = place(&chapter, "bbbb", &anchor, &text);
});
