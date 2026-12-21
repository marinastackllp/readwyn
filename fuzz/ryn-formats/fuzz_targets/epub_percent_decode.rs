#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let decoded = ryn_parse::percent::decode(text);
    // Each escape is 3 bytes of input and gives 1 byte, and an invalid run of decoded
    // bytes becomes one U+FFFD (3 bytes). Copied bytes stay valid UTF-8. So the result
    // is never longer than the input.
    assert!(
        decoded.len() <= text.len(),
        "percent::decode({text:?}) gave {decoded:?}"
    );
});
