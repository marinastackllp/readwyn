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

#[test]
fn a_damaged_record_of_a_library_shows_no_path() {
    let error = store_error(StoreError::Corrupt {
        path: "/x/000007.jsonl".into(),
        line: 3,
        message: "expected value".to_owned(),
    });
    assert_eq!(error.kind, ErrorKind::Other);
    assert_eq!(error.message, ryn_api::fault::Fault::FileFailed.message());
}

#[test]
fn a_book_that_another_device_removed_has_a_message_for_the_user() {
    let host = crate::TestHost::new();
    let library = host.add_library("main");
    crate::with_store(&host, &library, |store| {
        for error in [
            live_book(store, BookId(7)).unwrap_err(),
            detail_without_notes(store, BookId(7)).unwrap_err(),
        ] {
            assert_eq!(error.kind, ErrorKind::NotFound);
            assert_eq!(error.message, text!("core-book-gone"));
        }
        Ok(())
    })
    .unwrap();
}
