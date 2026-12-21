#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::fuzz_api::{PdfRawDocument, pdf_ccitt_decode};

// The first 10 bytes of the input choose the image size and the `DecodeParms`; the rest
// is the coded data.
//
// Bytes 0-1: width, 1 to 2048. Bytes 2-3: height, 1 to 2048. Byte 4: `K` (as i8).
// Byte 5: flags (1 `EncodedByteAlign`, 2 `BlackIs1`, 4 `Columns`, 8 `Rows`).
// Bytes 6-7: `Columns`, -4096 to 4096. Bytes 8-9: `Rows`, -4096 to 4096.
// The ranges keep the output under a few megabytes; huge `Columns` and `Rows` are
// covered by the tests of `pdf/image_bad_color_spaces_and_sizes_tests.rs`.
fuzz_target!(|data: &[u8]| {
    if data.len() < 10 {
        return;
    }
    let (head, body) = data.split_at(10);
    let width = usize::from(u16::from_le_bytes([head[0], head[1]]) % 2048) + 1;
    let height = usize::from(u16::from_le_bytes([head[2], head[3]]) % 2048) + 1;
    let k = i64::from(head[4] as i8);
    let flags = head[5];
    let columns = i64::from(i16::from_le_bytes([head[6], head[7]])) % 4097;
    let rows = i64::from(i16::from_le_bytes([head[8], head[9]])) % 4097;
    let mut params = format!(
        "%PDF-1.4\n1 0 obj << /K {k} /EncodedByteAlign {} /BlackIs1 {}",
        flags & 1 != 0,
        flags & 2 != 0
    );
    if flags & 4 != 0 {
        params.push_str(&format!(" /Columns {columns}"));
    }
    if flags & 8 != 0 {
        params.push_str(&format!(" /Rows {rows}"));
    }
    params.push_str(" >> endobj\n");
    let Ok(doc) = PdfRawDocument::load(params.as_bytes()) else {
        return;
    };
    let dict = doc.object(1).as_dict();
    let _ = pdf_ccitt_decode(&doc, body, dict, width, height);
});
