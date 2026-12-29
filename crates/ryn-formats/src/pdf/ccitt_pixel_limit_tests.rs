use super::*;

#[test]
fn sec_ccitt_columns_and_rows_obey_the_pixel_limit() {
    for (columns, rows) in [(16_384, 16_384), (1_u64 << 62, 31), (1 << 62, 1_u64 << 62)] {
        let source =
            format!("%PDF-1.4\n1 0 obj << /K -1 /Columns {columns} /Rows {rows} >> endobj");
        let doc = Document::load(source.as_bytes()).unwrap();
        let params = doc.object(1).as_dict();
        let result = decode(&doc, &[0xFF], params, 1, 1);
        assert!(
            matches!(result, Err(FormatError::Unsupported(_))),
            "{columns} columns and {rows} rows for an image of one pixel"
        );
    }
}
