use super::*;

fn device_book(path: &str, title: &str, author: Option<&str>) -> DeviceBook {
    DeviceBook {
        path: path.into(),
        on_card: false,
        title: title.into(),
        attribution: author.map(str::to_owned),
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: path.into(),
    }
}

fn library_book(id: u64, title: &str, author: &str) -> LibraryBook {
    LibraryBook {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        device_path: None,
        calibre_uuid: None,
    }
}

#[test]
fn the_list_keeps_its_entries_and_skips_other_values() {
    let json = br#"[0, "x", null, [1, [2]], {"a": {"b": 1}},
        {"lpath": "/Books/A.mobi", "title": "A", "uuid": "u-a", "application_id": 7},
        {"lpath": 5, "title": "No path"},
        {"lpath": "Books/B.mobi", "application_id": -1, "uuid": 3, "extra": [1, 2]}]"#;
    let entries = parse_calibre_list(json, true);
    assert_eq!(
        entries,
        [
            CalibreEntry {
                lpath: "Books/A.mobi".into(),
                on_card: true,
                uuid: Some("u-a".into()),
                application_id: Some(7),
                title: "A".into(),
                authors: None,
            },
            CalibreEntry {
                lpath: "Books/B.mobi".into(),
                on_card: true,
                uuid: None,
                application_id: None,
                title: String::new(),
                authors: None,
            },
        ]
    );
}

#[test]
fn a_file_that_is_not_a_list_gives_no_entries() {
    for bytes in [&b"{}"[..], b"[1, 2", b"[] trailing", b"not json", b""] {
        assert!(parse_calibre_list(bytes, false).is_empty(), "{bytes:?}");
    }
}

#[test]
fn a_list_of_millions_of_zeros_keeps_nothing_in_memory() {
    // 20,000,000 zeros: a value of 32 bytes for each takes 640 MB.
    let mut json = Vec::with_capacity(40_000_002);
    json.push(b'[');
    for _ in 0..20_000_000 {
        json.extend_from_slice(b"0,");
    }
    json.extend_from_slice(b"0]");
    assert!(parse_calibre_list(&json, false).is_empty());
}

#[test]
fn at_most_the_limit_of_entries_is_kept() {
    let mut json = String::from("[");
    for i in 0..MAX_CALIBRE_ENTRIES + 10 {
        json.push_str(&format!(r#"{{"lpath":"b{i}"}},"#));
    }
    json.push_str(r#"{"lpath":"last"}]"#);
    let entries = parse_calibre_list(json.as_bytes(), false);
    assert_eq!(entries.len(), MAX_CALIBRE_ENTRIES);
    assert_eq!(entries[0].lpath, "b0");
}

#[test]
fn many_device_books_and_entries_match_by_maps() {
    // 100,000 stale entries and 100,000 books: a walk of the list for each book takes
    // some 10^10 comparisons.
    let mut calibre: Vec<CalibreEntry> = (0..100_000)
        .map(|i| CalibreEntry {
            lpath: format!("Books/Gone {i}.txt"),
            on_card: false,
            uuid: Some(format!("gone-{i}")),
            application_id: None,
            title: format!("Gone {i}"),
            authors: None,
        })
        .collect();
    calibre.extend((0..100_000).map(|i| CalibreEntry {
        lpath: format!("Books/Book {i}.txt"),
        on_card: false,
        uuid: Some(format!("uuid-{i}")),
        application_id: None,
        title: format!("Book {i}"),
        authors: None,
    }));
    let device: Vec<DeviceBook> = (0..100_000)
        .map(|i| device_book(&format!("Books/Book {i}.txt"), &format!("Book {i}"), None))
        .collect();
    let mut library = vec![library_book(1, "Zoo Book", "Zoo Author")];
    let mut by_uuid = library_book(2, "Another title", "Someone");
    by_uuid.calibre_uuid = Some("uuid-77".into());
    library.push(by_uuid);
    library.push(library_book(3, "Book 5", "Zoo Author"));
    // The CPU time (`ryn_test_rules::cpu`): the work took 0.96 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    let found = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(10),
        "a match of 100,000 device books with 200,000 entries",
        move || {
            match_books(&device, &library, &calibre)
                .iter()
                .map(|(id, book)| (id.0, book.path.clone()))
                .collect::<Vec<(u64, String)>>()
        },
    );
    let found: Vec<(u64, &str)> = found.iter().map(|(id, p)| (*id, p.as_str())).collect();
    assert_eq!(found, [(3, "Books/Book 5.txt"), (2, "Books/Book 77.txt")]);
}

#[test]
fn a_recorded_path_comes_first_and_two_books_of_one_title_need_the_author() {
    let device = [
        device_book("Books/Dune.mobi", "Dune", Some("Frank Herbert")),
        device_book("Books/Emma.mobi", "Emma", None),
    ];
    let mut recorded = library_book(9, "Other", "Someone");
    recorded.device_path = Some("Books/Emma.mobi".into());
    let library = [
        library_book(1, "Dune", "Brian Herbert"),
        library_book(2, "Dune", "Frank Herbert"),
        recorded,
        library_book(4, "Emma", "Jane Austen"),
    ];
    let matches = match_books(&device, &library, &[]);
    let found: Vec<u64> = matches.iter().map(|(id, _)| id.0).collect();
    assert_eq!(found, [2, 9]);
}
