use super::*;

const LIMIT_PIXELS: u64 = 64 * 1024 * 1024;

#[test]
fn sec_ccitt_columns_and_rows_obey_the_pixel_limit() {
    let doc =
        Document::load(b"%PDF-1.4\n1 0 obj << /K -1 /Columns 16384 /Rows 16384 >> endobj").unwrap();
    let params = doc.resolve(&Object::Ref(1, 0)).as_dict();
    assert!(params.is_some(), "the parameters must load");
    let result = decode(&doc, &[0xFF], params, 1, 1);
    if let Ok(out) = result {
        let pixels = out.len() as u64 * 8;
        assert!(
            pixels <= LIMIT_PIXELS,
            "CCITT decode of a 1 x 1 image gave {} bytes ({} pixels), more than the \
             limit of {} pixels: Columns and Rows of DecodeParms are not bounded",
            out.len(),
            pixels,
            LIMIT_PIXELS
        );
    }
}
