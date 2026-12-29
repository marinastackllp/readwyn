use ryn_reader::ReaderDoc;

pub fn open(epub: &[u8]) -> (tempfile::TempDir, ReaderDoc) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, epub).unwrap();
    let doc = ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    (dir, doc)
}
