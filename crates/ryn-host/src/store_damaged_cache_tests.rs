use ryn_api::{BookQuery, Timestamp};

use super::*;
use crate::{Host, TestHost, with_store};

fn titles(host: &TestHost, library: &LibraryId) -> ApiResult<Vec<String>> {
    with_store(host, library, |store| {
        let books = store
            .cache()
            .list_books(&BookQuery::default(), store.blobs())
            .map_err(store_error)?;
        Ok(books.into_iter().map(|b| b.title).collect())
    })
}

#[test]
fn the_call_after_one_that_found_a_damaged_page_of_the_cache_works() {
    let host = TestHost::new();
    let library = host.add_library("main");
    with_store(&host, &library, |store| {
        append(
            store,
            vec![Event::BookAdded {
                book: BookId(1),
                title: "Dune".to_owned(),
                authors: vec!["Someone".to_owned()],
                added_at: Timestamp(10),
            }],
        )
    })
    .unwrap();
    host.store_slot(&library).unwrap().close();
    ryn_store::damage_table(&host.paths.cache_file(&library), "books");

    let _ = titles(&host, &library);
    assert_eq!(titles(&host, &library).unwrap(), ["Dune"]);
}
