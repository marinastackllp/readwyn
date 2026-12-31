use crate::reader::four_chapters;
use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::reading_place::end_of_chapter;
use ryn_api::{
    BookId, LibraryId, ReadOutcome, ReaderBook, ReadingPosition, ReadingStatus, RenderBlock,
};
use ryn_fixtures::books::{BookSpec, cover_jpeg, epub};

const PIRANESI: BookId = BookId(7);

fn percent_of(book: &ReaderBook, position: &ReadingPosition) -> u64 {
    let index = book
        .chapters
        .iter()
        .position(|c| *c == position.chapter)
        .expect("the position names a chapter of the book");
    let total: u64 = book.chapter_lengths.iter().map(|l| u64::from(*l)).sum();
    let before: u64 = book.chapter_lengths[..index]
        .iter()
        .map(|l| u64::from(*l))
        .sum::<u64>()
        + u64::from(position.offset.min(book.chapter_lengths[index]));
    before * 100 / total
}

#[test]
fn set_progress_moves_the_place_where_the_reader_opens() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);

    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let early = ReadingPosition::new(book.chapters[0].clone(), 100);
    env.core
        .set_reading_position(&lib, PIRANESI, &early)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    let early_percent = percent_of(&book, &early);
    assert!(early_percent < 20, "the test needs an early place");

    env.core.record_progress(&lib, PIRANESI, 80.0).unwrap();
    assert_eq!(
        env.core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(80.0)
    );

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    let opened_at = reopened
        .position
        .clone()
        .expect("the book has a place to open at");
    let opened_percent = percent_of(&reopened, &opened_at);
    assert!(
        (75..=80).contains(&opened_percent),
        "the reader opens at {opened_percent} % (the old stored place), not at the 80 % \
         that Set in the Details tab gave"
    );

    let next = ReadingPosition::new(opened_at.chapter.clone(), opened_at.offset + 1);
    env.core
        .set_reading_position(&lib, PIRANESI, &next)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    let percent = env
        .core
        .book(&lib, PIRANESI)
        .unwrap()
        .row
        .percent_read
        .unwrap_or(0.0);
    assert!(
        percent >= 75.0,
        "one page turn after the open replaced the progress of 80 % with {percent} %"
    );
}

#[test]
fn a_book_closed_on_its_first_page_opens_on_its_first_page() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);

    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert!(
        book.chapters.len() >= 2,
        "the test needs a book of chapters"
    );
    let later = ReadingPosition::new(book.chapters.last().unwrap().clone(), 0);
    env.core
        .set_reading_position(&lib, PIRANESI, &later)
        .unwrap();
    let progress = env.core.book(&lib, PIRANESI).unwrap().row.percent_read;
    assert!(
        progress.is_some_and(|p| p >= 20.0),
        "the test needs progress well into the book, got {progress:?}"
    );

    let start = ReadingPosition::new(book.chapters[0].clone(), 0);
    env.core
        .set_reading_position(&lib, PIRANESI, &start)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(
        reopened.position,
        Some(start),
        "the book was closed on its first page, but the reader opens it at the old \
         progress of {progress:?} %"
    );
}

#[test]
fn after_set_a_return_to_the_stored_place_sticks() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);

    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let start = ReadingPosition::new(book.chapters[0].clone(), 0);
    env.core
        .set_reading_position(&lib, PIRANESI, &start)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    env.core.record_progress(&lib, PIRANESI, 80.0).unwrap();

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_ne!(
        reopened.position,
        Some(start.clone()),
        "Set moves the place"
    );
    env.core
        .set_reading_position(&lib, PIRANESI, &start)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();

    let again = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(
        again.position,
        Some(start),
        "the user went back to the first page after Set, but the reader opens at the \
         progress of Set again"
    );
}

#[test]
fn set_of_the_shown_percent_moves_the_place_from_the_start_of_the_book() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let turn = |chapter: &String| {
        let position = ReadingPosition::new(chapter.clone(), 0);
        env.core
            .set_reading_position(&lib, PIRANESI, &position)
            .unwrap();
    };
    turn(book.chapters.last().unwrap());
    turn(&book.chapters[0]);
    env.core.close_reader(&lib, PIRANESI).unwrap();
    let shown = env.core.book(&lib, PIRANESI).unwrap().row.percent_read;
    let shown = shown.expect("the book has a progress");
    assert!((20.0..100.0).contains(&shown), "{shown}");

    env.core.record_progress(&lib, PIRANESI, shown).unwrap();

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    let opened_at = reopened.position.clone().expect("a place to open at");
    let opened = percent_of(&reopened, &opened_at);
    assert!(
        opened.abs_diff(shown as u64) <= 1,
        "the reader opens at {opened} %, not at the {shown} % of Set"
    );
}

