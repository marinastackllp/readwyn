use super::*;

#[test]
fn the_import_mark_of_library_json_reads_with_a_byte_order_mark() {
    let dir = tempfile::tempdir().unwrap();
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice(
        br#"{"id": "0123456789abcdef0123456789abcdef", "format": 1, "importing": true, "importer": 4294967295}"#,
    );
    fs::write(dir.path().join(LIBRARY_FILE), &bytes).unwrap();
    assert!(import_stopped(dir.path()));
    assert!(import_marked(dir.path()).unwrap());
    assert!(!import_of_another_process(dir.path()));
}
