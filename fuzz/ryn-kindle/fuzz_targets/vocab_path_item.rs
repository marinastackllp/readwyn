#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::collections;

fuzz_target!(|data: &[u8]| {
    let path = String::from_utf8_lossy(data);
    let item = collections::path_item(&path);
    assert_eq!(item.len(), 41);
    assert!(item.starts_with('*'));
    assert!(
        item[1..]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
});
