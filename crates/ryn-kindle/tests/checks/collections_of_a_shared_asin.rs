use std::fmt::Write;
use std::time::Duration;

use ryn_kindle::collections::read;

const BUDGET: Duration = Duration::from_secs(10);

fn books(count: usize, name_length: usize) -> Vec<(String, Option<String>)> {
    let name = "x".repeat(name_length);
    (0..count)
        .map(|i| {
            (
                format!("documents/{i:04} {name}.mobi"),
                Some("u".to_owned()),
            )
        })
        .collect()
}

#[test]
fn sec_an_asin_item_that_a_collection_repeats_counts_once() {
    let books = books(1_000, 10);
    let items = vec![r##""#u^EBOK""##; 200_000].join(",");
    let json = format!(r#"{{"A@en-US":{{"items":[{items}]}}}}"#);
    let found = ryn_test_rules::cpu::within(BUDGET, "200,000 items of one ASIN", move || {
        read(json.as_bytes(), &books)
    });
    assert_eq!(found.unwrap().len(), 1_000);
}

#[test]
fn sec_many_collections_of_a_shared_asin_do_not_fill_the_memory() {
    let books = books(2_000, 1_000);
    let mut json = "{".to_owned();
    for i in 0..5_000 {
        let comma = if i == 0 { "" } else { "," };
        write!(json, r##"{comma}"c{i}":{{"items":["#u"]}}"##).unwrap();
    }
    json.push('}');
    let found = ryn_test_rules::cpu::within(BUDGET, "5,000 collections of one ASIN", move || {
        read(json.as_bytes(), &books)
    });
    assert_eq!(found, None);
}
