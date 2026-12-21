#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let src = String::from_utf8_lossy(data);
    let doc = ryn_formats::fuzz_api::markup_parse_document(&src);
    let _ = doc.text();
    let _ = doc.descendants().len();
    let _ = doc.find("title");
    let _ = doc.attr("id");
});
