#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, HighlightColor, LibraryId, NewHighlight};
use support::Env;

const PIRANESI: BookId = BookId(7);

fn range_of(env: &Env, lib: &LibraryId, quote: &str) -> (u32, u32) {
    let path = env.core.book_file(lib, PIRANESI).unwrap();
    let book = ryn_formats::BookText::open(&path).unwrap();
    let reader = env.core.open_reader(lib, PIRANESI).unwrap();
    let text = book.chapter(&reader.chapters[0]).unwrap().text();
    let at = text.find(quote).unwrap();
    let start = text[..at].chars().count() as u32;
    (start, start + quote.chars().count() as u32)
}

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
    let lib = env.imported();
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
    let lib = env.imported();
    let quote = "My notes for the year filled two notebooks and part of a third.";
    let (start, end) = range_of(&env, &lib, quote);
    let length = env
        .core
        .open_reader(&lib, PIRANESI)
        .unwrap()
        .chapter_lengths[0];
    assert!(start > 0 && end <= length, "{start}..{end} of {length}");
    let made = env
        .core
        .create_highlight(&lib, PIRANESI, &new(start, end))
        .unwrap();
    let expected = start as f32 / length as f32;
    assert!(
        made.chapter_progress > 0.0 && made.chapter_progress < 1.0,
        "{}",
        made.chapter_progress
    );
    assert!(
        (made.chapter_progress - expected).abs() < 1e-4,
        "{} != {expected}",
        made.chapter_progress
    );
}
