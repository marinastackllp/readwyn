#![no_main]

use libfuzzer_sys::fuzz_target;

/// The objects of a one-page PDF whose page has a simple font (`/F1`), a composite font
/// with a ToUnicode CMap (`/F2`), an image XObject (`/Im`), and a form XObject (`/Fm`).
/// Object 4, the content stream, follows.
const HEAD: &[u8] = b"%PDF-1.4\n\
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >> endobj\n\
3 0 obj << /Type /Page /Parent 2 0 R /Contents 4 0 R /Resources << /Font << /F1 5 0 R /F2 6 0 R >> /XObject << /Im 8 0 R /Fm 9 0 R >> >> >> endobj\n\
5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /FirstChar 32 /Widths [250 333 408 500 500 833 778 180 333 333 500 564] /Encoding << /BaseEncoding /WinAnsiEncoding /Differences [39 /quoteright 96 /quoteleft] >> >> endobj\n\
6 0 obj << /Type /Font /Subtype /Type0 /BaseFont /ABCDEF+Test /Encoding /Identity-H /DescendantFonts [10 0 R] /ToUnicode 7 0 R >> endobj\n\
7 0 obj << >>\nstream\n1 begincodespacerange <0000> <FFFF> endcodespacerange\n2 beginbfchar <0001> <0041> <0002> <00660069> endbfchar\n1 beginbfrange <0010> <0020> <0061> endbfrange\nendstream\nendobj\n\
8 0 obj << /Type /XObject /Subtype /Image /Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceGray /Length 1 >>\nstream\nx\nendstream\nendobj\n\
9 0 obj << /Type /XObject /Subtype /Form /BBox [0 0 100 100] /Matrix [1 0 0 1 10 10] /Resources << /Font << /F1 5 0 R >> /XObject << /Im 8 0 R >> >> >>\nstream\nq 10 0 0 10 0 0 cm /Im Do Q BT /F1 12 Tf 0 0 Td (Form) Tj ET\nendstream\nendobj\n\
10 0 obj << /Type /Font /Subtype /CIDFontType2 /BaseFont /ABCDEF+Test /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /DW 1000 /W [1 [500 600]] >> endobj\n";

fuzz_target!(|data: &[u8]| {
    let mut pdf = HEAD.to_vec();
    pdf.extend_from_slice(format!("4 0 obj << /Length {} >>\nstream\n", data.len()).as_bytes());
    pdf.extend_from_slice(data);
    pdf.extend_from_slice(b"\nendstream\nendobj\ntrailer << /Root 1 0 R >>\n%%EOF\n");
    let path = std::env::temp_dir().join(format!(
        "ryn-fuzz-{}-pdf_content_text_stream.pdf",
        std::process::id()
    ));
    if std::fs::write(&path, &pdf).is_err() {
        return;
    }
    let _ = ryn_formats::pdf::extract_text(&path);
});
