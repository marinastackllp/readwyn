use super::*;

#[test]
fn the_size_of_a_format_is_the_size_of_its_blob_after_the_file_went() {
    let home = tempfile::tempdir().unwrap();
    let blobs = BlobStore::new(home.path().join("blobs"));
    let source = home.path().join("harbour-sketches.cbt");
    std::fs::write(&source, b"seven B").unwrap();
    let blob = blobs.put_file(&source, "cbt").unwrap();
    std::fs::remove_file(&source).unwrap();
    assert_eq!(stored_size(&blobs, &blob).unwrap(), 7);
}

#[test]
fn a_blob_that_is_gone_gives_the_fault() {
    let home = tempfile::tempdir().unwrap();
    let blobs = BlobStore::new(home.path().join("library").join("blobs"));
    let blob: BlobRef = format!("{}.cbt", "ab".repeat(32)).parse().unwrap();
    let error = stored_size(&blobs, &blob).unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::FolderGone.message());
}
