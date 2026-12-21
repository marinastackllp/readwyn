#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(doc) = ryn_formats::pdf::PdfDocument::load(data) else {
        return;
    };
    let _ = doc.page_count();
    let _ = doc.pages(1);
});
