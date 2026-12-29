#[test]
fn sec_a_path_with_a_drive_or_a_backslash_is_no_path_of_the_device() {
    let base = tempfile::tempdir().unwrap();
    let copy = super::fake::kobo_copy(base.path());
    assert!(
        copy.accepts("Books/Frank Herbert - Dune.kepub.epub", true),
        "the write-back refused a book of a send"
    );
    for path in [
        "C:/Users/reader/Documents/Thesis.pdf",
        "C:\\Users\\reader\\Documents\\Thesis.pdf",
        "\\\\host\\share\\Thesis.pdf",
        "D:Thesis.pdf",
        "Books\\..\\..\\Thesis.pdf",
    ] {
        assert!(
            !copy.accepts(path, true),
            "the write-back of a device copy takes the path {path:?} of the server; \
             on Windows it names a file outside the device"
        );
    }
}
