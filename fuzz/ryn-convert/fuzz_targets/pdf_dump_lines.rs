#![no_main]

use libfuzzer_sys::fuzz_target;

// `dump_lines` runs the layout without the flow and the EPUB writer: a faster path to
// the layout than `convert`.
fuzz_target!(|data: &[u8]| {
    let _ = ryn_convert::pdf::dump_lines(data, 0, 7);
});
