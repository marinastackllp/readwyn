#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let (out, offsets) = ryn_parse::entities::decode_with_offsets(text);
    assert_eq!(out.chars().count(), offsets.len());
    for pair in offsets.windows(2) {
        assert!(pair[0] < pair[1]);
    }
    for &offset in &offsets {
        assert!(text.is_char_boundary(offset) && offset < text.len());
    }
});
