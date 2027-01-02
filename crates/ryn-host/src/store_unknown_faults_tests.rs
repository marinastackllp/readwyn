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
fn a_damaged_record_of_a_library_says_that_the_library_is_damaged() {
    for of in [store_error, open_error] {
        let error = of(StoreError::Corrupt {
            path: "/x/000007.jsonl".into(),
            line: 3,
            message: "expected value".to_owned(),
        });
        assert_eq!(error.kind, ErrorKind::Other);
        assert_eq!(error.message, text!("core-library-damaged"));
    }
}

#[test]
fn only_a_refusal_at_an_open_is_a_damaged_library() {
    let refused = || StoreError::Invalid("/x/compaction.commit: expected value".to_owned());
    let at_open = open_error(refused());
    assert_eq!(at_open.kind, ErrorKind::Other);
    assert_eq!(at_open.message, text!("core-library-damaged"));
    let of_a_step = store_error(refused());
    assert_eq!(of_a_step.kind, ErrorKind::Invalid);
    assert_eq!(
        of_a_step.message,
        ryn_api::fault::Fault::FileFailed.message()
    );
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
