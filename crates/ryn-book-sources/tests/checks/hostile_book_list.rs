use std::time::{Duration, Instant};

use ryn_api::{BookListFault, MAX_BOOK_LIST_ENTRIES};
use ryn_book_sources::list::{EntryFault, MAX_LIST_BYTES, read_list};

/// The budget is 30 seconds. The slowest test build uses a large part of this time.
const MAX_TIME: Duration = Duration::from_secs(20);

fn list(entries: &str) -> Vec<u8> {
    format!("{{\"version\":1,\"entries\":[{entries}]}}").into_bytes()
}

fn entry(n: usize) -> String {
    format!(
        r#"{{"id":"sample-{n}","title":"Sample {n}","language":"en","description":"Text.",
        "genres":["Adventure"],"words":1,"added":"2027-01-15",
        "epub":{{"sha256":"{n:064x}","size":1}},"cover":{{"sha256":"{n:064x}","size":1}}}}"#
    )
}

#[test]
fn sec_a_million_entries_end_at_the_limit() {
    let start = Instant::now();
    let read = read_list(&list(&vec!["{}"; 1_000_000].join(","))).unwrap();
    assert!(read.entries.is_empty());
    assert_eq!(read.left_out.len(), MAX_BOOK_LIST_ENTRIES + 1);
    assert_eq!(read.left_out.last().unwrap().fault, EntryFault::PastLimit);
    assert!(start.elapsed() < MAX_TIME);
}

#[test]
fn sec_only_the_entries_under_the_limit_stay() {
    let entries: Vec<String> = (0..MAX_BOOK_LIST_ENTRIES + 5).map(entry).collect();
    let read = read_list(&list(&entries.join(","))).unwrap();
    assert_eq!(read.entries.len(), MAX_BOOK_LIST_ENTRIES);
    assert_eq!(read.left_out.len(), 1);
}

#[test]
fn sec_deep_nesting_ends_no_thread() {
    let depth = 2_000_000;
    let deep = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    let in_a_field = format!("{{\"id\":{}{}}}", "[".repeat(50_000), "]".repeat(50_000));
    let good = entry(1);
    let read = read_list(&list(&format!("{deep},{in_a_field},{good}"))).unwrap();
    assert_eq!(read.entries.len(), 1);
    assert_eq!(read.left_out[0].fault, EntryFault::TooLarge);
    assert_eq!(read.left_out[1].fault, EntryFault::NotReadable);

    let open = "[".repeat(8_000_000);
    assert_eq!(read_list(open.as_bytes()), Err(BookListFault::BadAnswer));
    assert_eq!(read_list(&list(&open)), Err(BookListFault::BadAnswer));
}

#[test]
fn sec_a_list_past_its_bytes_is_not_read() {
    let mut bytes = list(&entry(1));
    bytes.resize(MAX_LIST_BYTES as usize, b' ');
    assert_eq!(read_list(&bytes).unwrap().entries.len(), 1);
    bytes.push(b' ');
    assert_eq!(read_list(&bytes), Err(BookListFault::BadAnswer));
}
