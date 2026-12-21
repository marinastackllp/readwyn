#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::{ChapterText, Link};

/// Four parameters from the last eight bytes of the input. The end of an HTML file is
/// mostly fixed markup, so a mutation there changes the parameters and not the text.
fn tail_params(data: &[u8]) -> [usize; 4] {
    let mut tail = [0u8; 8];
    for (slot, byte) in tail.iter_mut().zip(data.iter().rev()) {
        *slot = *byte;
    }
    [0, 1, 2, 3].map(|i| usize::from(u16::from_le_bytes([tail[2 * i], tail[2 * i + 1]])))
}

fn exercise(chapter: &ChapterText, html: &str, params: [usize; 4]) {
    let len = chapter.len();
    let _ = chapter.text();
    let _ = chapter.chars();
    let _ = chapter.is_empty();
    let a = params[0] % (len + 2);
    let b = params[1] % (len + 2);
    let (lo, hi) = (a.min(b), a.max(b));
    let quote = chapter.slice(lo..hi);
    let _ = chapter.quote(lo..hi, &quote);
    let _ = chapter.quote(a..b, "x");
    let note = |_: &Link| Some(String::from("note"));
    let _ = chapter.context(lo..hi, &note);
    let _ = chapter.context(a..b, &note);
    let _ = chapter.span_position(lo, false);
    let _ = chapter.span_position(hi, true);
    let _ = chapter.position_at_byte(params[2] % (html.len() + 2));
    let _ = chapter.byte_at_position(lo);
    for link in chapter.links().iter().take(16) {
        let _ = chapter.slice(link.range.clone());
        if let Some((_, fragment)) = link.href.split_once('#') {
            let _ = chapter.element(fragment);
            let _ = chapter.note(fragment, link.id.as_deref());
            let _ = chapter.position_in_element(fragment, params[3] % 64);
        }
        if let Some(id) = &link.id {
            let _ = chapter.element(id);
            let _ = chapter.position_in_element(id, params[3]);
            let _ = chapter.note(id, None);
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let html = String::from_utf8_lossy(data);
    let chapter = ChapterText::parse_for_reading(&html);
    exercise(&chapter, &html, tail_params(data));
});
