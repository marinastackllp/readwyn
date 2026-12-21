#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::fuzz_api::{PdfObject, PdfRawDocument};

fuzz_target!(|data: &[u8]| {
    let Ok(doc) = PdfRawDocument::load(data) else {
        return;
    };
    for id in 0..2048u32 {
        if let PdfObject::Stream(stream) = doc.object(id)
            && let Ok(image) = doc.inline_image(&stream.dict, &stream.data)
        {
            let _ = image.into_pixels();
        }
    }
});
