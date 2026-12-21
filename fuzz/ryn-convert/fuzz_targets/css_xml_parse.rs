#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let src = String::from_utf8_lossy(data);
    let doc = ryn_convert::fuzz_api::css_xml_parse(&src);
    let _ = doc.find("rootfile").and_then(|e| e.attr("full-path"));
    for element in doc.descendants() {
        let _ = element.local();
        let _ = element.attr_exact("opf:role");
    }
    let _ = doc.text();
});
