use crate::support::Env;
use ryn_api::ErrorKind;
use ryn_api::calls::*;

#[test]
fn sec_notebook_search_refuses_a_query_over_1024_characters() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let hits = env
        .core
        .search_highlights(&lib, &"\u{e9}".repeat(1024))
        .expect("a query of 1024 characters was refused");
    assert!(hits.is_empty(), "a query of only 'é' matched a highlight");
    let error = env
        .core
        .search_highlights(&lib, &"\u{e9}".repeat(1025))
        .expect_err("a query of 1025 characters was not refused");
    assert_eq!(error.kind, ErrorKind::Invalid);
}
