#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::{ChapterText, Link, carry_range};

fn tail_params(data: &[u8]) -> [usize; 4] {
    let mut tail = [0u8; 8];
    for (slot, byte) in tail.iter_mut().zip(data.iter().rev()) {
        *slot = *byte;
    }
    [0, 1, 2, 3].map(|i| usize::from(u16::from_le_bytes([tail[2 * i], tail[2 * i + 1]])))
}

/// An ordered range in `0..=len + 1`. A reversed range is a separate suspect with its
/// own test (`tests/checks/booktext_ranges_and_stray_end_tags.rs`), so the target does not stop on
/// it.
fn ordered(a: usize, b: usize, len: usize) -> std::ops::Range<usize> {
    let (a, b) = (a % (len + 2), b % (len + 2));
    a.min(b)..a.max(b)
}

fn carry(from: &ChapterText, to: &ChapterText, range: std::ops::Range<usize>) {
    if let Some(carried) = carry_range(from, to, range.clone()) {
        let quote = from.slice(range);
        let _ = to.slice(carried.clone());
        let _ = to.quote(carried.clone(), &quote);
        let _ = to.context(carried, &|_: &Link| None);
    }
}

fuzz_target!(|data: &[u8]| {
    // The two versions of the chapter are separated by the first NUL byte.
    let split = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    let from = ChapterText::parse(&String::from_utf8_lossy(&data[..split]));
    let to = ChapterText::parse(&String::from_utf8_lossy(
        data.get(split + 1..).unwrap_or(&[]),
    ));
    let params = tail_params(data);
    carry(&from, &to, ordered(params[0], params[1], from.len()));
    carry(&to, &from, ordered(params[2], params[3], to.len()));
    carry(&from, &from, ordered(params[0], params[3], from.len()));
});
