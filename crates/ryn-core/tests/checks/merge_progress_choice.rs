use crate::support::Env;
use crate::support::copies::paragraphs;
use ryn_api::calls::*;
use ryn_api::health::{BookMerge, BookProgress, ProgressChoice, ReadingData};
use ryn_api::reading_place::share_at;
use ryn_api::{BookEdit, BookId, ErrorKind, Format, LibraryId, ReadingPosition, ReadingStatus};

fn book(env: &Env, lib: &LibraryId, title: &str) -> BookId {
    env.added_text(lib, title, &paragraphs(title, 12), 3)
}

fn percent(env: &Env, lib: &LibraryId, book: BookId) -> Option<f32> {
    env.core.book(lib, book).unwrap().row.percent_read
}

#[test]
fn the_plan_has_the_choice_only_if_the_kept_book_is_at_0_percent_and_another_is_further() {
    let env = Env::new();
    let lib = env.home_library();
    let [unread, at_0, also_at_0, at_59, at_75] =
        ["Emma", "Persuasion", "Evelina", "Camilla", "Cecilia"]
            .map(|title| book(&env, &lib, title));
    env.read_to(&lib, at_0, 0, 5);
    env.read_to(&lib, also_at_0, 0, 9);
    env.read_to(&lib, at_59, 2, 100);
    env.read_to(&lib, at_75, 3, 9);
    let of = |book| percent(&env, &lib, book);
    assert_eq!((of(at_0), of(also_at_0)), (Some(0.0), Some(0.0)));
    assert!(of(at_59) > Some(50.0) && of(at_75) > of(at_59), "setup");

    let choice = |keep, others: &[BookId]| {
        let plan = env.core.merge_plan(&lib, keep, others);
        plan.unwrap().progress
    };
    let wanted = |books: &[BookId], likely| {
        let books = books.iter().map(|&book| BookProgress {
            book,
            percent: of(book).unwrap(),
        });
        let books = books.collect();
        Some(ProgressChoice { books, likely })
    };
    for (keep, others) in [
        (unread, vec![at_59]),
        (at_0, vec![unread, also_at_0]),
        (at_59, vec![at_0]),
        (at_59, vec![at_75]),
    ] {
        assert_eq!(choice(keep, &others), None, "{keep} from {others:?}");
    }
    assert_eq!(choice(at_0, &[at_59]), wanted(&[at_0, at_59], at_59));
    assert_eq!(
        choice(at_0, &[unread, also_at_0, at_75, at_59]),
        wanted(&[at_0, at_75, at_59], at_75),
        "each book that is further"
    );
}

#[test]
fn each_choice_gives_its_progress_and_its_place_with_each_file() {
    for chosen in 0..3 {
        for file in 0..3 {
            let env = Env::new();
            let lib = env.home_library();
            let books = ["Persuasion", "Emma", "Evelina"].map(|title| book(&env, &lib, title));
            let places = [(0, 5), (2, 100), (3, 100)];
            let places: Vec<ReadingPosition> = books
                .iter()
                .zip(places)
                .map(|(book, (chapter, offset))| env.read_to(&lib, *book, chapter, offset))
                .collect();
            let [kept, first, second] = books;
            let wanted = percent(&env, &lib, books[chosen]).unwrap();

            let merge = BookMerge {
                keep: kept,
                others: vec![first, second],
                files: vec![(Format::Epub, books[file])],
                progress: Some(books[chosen]),
            };
            env.core.merge_duplicates(&lib, &merge).unwrap();

            let case = format!("the progress of {chosen}, the file of {file}");
            assert_eq!(percent(&env, &lib, kept), Some(wanted), "{case}");
            let reader = env.core.open_reader(&lib, kept).unwrap();
            if chosen == file {
                assert_eq!(reader.position.as_ref(), Some(&places[chosen]), "{case}");
            }
            let at = reader.position.as_ref().map_or(0.0, |place| {
                let chapter = reader.chapter_index(&place.chapter).unwrap() as u32;
                share_at(&reader.chapter_lengths, chapter, place.offset) * 100.0
            });
            assert!((at - wanted).abs() <= 1.0, "{case}: {at} % for {wanted} %");
        }
    }
}

#[test]
fn a_merge_without_the_choice_is_refused_and_keeps_each_book() {
    let env = Env::new();
    let lib = env.home_library();
    let [kept, other, outside] =
        ["Persuasion", "Emma", "Evelina"].map(|title| book(&env, &lib, title));
    env.read_to(&lib, kept, 0, 5);
    env.read_to(&lib, other, 2, 100);
    env.read_to(&lib, outside, 2, 100);
    for progress in [None, Some(outside)] {
        let merge = BookMerge {
            keep: kept,
            others: vec![other],
            files: Vec::new(),
            progress,
        };
        let error = env.core.merge_duplicates(&lib, &merge).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid, "{progress:?}: {error}");
        assert_eq!(percent(&env, &lib, kept), Some(0.0), "{progress:?}");
        assert!(env.core.book(&lib, other).is_ok(), "{progress:?}");
    }
}

