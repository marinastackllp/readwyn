#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_parse::percent;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let _ = percent::decode_strict(&text);
    let encoded = percent::encode(&text);
    assert_eq!(percent::decode_strict(&encoded).as_deref(), Some(&*text));
});
