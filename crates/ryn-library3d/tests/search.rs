//! The search stays fast in a large library (`ryn_library3d::search`).

mod common;

use std::time::Duration;

use ryn_library3d::order::shelf_order;
use ryn_library3d::search::SearchIndex;

#[test]
fn a_search_of_60000_books_takes_a_few_milliseconds() {
    let books = common::sample_library(60_000);
    let order = shelf_order(&books);
    let index = SearchIndex::new(&books, &order);
    // The CPU time (`ryn_test_rules::cpu`): the 7 searches took 0.44 s in a debug build under
    // nextest on 2026-12-18, so the budget is about ten times that. A release build measured
    // at most 15 ms for one search on an Apple M5 Mac under load.
    ryn_test_rules::cpu::within(
        Duration::from_secs(5),
        "7 searches of 60,000 books",
        move || {
            for query in ["o", "os", "ostr", "winter or", "zzz", "Åberg", "cycle 4"] {
                let results = index.search(&books, query);
                assert!(results.matches.len() <= 8);
            }
        },
    );
}
