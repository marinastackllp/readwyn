#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_server::opds::apps::user_name;

fuzz_target!(|data: &[u8]| {
    let name = String::from_utf8_lossy(data);
    let user = user_name(&name);
    assert!(!user.is_empty());
    assert!(user.len() <= 24, "{user}");
});
