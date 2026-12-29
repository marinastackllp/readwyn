use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, HighlightColor, NewHighlight};
use ryn_fixtures::books::BookSpec;

const PIRANESI: BookId = BookId(7);

fn new(start: u32, end: u32) -> NewHighlight {
    NewHighlight {
        chapter: 0,
        start,
        end,
        color: HighlightColor::Yellow,
        note: None,
    }
}

#[test]
fn mut_a_selection_to_the_end_of_the_chapter_is_highlighted() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
    let length = reader.chapter_lengths[0];
    assert!(length > 40, "chapter 0 has text: {length}");
    let made = env
        .core
        .create_highlight(&lib, PIRANESI, &new(length - 30, length))
        .unwrap();
    assert!(!made.text.trim().is_empty());
    let anchor = made.anchor.unwrap();
    assert!(anchor.end <= length && anchor.end > length - 30);
    assert!(
        env.core
            .create_highlight(&lib, PIRANESI, &new(length - 30, length + 1))
            .is_err()
    );
}

#[test]
fn mut_the_progress_of_a_highlight_is_its_share_of_the_chapter() {
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let mut spec = BookSpec::new("One Chapter", "Ann Author");
    spec.chapters = vec![vec!["0123456789".repeat(10)]];
    let book = env.add_new_book(&lib, "one.epub", &spec);
    let reader = env.core.open_reader(&lib, book).unwrap();
    assert_eq!(reader.chapter_lengths, [100]);
    let made = env.core.create_highlight(&lib, book, &new(25, 40)).unwrap();
    assert_eq!(made.chapter_progress, 0.25);
}
