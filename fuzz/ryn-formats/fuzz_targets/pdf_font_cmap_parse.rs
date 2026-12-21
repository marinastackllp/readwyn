#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::fuzz_api::PdfFontCMap;

fuzz_target!(|data: &[u8]| {
    let cmap = PdfFontCMap::parse(data);
    let _ = cmap.uses_identity;
    for code in [
        &b"\x00"[..],
        b"\x20",
        b"\x41",
        b"\xff",
        b"\x00\x01",
        b"\x80\x01",
        b"\xff\xff",
        b"\x00\x00\x00\x01",
        b"\xff\xff\xff\xff",
        b"\x00\x00\x00\x00\x01",
    ] {
        let _ = cmap.cid(code);
        let _ = cmap.lookup(code);
        let _ = cmap.code_length(code);
    }
    // The data as a string of codes, split as a composite font splits it.
    let mut i = 0;
    let mut steps = 0;
    while i < data.len() && steps < 4096 {
        let len = cmap
            .code_length(&data[i..])
            .unwrap_or(2)
            .min(data.len() - i);
        let code = &data[i..i + len];
        let _ = cmap.cid(code);
        let _ = cmap.lookup_ref(code);
        i += len.max(1);
        steps += 1;
    }
});
