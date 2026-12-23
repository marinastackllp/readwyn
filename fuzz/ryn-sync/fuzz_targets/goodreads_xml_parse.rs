#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_sync::fuzz_api::xml_parse;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    if let Ok(root) = xml_parse(&text) {
        let _ = root.find("reviews");
        let _ = root.text_at("review/book/id");
        let _ = root.attr("id");
        let _ = root.children("review").count();
    }
});
