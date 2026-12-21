#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::{CANONICAL_RULES, ChapterText, make_anchor, place_in_group};

// Input: 1 flag byte, 4 bytes start, 4 bytes end (little endian), then NUL-separated
// parts: the chapter HTML, the highlight text, the text before, the text after, the hash
// of the anchor, and the hashes of the file group (comma-separated). A missing part
// comes from the chapter.
fuzz_target!(|data: &[u8]| {
    if data.len() < 9 {
        return;
    }
    let flags = data[0];
    let raw_start = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
    let raw_end = u32::from_le_bytes([data[5], data[6], data[7], data[8]]);
    let rest = String::from_utf8_lossy(&data[9..]);
    let parts: Vec<&str> = rest.split('\0').collect();
    let chapter = ChapterText::parse(parts[0]);
    let bound = chapter.len() as u32 + 2;
    let (start, end) = if flags & 0x80 != 0 {
        (raw_start, raw_end)
    } else {
        (raw_start % bound, raw_end % bound)
    };
    let (s, e) = (start as usize, end as usize);
    let mut anchor = make_anchor("OEBPS/ch1.xhtml", &chapter, s..e, "aaaa");
    anchor.start = start;
    anchor.end = end;
    anchor.rules = match flags & 0x03 {
        0 => CANONICAL_RULES.wrapping_add(2),
        1 => CANONICAL_RULES,
        2 => CANONICAL_RULES.wrapping_add(1),
        _ => raw_start,
    };
    let text = match parts.get(1) {
        Some(text) => (*text).to_owned(),
        None => chapter.slice(s..e),
    };
    if let Some(before) = parts.get(2) {
        anchor.before = (*before).to_owned();
    }
    if let Some(after) = parts.get(3) {
        anchor.after = (*after).to_owned();
    }
    if let Some(hash) = parts.get(4) {
        anchor.book_hash = (*hash).to_owned();
    }
    if flags & 0x04 != 0 {
        anchor.book_hash.clear();
    }
    if flags & 0x08 != 0 {
        anchor.before.clear();
    }
    if flags & 0x10 != 0 {
        anchor.after.clear();
    }
    let group: Vec<&str> = match parts.get(5) {
        Some(hashes) => hashes.split(',').collect(),
        None if flags & 0x20 != 0 => vec!["cccc", "aaaa"],
        None if flags & 0x40 != 0 => Vec::new(),
        None => vec!["bbbb"],
    };
    let _ = place_in_group(&chapter, &group, &anchor, &text);
});
