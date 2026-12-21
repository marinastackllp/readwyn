#![no_main]

// Wraps the input in an object stream (`/Type /ObjStm`) of a minimal PDF, so that the
// reader decodes it with a filter and a predictor and parses its objects. The first
// six bytes choose the filter, the predictor parameters, `/N`, and `/First`; the rest
// is the stream data.

use libfuzzer_sys::fuzz_target;

const FILTERS: [&str; 8] = [
    "",
    " /Filter /FlateDecode",
    " /Filter /LZWDecode",
    " /Filter /ASCIIHexDecode",
    " /Filter /ASCII85Decode",
    " /Filter /RunLengthDecode",
    " /Filter [/ASCIIHexDecode /FlateDecode]",
    " /Filter [/ASCII85Decode /LZWDecode]",
];
const PREDICTORS: [u8; 8] = [1, 2, 10, 11, 12, 13, 14, 15];
const BITS: [u8; 5] = [1, 2, 4, 8, 16];

fuzz_target!(|data: &[u8]| {
    let Some((head, body)) = data.split_first_chunk::<6>() else {
        return;
    };
    let filter = FILTERS[usize::from(head[0] % 8)];
    let predictor = PREDICTORS[usize::from(head[1] % 8)];
    let early = head[1] / 8 % 2;
    let colors = 1 + head[2] % 4;
    let bits = BITS[usize::from(head[2] / 4 % 5)];
    let columns = 1 + u32::from(head[3]);
    let count = head[4];
    let first = head[5];
    let params = if predictor > 1 || early == 0 {
        format!(
            " /DecodeParms << /Predictor {predictor} /Colors {colors} \
             /BitsPerComponent {bits} /Columns {columns} /EarlyChange {early} >>"
        )
    } else {
        String::new()
    };
    let mut pdf = format!(
        "%PDF-1.5\n1 0 obj\n<< /Type /ObjStm /N {count} /First {first} /Length {}{filter}{params} >>\nstream\n",
        body.len()
    )
    .into_bytes();
    pdf.extend_from_slice(body);
    pdf.extend_from_slice(b"\nendstream\nendobj\ntrailer\n<< /Root 2 0 R /Info 3 0 R >>\n%%EOF\n");
    let _ = ryn_formats::pdf::read_metadata_bytes(&pdf);
});
