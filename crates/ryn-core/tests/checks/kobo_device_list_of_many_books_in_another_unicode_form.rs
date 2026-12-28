use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::support::Env;
use ryn_api::calls::*;

const ROWS: usize = 2_000;

fn composed(i: usize) -> String {
    format!("Caf\u{e9} {i:05}.kepub.epub")
}

fn decomposed(i: usize) -> String {
    format!("Cafe\u{301} {i:05}.kepub.epub")
}

fn books_at(
    conn: &rusqlite::Connection,
    root: &Path,
    range: std::ops::Range<usize>,
    on_card: bool,
) {
    let folder = root.join("Books");
    fs::create_dir_all(&folder).unwrap();
    let prefix = if on_card { "sd" } else { "onboard" };
    let mut insert = conn
        .prepare(
            "INSERT INTO content (ContentID, ContentType, MimeType, Title, Attribution, \
             ReadStatus, ___PercentRead, FirstTimeReading, ___UserID) \
             VALUES (?1, 6, 'application/kepub+zip', ?2, 'Someone', 0, 0, 'true', '')",
        )
        .unwrap();
    for i in range {
        let id = format!("file:///mnt/{prefix}/Books/{}", composed(i));
        insert
            .execute(rusqlite::params![id, format!("Caf\u{e9} {i:05}")])
            .unwrap();
        fs::write(folder.join(decomposed(i)), b"x").unwrap();
    }
}

#[test]
fn a_kobo_of_many_books_in_nfd_lists_each_file_in_time() {
    let env = Env::new();
    let lib = env.core.create_library("Library").unwrap().id;
    ryn_fixtures::kobo::write_device(&env.kobo(), &[]);
    let card = env.paths.mount_roots[0].join("KOBO SD");
    ryn_fixtures::kobo::write_calibre_device_files(&card, "A", &[]);
    let mut conn = rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    let rows = conn.transaction().unwrap();
    books_at(&rows, &env.kobo(), 0..ROWS / 2, false);
    books_at(&rows, &card, ROWS / 2..ROWS, true);
    rows.commit().unwrap();
    drop(conn);
    let contents = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the list of 2,000 books, with one read of each folder",
        move || env.core.device_books(&lib).unwrap(),
    );
    assert_eq!(contents.not_in_library.len(), ROWS, "each row is a book");
    for (i, book) in contents.not_in_library.iter().enumerate() {
        assert_eq!(book.on_card, i >= ROWS / 2, "{}", book.path);
        assert_eq!(book.path, format!("Books/{}", composed(i)));
        assert_eq!(book.size, Some(1), "the file of {} is found", book.path);
    }
}