#[test]
fn a_book_read_to_its_end_opens_at_its_start() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);

    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let late = ReadingPosition::new(book.chapters.last().unwrap().clone(), 0);
    env.core
        .set_reading_position(&lib, PIRANESI, &late)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(
        env.core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(100.0)
    );

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(
        reopened.position, None,
        "a book read to its end opens at its start, not at the stored place"
    );
}

#[test]
fn reading_again_from_the_status_menu_starts_at_zero() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);

    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let late = ReadingPosition::new(book.chapters.last().unwrap().clone(), 0);
    env.core
        .set_reading_position(&lib, PIRANESI, &late)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();

    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(detail.row.status, Some(ReadingStatus::CurrentlyReading));
    assert_eq!(detail.row.percent_read, Some(0.0));
    assert!(
        detail
            .reads
            .iter()
            .any(|r| r.outcome == ReadOutcome::Finished),
        "the earlier read stays: {:?}",
        detail.reads
    );
    assert!(
        detail
            .reads
            .iter()
            .any(|r| r.outcome == ReadOutcome::InProgress),
        "a new read starts: {:?}",
        detail.reads
    );

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    if let Some(position) = &reopened.position {
        assert_eq!(
            percent_of(&reopened, position),
            0,
            "the new read starts at the start of the book, not at {position:?}"
        );
    }
}

fn picture_book(env: &Env) -> (LibraryId, BookId) {
    book_that_ends_with_pictures(env, vec![Vec::new(); 5])
}

/// A chapter without a paragraph has one picture.
fn book_that_ends_with_pictures(env: &Env, chapters: Vec<Vec<String>>) -> (LibraryId, BookId) {
    let mut spec = BookSpec::new("The Lantern Parade", "Wren Aldous");
    spec.chapters = chapters;
    spec.blocks = (0..spec.chapters.len())
        .filter(|chapter| spec.chapters[*chapter].is_empty())
        .map(|chapter| (chapter, 0, "<img src=\"../images/page.jpg\"/>".to_owned()))
        .collect();
    spec.images = vec![(
        "page.jpg".to_owned(),
        cover_jpeg([200, 30, 30], [30, 30, 200]),
    )];
    let lib = env.core.create_library("Library").unwrap().id;
    let file = env.file("parade.epub", &epub(&spec));
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    (lib, book)
}

#[test]
fn a_book_with_a_percent_and_no_place_opens_at_the_percent() {
    let env = Env::new();
    let (lib, book) = picture_book(&env);
    env.core.record_progress(&lib, book, 20.0).unwrap();
    let reader = env.core.open_reader(&lib, book).unwrap();
    assert_eq!(reader.chapter_lengths, [1; 5]);
    let place = reader.position.expect("the pictures open at the percent");
    assert_eq!(place.chapter, reader.chapters[1], "the pictures");

    let novel = four_chapters(&env, &lib);
    env.core.record_progress(&lib, novel, 40.0).unwrap();
    let reader = env.core.open_reader(&lib, novel).unwrap();
    let place = reader.position.expect("the text opens at the percent");
    assert_eq!(place.chapter, reader.chapters[1], "the text");
    assert!((58..=62).contains(&place.offset), "the text: {place:?}");
}

#[test]
fn a_page_turn_in_a_book_of_pictures_records_progress_and_starts_a_read() {
    let env = Env::new();
    let (lib, book) = picture_book(&env);
    let reader = env.core.open_reader(&lib, book).unwrap();
    let turn = |chapter: usize, offset| {
        let position = ReadingPosition::new(reader.chapters[chapter].clone(), offset);
        env.core
            .set_reading_position(&lib, book, &position)
            .unwrap();
        env.core.book(&lib, book).unwrap().row
    };
    assert_eq!(turn(0, 0).percent_read, None);
    let row = turn(1, 0);
    assert_eq!(row.percent_read, Some(20.0));
    assert_eq!(row.status, Some(ReadingStatus::CurrentlyReading));
    assert!(row.last_read.is_some());
    assert_eq!(turn(4, 0).percent_read, Some(80.0), "the last picture");
    assert_eq!(turn(4, 1).percent_read, Some(100.0), "the end");
}

