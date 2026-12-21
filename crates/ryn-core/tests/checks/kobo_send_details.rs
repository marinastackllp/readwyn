//! A second "Send to device" to a Kobo after "Edit details": the book on the Kobo gets the
//! details of the library (`docs/devices/kobo.md`, "The details of a sent book"). The Kobo keeps
//! the reading state and the highlights of a book that it has added.

#[path = "../support/mod.rs"]
mod support;

use std::path::Path;

use rusqlite::Connection;
use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, Format, LibraryId, SeriesRef};
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use support::Env;

const PIRANESI: BookId = BookId(7);
const KEPUB: &str = "Books/Susanna Clarke - Piranesi.kepub.epub";

fn database(mount: &Path) -> Connection {
    Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap()
}

/// Sends Piranesi to the Kobo, then lets the Kobo add it as the Kobo does when it leaves
/// USB mode: a `content` row with the size of the file, a reading state, and a highlight.
fn sent_and_added(env: &Env, lib: &LibraryId) -> Vec<u8> {
    write_device(&env.kobo(), &[]);
    let first = env.core.send_to_device(lib, &[PIRANESI]).unwrap();
    assert_eq!(first.copied, [PIRANESI], "precondition");
    let bytes = std::fs::read(env.kobo().join(KEPUB)).unwrap();
    // The device of the test is built again with the row of the book.
    std::fs::remove_file(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    let mut book = KoboBook::new(KEPUB, "Piranesi", "Susanna Clarke");
    book.read_status = 1;
    book.percent_read = 40;
    book.date_last_read = Some("2026-11-20T08:00:00.000".into());
    book.highlights = vec![KoboHighlight::new(
        "kobo-1",
        "OEBPS/ch1.xhtml",
        "A line from the Kobo.",
        None,
    )];
    book.file = Some(bytes.clone());
    write_device(&env.kobo(), &[book]);
    database(&env.kobo())
        .execute(
            "UPDATE content SET ___FileSize = ?1, MimeType = 'application/x-kobo-epub+zip'
             WHERE ContentType = 6",
            [bytes.len() as i64],
        )
        .unwrap();
    bytes
}

fn edit(env: &Env, lib: &LibraryId) {
    let edit = BookEdit {
        title: Some("Piranesi: A Novel".into()),
        authors: Some(vec!["Susanna Clarke".into(), "A. N. Editor".into()]),
        series: Some(Some(SeriesRef {
            name: "House Stories".into(),
            index: 2.0,
        })),
        publisher: Some(Some("Bloomsbury & Sons".into())),
        description: Some(Some("A house of <endless> halls.".into())),
        ..BookEdit::default()
    };
    env.core.edit_details(lib, PIRANESI, &edit).unwrap();
}

#[test]
fn a_second_send_gives_a_book_that_the_kobo_has_not_added_the_edited_details() {
    let env = Env::new();
    let lib = env.imported();
    write_device(&env.kobo(), &[]);
    assert!(env.core.device_options().unwrap().convert_to_kepub);

    // The book goes to the Kobo with its title.
    let first = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert_eq!(first.copied, [PIRANESI]);
    let kepub = env.kobo().join(KEPUB);
    let before = ryn_formats::read_metadata(&kepub, Format::Epub).unwrap();
    assert_eq!(before.title.as_deref(), Some("Piranesi"), "precondition");

    // The reader corrects the title in "Edit details". The sheet says: "Your Kobo keeps
    // the old details until you send the book again."
    let edit = BookEdit {
        title: Some("Piranesi: A Novel".into()),
        ..BookEdit::default()
    };
    let report = env.core.edit_details(&lib, PIRANESI, &edit).unwrap();
    assert_eq!(report.changed_fields, ["title"]);

    // The reader sends the book again, as the sheet tells.
    let again = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    let after = ryn_formats::read_metadata(&kepub, Format::Epub).unwrap();
    assert_eq!(
        after.title.as_deref(),
        Some("Piranesi: A Novel"),
        "after the edit and a second send, the book on the Kobo still has the old title \
         (the send report: copied {:?}, already on the device {:?})",
        again.copied,
        again.already_on_device
    );
}

#[test]
fn a_second_send_updates_the_details_on_the_kobo_and_keeps_the_reading_state() {
    let env = Env::new();
    let lib = env.imported();
    sent_and_added(&env, &lib);
    edit(&env, &lib);

    let again = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert_eq!(again.copied, [PIRANESI], "{again:?}");

    // The file has the details of the library.
    let kepub = env.kobo().join(KEPUB);
    let file = ryn_formats::read_metadata(&kepub, Format::Epub).unwrap();
    assert_eq!(file.title.as_deref(), Some("Piranesi: A Novel"));
    assert_eq!(file.authors, ["Susanna Clarke", "A. N. Editor"]);
    assert_eq!(file.publisher.as_deref(), Some("Bloomsbury & Sons"));
    assert_eq!(
        file.series.as_ref().map(|s| (s.name.as_str(), s.index)),
        Some(("House Stories", 2.0))
    );

    // The row of the book has them too, with the size of the new file: the Kobo does
    // not add the book again, so its reading state and its highlight stay.
    let size = std::fs::metadata(&kepub).unwrap().len() as i64;
    let conn = database(&env.kobo());
    let row: (
        String,
        String,
        String,
        String,
        String,
        String,
        i64,
        i64,
        i64,
    ) = conn
        .query_row(
            "SELECT Title, Attribution, Series, SeriesNumber, Publisher, Description,
                    ___FileSize, ReadStatus, ___PercentRead
             FROM content WHERE ContentType = 6",
            [],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        row,
        (
            "Piranesi: A Novel".to_owned(),
            "Susanna Clarke, A. N. Editor".to_owned(),
            "House Stories".to_owned(),
            "2".to_owned(),
            "Bloomsbury & Sons".to_owned(),
            "A house of <endless> halls.".to_owned(),
            size,
            1,
            40
        )
    );
    let highlights: i64 = conn
        .query_row("SELECT COUNT(*) FROM Bookmark", [], |r| r.get(0))
        .unwrap();
    assert_eq!(highlights, 1);
    drop(conn);
    assert!(!env.kobo().join(".kobo/KoboReader.sqlite-wal").exists());

    // A third send finds the same bytes and writes nothing.
    let third = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert_eq!(third.already_on_device, [PIRANESI], "{third:?}");
}

#[test]
fn a_send_while_the_kobo_adds_books_keeps_the_file_of_a_book_that_it_has_added() {
    let env = Env::new();
    let lib = env.imported();
    let before = sent_and_added(&env, &lib);
    edit(&env, &lib);
    // A book file that the Kobo has not added yet: the Kobo is still adding books.
    std::fs::write(env.kobo().join("Books/Other.epub"), b"not added yet").unwrap();

    let again = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert!(again.copied.is_empty(), "{again:?}");
    assert_eq!(again.skipped.len(), 1, "{again:?}");
    assert!(again.skipped[0].1.contains("still adding"), "{again:?}");
    // The file stays as it was: a file of another size would make the Kobo add the book
    // again as a new book, without its reading state.
    assert_eq!(std::fs::read(env.kobo().join(KEPUB)).unwrap(), before);
}

#[test]
fn a_second_send_of_a_title_with_decomposed_letters_keeps_the_row_of_the_book() {
    // The title as a book file can write it: `É` as `E` + U+0301, `ç` as `c` + U+0327.
    const TITLE: &str = "Piranesi (E\u{301}dition franc\u{327}aise)";
    const DECOMPOSED: &str =
        "Books/Susanna Clarke - Piranesi (E\u{301}dition franc\u{327}aise).kepub.epub";
    let env = Env::new();
    let lib = env.imported();
    write_device(&env.kobo(), &[]);
    let title = BookEdit {
        title: Some(TITLE.into()),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, PIRANESI, &title).unwrap();

    // The first send writes the book; the Kobo adds it when it leaves USB mode.
    let first = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert_eq!(first.copied, [PIRANESI], "precondition: {first:?}");
    let kepub = env.kobo().join(DECOMPOSED);
    let bytes = std::fs::read(&kepub).expect("precondition: the first send wrote the file");
    std::fs::remove_file(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    let mut book = KoboBook::new(DECOMPOSED, TITLE, "Susanna Clarke");
    book.read_status = 1;
    book.percent_read = 40;
    book.file = Some(bytes.clone());
    write_device(&env.kobo(), &[book]);
    database(&env.kobo())
        .execute(
            "UPDATE content SET ___FileSize = ?1, MimeType = 'application/x-kobo-epub+zip'
             WHERE ContentType = 6",
            [bytes.len() as i64],
        )
        .unwrap();

    let edit = BookEdit {
        description: Some(Some("A house of endless halls.".into())),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, PIRANESI, &edit).unwrap();
    let again = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
    assert_eq!(again.copied, [PIRANESI], "{again:?}");

    // The Kobo adds a book again as a new book, without its reading state, if the size
    // of its file differs from `___FileSize` of its row. The rows of the Kobo are read in
    // composed form (NFC), and the recorded path keeps the decomposed title.
    let size = std::fs::metadata(&kepub).unwrap().len() as i64;
    assert_ne!(size, bytes.len() as i64, "precondition: the file changed");
    let (row_size, description, status): (i64, Option<String>, i64) = database(&env.kobo())
        .query_row(
            "SELECT ___FileSize, Description, ReadStatus FROM content WHERE ContentType = 6",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        (row_size, description.as_deref(), status),
        (size, Some("A house of endless halls."), 1)
    );
}

#[test]
fn a_send_of_a_new_book_and_an_edited_book_updates_the_edited_book() {
    let env = Env::new();
    let lib = env.imported();
    sent_and_added(&env, &lib);
    edit(&env, &lib);
    let mut spec = BookSpec::new("The Lantern Keeper", "Ada Morrow");
    spec.chapters = vec![vec!["The lamp burned until the morning came.".into()]];
    let new_book = env.add_new_book(&lib, "lantern.epub", &spec);

    // Before the send, the Kobo has a row for every book file: it adds no books. The file
    // of the new book, which the same send writes first, does not stop the update of the
    // book that the Kobo has added.
    let report = env
        .core
        .send_to_device(&lib, &[new_book, PIRANESI])
        .unwrap();
    assert!(report.skipped.is_empty(), "{report:?}");
    assert_eq!(report.copied, [new_book, PIRANESI], "{report:?}");
    let (title, status): (String, i64) = database(&env.kobo())
        .query_row(
            "SELECT Title, ReadStatus FROM content WHERE ContentType = 6",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((title.as_str(), status), ("Piranesi: A Novel", 1));
}
