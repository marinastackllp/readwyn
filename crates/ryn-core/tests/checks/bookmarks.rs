use crate::support::{Env, data_folder, record_count};
use ryn_api::calls::*;
use ryn_api::{BookId, Bookmark, ErrorKind, LibraryId, ReaderBook, ReadingPosition, Timestamp};

const PIRANESI: BookId = BookId(7);

fn place(reader: &ReaderBook, chapter: usize, offset: u32) -> ReadingPosition {
    ReadingPosition::new(reader.chapters[chapter].clone(), offset)
}

fn marks(env: &Env, lib: &LibraryId) -> Vec<Bookmark> {
    env.core.open_reader(lib, PIRANESI).unwrap().bookmarks
}

#[test]
fn a_bookmark_keeps_its_place_its_chapter_and_the_start_of_its_text() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert!(reader.bookmarks.is_empty());
    let before = record_count(&data_folder(&env.core, &lib));
    let file = env.core.book_file(&lib, PIRANESI).unwrap();
    let book = ryn_formats::BookText::open(&file).unwrap();
    let text = book.chapter(&reader.chapters[0]).unwrap().text();
    let at = text.find("My notes for the year").unwrap();
    let position = place(&reader, 0, text[..at].chars().count() as u32);
    let made = env.core.add_bookmark(&lib, PIRANESI, &position).unwrap();
    assert_eq!(
        record_count(&data_folder(&env.core, &lib)),
        before + 1,
        "one log record"
    );
    assert_eq!(made.position, position);
    assert_eq!(made.title.as_deref(), Some("The First Hall"));
    assert!(
        made.text
            .starts_with("My notes for the year filled two notebooks and part of a third."),
        "{:?}",
        made.text
    );
    assert!(made.text.chars().count() <= 200, "{:?}", made.text);
    assert!(!made.text.contains('\n'), "{:?}", made.text);
    assert_eq!(marks(&env, &lib), std::slice::from_ref(&made));
    assert_eq!(env.core.book(&lib, PIRANESI).unwrap().bookmarks, [made]);
}

#[test]
fn a_bookmark_is_still_there_after_a_restart() {
    let mut env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let position = ReadingPosition {
        block: 3,
        ..place(&reader, 0, 40)
    };
    let made = env.core.add_bookmark(&lib, PIRANESI, &position).unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    env.restart();
    assert_eq!(made.position, position);
    assert_eq!(marks(&env, &lib), [made]);
}

#[test]
fn the_reader_gets_the_bookmarks_in_reading_order() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert!(reader.chapters.len() >= 2);
    for (chapter, offset, block) in [(1, 0, 0), (0, 90, 2), (0, 90, 1), (0, 10, 3)] {
        let position = ReadingPosition {
            block,
            ..place(&reader, chapter, offset)
        };
        env.core.add_bookmark(&lib, PIRANESI, &position).unwrap();
    }
    let places: Vec<(String, u32, u32)> = marks(&env, &lib)
        .into_iter()
        .map(|b| (b.position.chapter, b.position.offset, b.position.block))
        .collect();
    assert_eq!(
        places,
        [
            (reader.chapters[0].clone(), 10, 3),
            (reader.chapters[0].clone(), 90, 1),
            (reader.chapters[0].clone(), 90, 2),
            (reader.chapters[1].clone(), 0, 0),
        ]
    );
}

#[test]
fn a_bookmark_goes_and_a_second_removal_writes_nothing() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let made = env
        .core
        .add_bookmark(&lib, PIRANESI, &place(&reader, 0, 0))
        .unwrap();
    env.core.remove_bookmark(&lib, PIRANESI, &made.id).unwrap();
    assert!(marks(&env, &lib).is_empty());
    let before = record_count(&data_folder(&env.core, &lib));
    env.core.remove_bookmark(&lib, PIRANESI, &made.id).unwrap();
    assert_eq!(record_count(&data_folder(&env.core, &lib)), before);
}

#[test]
fn a_place_in_no_chapter_of_the_book_is_refused() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    env.core.open_reader(&lib, PIRANESI).unwrap();
    let position = ReadingPosition::new("no/such/chapter.xhtml".into(), 0);
    let error = env
        .core
        .add_bookmark(&lib, PIRANESI, &position)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(marks(&env, &lib).is_empty());
}

#[test]
fn a_bookmark_that_goes_again_replaces_itself() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let bookmark = Bookmark {
        id: "made-offline".into(),
        position: place(&reader, 0, 5),
        title: Some("The First Hall".into()),
        text: "I am determined".into(),
        created: Timestamp(1_700_000_000_000),
    };
    env.core.put_bookmark(&lib, PIRANESI, &bookmark).unwrap();
    env.core.put_bookmark(&lib, PIRANESI, &bookmark).unwrap();
    assert_eq!(marks(&env, &lib), std::slice::from_ref(&bookmark));
}

#[test]
fn an_offline_bookmark_keeps_4096_bytes_of_its_title_and_a_longer_text_is_refused() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let put = |id: &str, title: String, text: usize| {
        let bookmark = Bookmark {
            id: id.into(),
            position: place(&reader, 0, 5),
            title: Some(title),
            text: "x".repeat(text),
            created: Timestamp(1_700_000_000_000),
        };
        env.core.put_bookmark(&lib, PIRANESI, &bookmark)
    };
    let title_of = |id: &str| {
        let kept = marks(&env, &lib).into_iter().find(|b| b.id == id);
        kept.expect(id).title.unwrap()
    };
    put("whole", "t".repeat(4096), 4096).unwrap();
    assert_eq!(title_of("whole"), "t".repeat(4096));
    // The 2 bytes of the last letter are the bytes 4096 and 4097.
    put("cut", format!("{}\u{e9}", "t".repeat(4095)), 0).unwrap();
    assert_eq!(title_of("cut"), "t".repeat(4095));
    let error = put("long", String::new(), 4097).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
}

#[test]
fn a_book_that_is_removed_takes_its_bookmarks_with_it() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let made = env
        .core
        .add_bookmark(&lib, PIRANESI, &place(&reader, 0, 0))
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    env.core.remove_book(&lib, PIRANESI).unwrap();
    env.core.compact(&lib).unwrap();
    let log = data_folder(&env.core, &lib).join("log");
    let mut text = String::new();
    for entry in std::fs::read_dir(log).unwrap() {
        text.push_str(&std::fs::read_to_string(entry.unwrap().path()).unwrap());
    }
    assert!(
        !text.contains(&made.id),
        "the record of the bookmark is gone"
    );
}

#[test]
fn the_text_of_a_bookmark_has_no_readings_of_ruby() {
    use ryn_fixtures::books::{self, BookSpec};
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let mut spec = BookSpec::new("東京の朝", "Anna Berg");
    spec.language = "ja".to_owned();
    spec.markup = true;
    spec.chapters = vec![vec![
        "朝、私は<ruby>東京<rt>とうきょう</rt></ruby>へ<ruby>行<rt>い</rt></ruby>きました。"
            .to_owned(),
    ]];
    let path = env.file("tokyo.epub", &books::epub(&spec));
    let report = env.core.add_books(&lib, &[path]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    let book = report.added[0];
    let reader = env.core.open_reader(&lib, book).unwrap();
    let bookmark = env
        .core
        .add_bookmark(&lib, book, &place(&reader, 0, 0))
        .unwrap();
    env.core.close_reader(&lib, book).unwrap();
    assert_eq!(
        bookmark.text, "朝、私は東京へ行きました。",
        "the row of the bookmark shows the readings of the ruby, which the page does not \
         show, inside the text of the page"
    );
}
