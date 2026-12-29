use ryn_api::{BookListFault, MAX_BOOK_LIST_ENTRIES};
use ryn_book_sources::list::{EntryFault, LeftOut, MAX_LIST_BYTES, read_list};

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
fn sec_a_list_with_too_many_entries_ends_at_the_limit() {
    let mut entries = vec!["{}".to_owned(); MAX_BOOK_LIST_ENTRIES - 1];
    entries.extend([entry(1), entry(2), entry(3)]);
    let read = read_list(&list(&entries.join(","))).unwrap();
    let ids: Vec<&str> = read.entries.iter().map(|entry| entry.id.as_str()).collect();
    assert_eq!(ids, ["sample-1"], "the last place under the limit");
    let past = LeftOut {
        place: MAX_BOOK_LIST_ENTRIES,
        fault: EntryFault::PastLimit,
    };
    assert_eq!(read.left_out.last(), Some(&past));
    assert_eq!(read.left_out.len(), MAX_BOOK_LIST_ENTRIES);
}

#[test]
fn sec_deep_nesting_ends_no_thread() {
    // Deeper than the stack of a thread, and larger than an entry can be.
    let depth = 200_000;
    let deep = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    let in_a_field = format!("{{\"id\":{}{}}}", "[".repeat(50_000), "]".repeat(50_000));
    let good = entry(1);
    let read = read_list(&list(&format!("{deep},{in_a_field},{good}"))).unwrap();
    assert_eq!(read.entries.len(), 1);
    assert_eq!(read.left_out[0].fault, EntryFault::TooLarge);
    assert_eq!(read.left_out[1].fault, EntryFault::NotReadable);

    let open = "[".repeat(depth);
    assert_eq!(read_list(open.as_bytes()), Err(BookListFault::BadAnswer));
    assert_eq!(read_list(&list(&open)), Err(BookListFault::BadAnswer));
}

#[test]
fn sec_a_list_past_its_bytes_is_not_read() {
    let list_of = |bytes: usize| {
        let entry = entry(1);
        let start = format!("{{\"version\":1,\"entries\":[{entry}],\"other\":\"");
        let filled = "a".repeat(bytes - start.len() - 2);
        format!("{start}{filled}\"}}").into_bytes()
    };
    let longest = list_of(MAX_LIST_BYTES as usize);
    assert_eq!(read_list(&longest).unwrap().entries.len(), 1);
    let longer = list_of(MAX_LIST_BYTES as usize + 1);
    assert_eq!(read_list(&longer), Err(BookListFault::BadAnswer));
}
