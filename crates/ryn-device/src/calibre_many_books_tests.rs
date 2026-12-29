use super::*;

fn device_book(i: usize) -> DeviceBook {
    DeviceBook {
        path: format!("Books/Device book {i}.epub"),
        on_card: false,
        title: format!("Device book {i}"),
        attribution: Some("Someone Else".to_owned()),
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: format!("file:///mnt/onboard/Books/Device book {i}.epub"),
    }
}

fn library_book(i: usize) -> LibraryBook {
    LibraryBook {
        id: BookId(i as u64 + 1),
        title: format!("Library book {i}"),
        authors: vec!["A. Writer".to_owned()],
        device_path: None,
        calibre_uuid: None,
        comic: false,
    }
}

#[test]
fn the_first_library_book_of_each_rule_wins() {
    let mut first = library_book(0);
    first.title = "Dune".into();
    first.device_path = Some("Books/dune.epub".into());
    first.calibre_uuid = Some("u-1".into());
    let mut second = library_book(1);
    second.title = "Dune".into();
    second.device_path = Some("Books/dune.epub".into());
    second.calibre_uuid = Some("u-1".into());
    let library = [first, second];

    let mut by_path = device_book(0);
    by_path.path = "Books/dune.epub".into();
    let mut by_uuid = device_book(1);
    by_uuid.path = "Books/other.epub".into();
    let mut by_title = device_book(2);
    by_title.title = "DUNE".into();
    by_title.attribution = None;
    let calibre = [
        CalibreEntry {
            lpath: "Books/other.epub".into(),
            on_card: false,
            uuid: Some("u-1".into()),
            application_id: None,
            title: "Dune".into(),
            authors: None,
        },
        CalibreEntry {
            lpath: "Books/other.epub".into(),
            on_card: false,
            uuid: Some("u-2".into()),
            application_id: None,
            title: "Dune".into(),
            authors: None,
        },
    ];
    let device = [by_path, by_uuid, by_title];
    let matched: Vec<BookId> = match_books(&device, &library, &calibre)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(matched, [BookId(1), BookId(1)]);
}
