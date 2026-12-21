#![no_main]

use libfuzzer_sys::fuzz_target;

// The input is `scheme NUL value`, or only `value` without a NUL byte (no scheme).
fuzz_target!(|data: &[u8]| {
    match data.iter().position(|&b| b == 0) {
        Some(split) => {
            let scheme = String::from_utf8_lossy(&data[..split]);
            let value = String::from_utf8_lossy(&data[split + 1..]);
            let _ = ryn_formats::classify_identifier(Some(&scheme), &value);
        }
        None => {
            let value = String::from_utf8_lossy(data);
            let _ = ryn_formats::classify_identifier(None, &value);
        }
    }
});
