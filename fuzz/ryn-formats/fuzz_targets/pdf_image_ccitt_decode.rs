#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::fuzz_api::{PdfRawDocument, pdf_ccitt_decode};

// The ranges keep the output under a few megabytes.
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
