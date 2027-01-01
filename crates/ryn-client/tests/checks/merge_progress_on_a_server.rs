use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, Level, LibraryId, ReadingPosition};

use crate::two_computers::{Computer, small_book};

fn read_to(
    computer: &Computer,
    library: &LibraryId,
    book: BookId,
    (chapter, offset): (usize, u32),
) -> f32 {
    let client = &computer.client;
    let reader = client.open_reader(library, book).unwrap();
    let place = ReadingPosition::new(reader.chapters[chapter].clone(), offset);
    client.set_reading_position(library, book, &place).unwrap();
    client.close_reader(library, book).unwrap();
    client
        .book(library, book)
        .unwrap()
        .row
        .percent_read
        .unwrap()
}

#[test]
fn the_choice_of_the_progress_goes_to_the_computer_that_has_the_library() {
    for takes_the_other in [false, true] {
        let (a, b) = (Computer::new(), Computer::new());
        let (library, kept) = a.library_with(&small_book("One Road"));
        let other = a.add(&library, &small_book("Another Road"));
        b.pair_with(&a, Level::Admin);
        let own = read_to(&a, &library, kept, (0, 1));
        let further = read_to(&a, &library, other, (1, 9));
        assert!(own < 1.0 && further > 40.0, "{own} and {further}");

        let plan = b.client.merge_plan(&library, kept, &[other]).unwrap();
        let choice = plan.progress.expect("the sheet asks");
        let books = choice.books.iter().map(|of| (of.book, of.percent));
        assert!(books.eq([(kept, own), (other, further)]), "{choice:?}");

        let mut merge = BookMerge {
            keep: kept,
            others: vec![other],
            files: Vec::new(),
            progress: None,
        };
        b.client.merge_duplicates(&library, &merge).unwrap_err();
        merge.progress = Some(if takes_the_other { other } else { kept });
        b.client.merge_duplicates(&library, &merge).unwrap();

        let wanted = if takes_the_other { further } else { own };
        let row = a.client.book(&library, kept).unwrap().row;
        assert_eq!(row.percent_read, Some(wanted), "{merge:?}");
    }
}
