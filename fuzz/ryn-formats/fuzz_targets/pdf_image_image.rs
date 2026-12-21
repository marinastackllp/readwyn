#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::pdf::PdfDocument;

fuzz_target!(|data: &[u8]| {
    let Ok(doc) = PdfDocument::load(data) else {
        return;
    };
    let pages = doc.pages(1);
    for page in pages.iter().take(32) {
        for placed in page.content.images.iter().take(64) {
            if let Ok(image) = doc.image(page, &placed.source) {
                let _ = image.into_pixels();
            }
        }
    }
});
