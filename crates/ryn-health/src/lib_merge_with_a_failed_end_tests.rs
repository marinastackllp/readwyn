use ryn_api::Timestamp;
use ryn_host::{TestHost, with_store};

use super::review_of_a_removed_book_tests::TestHealthHost;
use super::*;

const KEPT: BookId = BookId(1);
const OTHER: BookId = BookId(2);

fn added(book: BookId) -> Event {
    Event::BookAdded {
        book,
        title: "Dune".to_owned(),
        authors: vec!["Frank Herbert".to_owned()],
        added_at: Timestamp(10),
    }
}

#[test]
fn a_merge_that_is_stored_gives_no_error_if_a_later_step_fails() {
    let host = TestHealthHost {
        host: TestHost::new(),
        health: KnownHealth::default(),
        thumbs: KnownThumbs::default(),
        runs: Mutex::default(),
        after_a_merge: Some(ApiError::other("The disk is full.")),
    };
    let library = host.host.add_library("main");
    let languages = vec!["tam".to_owned()];
    let events = vec![
        added(KEPT),
        added(OTHER),
        Event::VoiceDetected {
            book: KEPT,
            voice: None,
            source: None,
            rules: 1,
        },
        Event::LanguagesSet {
            book: OTHER,
            languages: languages.clone(),
        },
    ];
    with_store(&host, &library, |store| append(store, events)).unwrap();
    let merge = BookMerge {
        keep: KEPT,
        others: vec![OTHER],
        files: Vec::new(),
        progress: None,
    };

    (&host as &dyn HealthHost)
        .merge_books_of(&library, &merge)
        .unwrap();

    with_store(&host, &library, |store| {
        assert_eq!(host.detail(store, KEPT)?.row.languages, languages);
        let rules = store.cache().voice_rules(KEPT).map_err(store_error)?;
        assert_eq!(rules, Some(0), "the next look detects the voice");
        assert!(!store.cache().book_exists(OTHER).map_err(store_error)?);
        Ok(())
    })
    .unwrap();
}
