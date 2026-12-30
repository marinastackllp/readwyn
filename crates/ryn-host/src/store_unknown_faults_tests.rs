use super::*;

#[test]
fn an_unknown_error_of_the_library_folder_shows_no_path_and_no_words_of_the_system() {
    let error = store_error(StoreError::Io {
        path: "/x/000007.jsonl".into(),
        source: std::io::Error::other("the words of the system"),
    });
    assert_eq!(error.kind, ErrorKind::Io);
    assert_eq!(error.message, ryn_api::fault::Fault::FileFailed.message());
}
