#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kindle::collections;

fuzz_target!(|data: &[u8]| {
    let books = [
        ("documents/Dune - Frank Herbert.mobi".to_owned(), None),
        ("documents/Emma.azw".to_owned(), Some("B00EMMA".to_owned())),
    ];
    if let Some(found) = collections::read(data, &books) {
        for membership in &found {
            assert!(!membership.collection.trim().is_empty());
            assert!(books.iter().any(|(path, _)| *path == membership.content_id));
        }
        assert!(found.windows(2).all(|w| {
            (&w[0].collection, &w[0].content_id) < (&w[1].collection, &w[1].content_id)
        }));
    }
});
