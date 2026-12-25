use super::*;

fn library_book(id: u64, author: &str, comic: bool) -> LibraryBook {
    LibraryBook {
        id: BookId(id),
        title: "Persepolis".into(),
        authors: vec![author.into()],
        device_path: None,
        calibre_uuid: Some("u-1".into()),
        comic,
    }
}

fn on_device(path: &str) -> DeviceBook {
    DeviceBook {
        path: path.into(),
        on_card: false,
        title: "Persepolis".into(),
        attribution: Some("Marjane Satrapi".into()),
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: String::new(),
    }
}

fn of_calibre(path: &str) -> CalibreEntry {
    CalibreEntry {
        lpath: path.into(),
        on_card: false,
        uuid: Some("u-1".into()),
        application_id: None,
        title: "Persepolis".into(),
        authors: None,
    }
}

const TEXT: BookId = BookId(3);
const COMIC: BookId = BookId(4);

#[test]
fn a_file_on_the_device_finds_the_book_of_its_kind() {
    let text = library_book(3, "Marjane Satrapi", false);
    let comic = library_book(4, "Marjane Satrapi", true);
    for library in [[text.clone(), comic.clone()], [comic, text]] {
        for (path, book) in [
            ("Books/p.kepub.epub", TEXT),
            ("Books/p.CBZ", COMIC),
            ("Books/p.pdf", TEXT),
        ] {
            let device = [on_device(path)];
            for calibre in [vec![], vec![of_calibre(path)]] {
                let found = match_books(&device, &library, &calibre);
                assert_eq!(found[0].0, book, "{path} {calibre:?}");
            }
        }
    }
}

#[test]
fn a_file_of_the_other_kind_still_finds_the_only_book() {
    let library = [library_book(3, "Marjane Satrapi", false)];
    let device = [on_device("Books/p.cbz")];
    for calibre in [vec![], vec![of_calibre("Books/p.cbz")]] {
        assert_eq!(match_books(&device, &library, &calibre)[0].0, TEXT);
    }
}