#[test]
fn a_book_that_ends_with_pictures_is_finished_at_its_end() {
    let text = || vec!["The lanterns went out one by one.".to_owned()];
    let books = [
        ("one chapter of pictures", vec![vec![]]),
        ("chapters of pictures", vec![vec![]; 3]),
        ("pictures after the text", vec![text(), vec![], vec![]]),
    ];
    for (what, chapters) in books {
        let env = Env::new();
        let (lib, book) = book_that_ends_with_pictures(&env, chapters);
        let reader = env.core.open_reader(&lib, book).unwrap();
        let last = reader.chapters.len() - 1;
        let row_after = |chapter: usize, offset| {
            let chapter = reader.chapters[chapter].clone();
            let position = ReadingPosition::new(chapter, offset);
            let core = &env.core;
            core.set_reading_position(&lib, book, &position).unwrap();
            core.book(&lib, book).unwrap().row
        };
        assert_eq!(row_after(0, 0).percent_read, None, "{what}: the first page");
        let first = row_after(last, 0).percent_read;
        let is_book_start = last == 0;
        assert_eq!(first.is_none(), is_book_start, "{what}: {first:?}");
        assert!(first.is_none_or(|p| p < 100.0), "{what}: {first:?}");
        let end = end_of_chapter(&reader.chapter_lengths, last as u32);
        let row = row_after(last, end);
        assert_eq!(row.percent_read, Some(100.0), "{what}: the end");
        env.core.close_reader(&lib, book).unwrap();
        let again = env.core.open_reader(&lib, book).unwrap();
        assert_eq!(again.position, None, "{what}: opens again at the start");
    }
}

#[test]
fn a_book_opens_again_at_a_picture_after_its_last_text() {
    let env = Env::new();
    let mut spec = BookSpec::new("The Lantern Parade", "Wren Aldous");
    spec.chapters = vec![vec![], vec!["The lanterns went out.".to_owned()]];
    spec.images = vec![(
        "page.jpg".to_owned(),
        cover_jpeg([200, 30, 30], [30, 30, 200]),
    )];
    let picture = "<div><img src=\"../images/page.jpg\"/></div>".to_owned();
    spec.blocks = vec![(0, 0, picture.repeat(9)), (1, 1, picture.repeat(9))];
    let lib = env.core.create_library("Library").unwrap().id;
    let file = env.file("parade.epub", &epub(&spec));
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let reader = env.core.open_reader(&lib, book).unwrap();
    for (index, chapter) in reader.chapters.iter().enumerate() {
        let shown = env.core.reader_chapter(&lib, book, index as u32).unwrap();
        let mut pictures = shown.blocks.iter().filter_map(|block| match block {
            RenderBlock::Image(image) => Some(image.offset),
            _ => None,
        });
        let position = ReadingPosition::new(
            chapter.clone(),
            pictures.nth(4).expect("a picture in the middle"),
        );
        env.core
            .set_reading_position(&lib, book, &position)
            .unwrap();
        let percent = env.core.book(&lib, book).unwrap().row.percent_read;
        assert!(percent.is_some_and(|p| p < 100.0), "{percent:?}");
        env.core.close_reader(&lib, book).unwrap();
        let again = env.core.open_reader(&lib, book).unwrap();
        assert_eq!(again.position, Some(position));
    }
}

/// A device knows no picture of the place, and it sends the percent back that it got.
#[test]
fn a_progress_at_the_percent_of_the_place_keeps_its_picture() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let place = ReadingPosition {
        block: 3,
        ..ReadingPosition::new(reader.chapters[1].clone(), 20)
    };
    let core = &env.core;
    core.set_reading_position(&lib, PIRANESI, &place).unwrap();
    core.close_reader(&lib, PIRANESI).unwrap();
    let percent = core.book(&lib, PIRANESI).unwrap().row.percent_read.unwrap();
    let place_after = |percent| {
        core.record_progress(&lib, PIRANESI, percent).unwrap();
        core.open_position(&lib, PIRANESI).unwrap()
    };

    assert_eq!(place_after(percent), Some(place));
    let moved = place_after(80.0).expect("a place");
    assert_eq!(moved.block, 0, "{moved:?}");
}
