use std::fs;

use ryn_api::fault::Fault;
use ryn_api::{BookId, LibraryId, Timestamp};
use ryn_host::TestHost;
use ryn_host::store::{lock_slot, store_error};
use ryn_store::Event;

use crate::{WordsFields, WordsHost};

#[derive(Default)]
struct TestWordsHost {
    host: TestHost,
    fields: WordsFields,
    known_thumbs: ryn_covers::KnownThumbs,
    dictionaries: ryn_dict::Dictionaries,
}

ryn_host::forward_host!(TestWordsHost, host);

impl WordsHost for TestWordsHost {
    fn words_fields(&self) -> &WordsFields {
        &self.fields
    }

    fn known_thumbs(&self) -> &ryn_covers::KnownThumbs {
        &self.known_thumbs
    }

    fn dictionaries(&self) -> &ryn_dict::Dictionaries {
        &self.dictionaries
    }
}

fn start() -> TestWordsHost {
    TestWordsHost::default()
}

#[test]
fn a_disk_error_before_the_first_open_stays_a_disk_error() {
    let host = start();
    let core = &host as &dyn WordsHost;
    fs::create_dir_all(core.paths().words_folder()).unwrap();
    fs::create_dir_all(&core.paths().cache_root).unwrap();
    assert!(!core.paths().words_cache().parent().unwrap().exists());
    let error = core.words_error(Fault::DiskError.error());
    assert_eq!(error.message, Fault::DiskError.message());
}

#[test]
fn a_cache_root_that_is_gone_is_a_folder_that_is_gone() {
    let host = start();
    let core = &host as &dyn WordsHost;
    fs::create_dir_all(core.paths().words_folder()).unwrap();
    if core.paths().cache_root.exists() {
        fs::remove_dir_all(&core.paths().cache_root).unwrap();
    }
    let error = core.words_error(Fault::DiskError.error());
    assert_eq!(error.message, Fault::FolderGone.message());
}

#[test]
fn my_words_come_back_after_a_call_that_found_a_damaged_page_of_the_cache() {
    let host = start();
    let core = &host as &dyn WordsHost;
    let words = || {
        core.with_words(|store| {
            let words = store.cache().words().map_err(store_error)?;
            Ok(words.into_iter().map(|w| w.term).collect::<Vec<_>>())
        })
    };
    core.with_words(|store| {
        ryn_host::store::append(
            store,
            vec![Event::WordSaved {
                term: "sietch".to_owned(),
                library: LibraryId("main".to_owned()),
                book: BookId(1),
                saved_at: Timestamp(10),
            }],
        )
    })
    .unwrap();
    *lock_slot(&core.words_fields().words).unwrap() = None;
    ryn_store::damage_table(&core.paths().words_cache(), "words");

    let _ = words();
    assert_eq!(words().unwrap(), ["sietch"]);
}
