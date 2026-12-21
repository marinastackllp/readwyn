#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_sync::fuzz_api::parse_goodreads_date;

// Input: the text of a date element of a review, for example
// `Wed Jan 03 10:00:00 -0800 2024`.
fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    if let Some(timestamp) = parse_goodreads_date(&text) {
        let _ = timestamp.date_string();
        let _ = timestamp.to_rfc3339();
    }
});
