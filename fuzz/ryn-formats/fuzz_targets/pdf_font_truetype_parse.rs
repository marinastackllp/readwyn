#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::fuzz_api::PdfFontTrueType;

fuzz_target!(|data: &[u8]| {
    let Some(font) = PdfFontTrueType::parse(data) else {
        return;
    };
    let _ = (font.glyphs.len(), font.names.len(), font.unicode.len());
    for code in 0..=255u8 {
        let _ = font.text(code);
    }
});
