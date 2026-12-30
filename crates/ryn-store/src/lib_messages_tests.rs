use super::*;
use ryn_api::fault::Fault;

#[test]
fn a_damaged_library_gives_no_path_and_no_words_of_the_cache_to_the_user() {
    let record = StoreError::Corrupt {
        path: "/x/000007.jsonl".into(),
        line: 3,
        message: "expected value".to_owned(),
    };
    let cache = StoreError::Cache(rusqlite::Error::InvalidQuery);
    let refused = StoreError::Invalid("/x/compaction.commit: expected value".to_owned());
    for error in [record, cache, refused] {
        assert_eq!(error.message(), Fault::FileFailed.message());
    }
}
