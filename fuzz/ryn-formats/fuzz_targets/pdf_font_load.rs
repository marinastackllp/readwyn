#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::fuzz_api::{PdfFontDocument, PdfFontFont};

const MAX_OBJECT: u32 = 4096;
const MAX_FONTS: usize = 32;

fuzz_target!(|data: &[u8]| {
    // A header first, so that every input reaches the object parser. A real PDF keeps
    // its own header after it.
    let mut pdf = Vec::with_capacity(data.len() + 9);
    pdf.extend_from_slice(b"%PDF-1.4\n");
    pdf.extend_from_slice(data);
    let Ok(doc) = PdfFontDocument::load(&pdf) else {
        return;
    };
    let sample = &data[..data.len().min(256)];
    let mut loaded = 0;
    for id in 0..=MAX_OBJECT {
        if loaded >= MAX_FONTS {
            break;
        }
        let Some(dict) = doc.object(id).as_dict() else {
            continue;
        };
        let is_font = dict.get(b"Type").and_then(|t| t.as_name()) == Some(&b"Font"[..])
            || dict.get(b"BaseFont").is_some()
            || dict.get(b"DescendantFonts").is_some();
        if !is_font {
            continue;
        }
        loaded += 1;
        let font = PdfFontFont::load(&doc, dict);
        let _ = (&font.face, font.size_scale);
        font.each_code(sample, |c| {
            let _ = (c.text.len(), c.width, c.word_space);
        });
    }
});
