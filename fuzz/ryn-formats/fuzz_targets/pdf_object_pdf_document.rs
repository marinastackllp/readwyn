#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::pdf::{ImageSource, PdfDocument};

fuzz_target!(|data: &[u8]| {
    let Ok(doc) = PdfDocument::load(data) else {
        return;
    };
    let _ = doc.page_count();
    let _ = doc.metadata();
    let _ = doc.producer();
    let _ = doc.outline();
    let pages = doc.pages(1);
    for page in pages.iter().take(16) {
        for placed in page.content.images.iter().take(16) {
            let _ = doc.image(page, &placed.source);
            if let ImageSource::XObject(id) = &placed.source {
                let _ = doc.image_filter(*id);
            }
        }
    }
});
