use std::cell::Cell;

use super::*;
use crate::log::encode_line;
use crate::test_library::{Dirs, added, dirs, open, titles, try_open};

/// More segments (two times 64) than `log::read_each` reads on the calling thread.
const MANY: u64 = 200;

fn line(seq: u64, event: &Event) -> String {
    encode_line(seq, Timestamp(1), "other-mac", event)
}

fn title(book: u64, title: &str) -> Event {
    Event::TitleSet {
        book: BookId(book),
        title: title.to_owned(),
    }
}

fn write_segment(d: &Dirs, number: u64, text: &str) {
    let log = d.data.join("log");
    fs::create_dir_all(&log).unwrap();
    fs::write(log.join(format!("{number:06}.jsonl")), text).unwrap();
}

fn listings() -> usize {
    log::LISTINGS.with(Cell::get)
}

#[test]
fn an_open_lists_the_log_folder_once() {
    let d = dirs();
    for n in 1..=3 {
        write_segment(&d, n, &line(n, &added(n, &format!("Book {n}"))));
    }
    let before = listings();
    let store = open(&d);
    assert_eq!(listings() - before, 1, "an open with a fresh cache");
    assert_eq!(store.cache().applied().unwrap(), 3);
    drop(store);
    let before = listings();
    let store = open(&d);
    assert_eq!(listings() - before, 1, "an open with the cache");
    assert_eq!(titles(&store).len(), 3);
}

#[test]
fn a_log_of_many_segments_gives_the_cache_of_its_order() {
    let d = dirs();
    write_segment(&d, 1, &line(1, &added(1, "Start")));
    for n in 2..=MANY {
        let seq = MANY + 2 - n;
        write_segment(&d, n, &line(seq, &title(1, &format!("T{seq}"))));
    }
    write_segment(&d, MANY + 1, &line(MANY, &title(1, "Copy")));
    let mut store = open(&d);
    assert_eq!(titles(&store), [format!("T{MANY}")]);
    assert_eq!(store.cache().applied().unwrap(), MANY);
    let marks = store.cache().applied_segments().unwrap();
    assert_eq!(marks.len() as u64, MANY + 1);
    let records = store.append(vec![title(1, "Next")]).unwrap();
    assert_eq!(records[0].seq, MANY + 1);

    store.rebuild_cache().unwrap();
    assert_eq!(titles(&store), ["Next"]);
    assert_eq!(store.cache().applied().unwrap(), MANY + 1);
    drop(store);
    let store = open(&d);
    assert_eq!(titles(&store), ["Next"]);
}

#[test]
fn the_error_of_many_segments_is_the_first_in_their_order() {
    let d = dirs();
    for n in 1..=MANY {
        let mut text = line(n, &title(1, &format!("T{n}")));
        if n == 70 || n == 170 {
            text = text.replace(&format!("\"T{n}\""), "\"X\"");
            text.push_str(&line(n + 10_000, &title(1, "After")));
        }
        write_segment(&d, n, &text);
    }
    let error = try_open(&d)
        .err()
        .expect("a damaged record in the middle of a segment");
    match error {
        StoreError::Corrupt { path, line, .. } => {
            assert!(path.ends_with("000070.jsonl"), "{}", path.display());
            assert_eq!(line, 1);
        }
        other => panic!("{other}"),
    }
}
