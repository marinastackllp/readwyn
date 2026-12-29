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
        comic: false,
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

#[cfg(target_os = "linux")]
#[test]
fn a_list_of_zeros_keeps_nothing_in_memory() {
    ryn_test_rules::own_process!();
    // As parsed JSON values, the zeros take at least 4.8 MB.
    let json = format!("[{}0]", "0,".repeat(150_000));
    let peak = || {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:"));
        let kb = line.unwrap().trim().trim_end_matches(" kB");
        kb.parse::<u64>().unwrap()
    };
    let before = peak();
    assert!(parse_calibre_list(json.as_bytes(), false).is_empty());
    let more = peak() - before;
    assert!(more < 2_000, "the list took {more} kB");
}

#[test]
fn at_most_the_limit_of_entries_is_kept() {
    let json = br#"[0, 0, 0, 0, {"lpath": "a"}, 0, {"lpath": "b"}, {"lpath": "c"}, 0]"#;
    let kept = |most: usize| -> Vec<String> {
        let entries = parse_entries(json, false, most);
        entries.into_iter().map(|entry| entry.lpath).collect()
    };
    assert_eq!(kept(2), ["a", "b"]);
    assert_eq!(kept(3), ["a", "b", "c"]);
}

#[test]
fn many_device_books_and_entries_match_by_maps() {
    let books = |count: usize| {
        let mut device = Vec::new();
        let mut library = Vec::new();
        let mut calibre = Vec::new();
        for i in 0..count {
            let path = i.to_string();
            let mut book = library_book(i as u64, &format!("L{i}"), "A. Writer");
            let mut title = format!("D{i}");
            match i % 4 {
                0 => book.device_path = Some(path.clone()),
                1 => book.calibre_uuid = Some(path.clone()),
                2 => title = book.title.clone(),
                _ => {}
            }
            device.push(device_book(&path, &title, None));
            calibre.push(CalibreEntry {
                lpath: path,
                on_card: false,
                uuid: Some(i.to_string()),
                application_id: None,
                title,
                authors: None,
            });
            library.push(book);
        }
        (device, library, calibre)
    };
    ryn_test_rules::cpu::assert_linear(
        "a match of the books of a device",
        1_500,
        books,
        |(device, library, calibre)| {
            let matched = match_books(&device, &library, &calibre).len();
            assert_eq!(matched, device.len() / 4 * 3);
        },
    );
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