#[test]
fn a_choice_that_the_sheet_offers_no_more_is_refused_and_keeps_each_book() {
    let (first, at_59, at_75, at_83) = ((0, 5), (2, 100), (3, 9), (3, 100));
    // The book that moved after the sheet opened, where it is now, and the book that the user chose.
    for (moved, now, chosen, works) in [
        (0, Some(at_83), 1, false),
        (0, None, 1, false),
        (1, Some(first), 1, false),
        (1, Some(at_83), 1, true),
        (0, Some(at_83), 0, true),
        (1, Some(at_83), 0, true),
    ] {
        let case = format!("{moved} moved to {now:?}, {chosen} is chosen");
        let env = Env::new();
        let lib = env.home_library();
        let books = ["Persuasion", "Emma", "Evelina"].map(|title| book(&env, &lib, title));
        for (book, (chapter, offset)) in books.into_iter().zip([first, at_59, at_75]) {
            env.read_to(&lib, book, chapter, offset);
        }
        let [kept, other, third] = books;
        let plan = env.core.merge_plan(&lib, kept, &[other, third]).unwrap();
        assert_eq!(plan.progress.unwrap().books.len(), 3, "setup: {case}");
        match now {
            Some((chapter, offset)) => drop(env.read_to(&lib, books[moved], chapter, offset)),
            None => env.core.set_status(&lib, books[moved], Some(Read)).unwrap(),
        }
        let before = books.map(|book| percent(&env, &lib, book));
        let merge = BookMerge {
            keep: kept,
            others: vec![other, third],
            files: Vec::new(),
            progress: Some(books[chosen]),
        };
        let merged = env.core.merge_duplicates(&lib, &merge);
        assert_eq!(merged.is_ok(), works, "{case}: {merged:?}");
        if works {
            assert_eq!(percent(&env, &lib, kept), before[chosen], "{case}");
        } else {
            let error = merged.unwrap_err();
            assert_eq!(error.kind, ErrorKind::Invalid, "{case}: {error}");
            let after = books.map(|book| percent(&env, &lib, book));
            assert_eq!(after, before, "{case}");
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Step {
    Open,
    OpenAt59,
    Status(ReadingStatus),
    ReadInGoodreadsWithoutDate,
}
use ReadingStatus::{CurrentlyReading, DidNotFinish, Read, ToRead};
use Step::{Open, OpenAt59, ReadInGoodreadsWithoutDate, Status};

fn read_in_goodreads(env: &Env, lib: &LibraryId, book: BookId) {
    let edit = BookEdit {
        identifiers: [("goodreads".to_owned(), Some("1905".to_owned()))].into(),
        ..BookEdit::default()
    };
    env.core.edit_details(lib, book, &edit).unwrap();
    let export = "Book Id,Title,Author,Date Read,Exclusive Shelf,My Review\n\
                  1905,Persuasion,Mira Okafor,,read,\n";
    let preview = env.core.preview_goodreads_import(lib, export).unwrap();
    assert!(!preview.changes.is_empty(), "setup");
    env.core
        .import_goodreads(lib, export, &preview.changes)
        .unwrap();
}

#[test]
fn the_progress_of_the_kept_book_is_selected_first_if_it_was_started_again() {
    let histories: &[(&[Step], bool)] = &[
        (&[Open], false),
        (&[Status(ToRead), Open], false),
        (&[Open, Status(DidNotFinish)], false),
        (&[Open, Status(DidNotFinish), Status(ToRead)], false),
        (&[Status(Read), Status(CurrentlyReading)], true),
        (
            &[Open, Status(DidNotFinish), Status(CurrentlyReading)],
            true,
        ),
        (&[OpenAt59, Status(Read), Open], true),
        (&[OpenAt59, Status(DidNotFinish), Open], true),
        (&[OpenAt59, ReadInGoodreadsWithoutDate, Open], true),
    ];
    for (steps, started_again) in histories {
        let env = Env::new();
        let lib = env.home_library();
        let [kept, other] = ["Persuasion", "Emma"].map(|title| book(&env, &lib, title));
        env.read_to(&lib, other, 2, 100);
        for step in *steps {
            match *step {
                Open => drop(env.read_to(&lib, kept, 0, 5)),
                OpenAt59 => drop(env.read_to(&lib, kept, 2, 100)),
                Status(status) => env.core.set_status(&lib, kept, Some(status)).unwrap(),
                ReadInGoodreadsWithoutDate => read_in_goodreads(&env, &lib, kept),
            }
        }
        assert_eq!(percent(&env, &lib, kept), Some(0.0), "{steps:?}");
        let likely = if *started_again { kept } else { other };
        let plan = env.core.merge_plan(&lib, kept, &[other]).unwrap();
        assert!(plan.reading.contains(&ReadingData::Progress), "{steps:?}");
        let selected = plan.progress.map(|choice| choice.likely);
        assert_eq!(selected, Some(likely), "{steps:?}");
    }
}
