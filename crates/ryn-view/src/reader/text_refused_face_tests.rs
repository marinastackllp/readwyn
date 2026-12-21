//! A face of an added font that the text system refuses must not make the reader forget
//! the whole family, when a face of that family loaded.
//!
//! The core gives each face of one family the same number (`AddedFont::id`, from the
//! family name), and `Backend::remove_reader_font(id)` deletes every file of that family
//! from `fonts/`. The front end removes each number of `FontsAdded::forget` with that call
//! (`ryn_ui::reader::text`, `forget_font`). So `forget` must never name a family that has
//! a face that loaded: the files of the font that the user added, and that the page now
//! shows, would be deleted.

use super::*;
use crate::reader::model::ReaderModel;
use crate::reader::source::Source;
use ryn_api::{BookId, LibraryId, ReaderBook};

fn doc() -> ReaderDoc {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "A book".into(),
        chapters: vec![],
        chapter_lengths: vec![],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    )
    .doc
}

/// The family "Booker" as the core gives it after each add: the same number for every
/// face, and the faces of the family that the folder holds.
fn booker(faces: usize) -> AddedFont {
    AddedFont {
        id: 7,
        family: "Booker".into(),
        faces: (0..faces).map(|n| vec![n as u8; 16]).collect(),
    }
}

#[test]
fn a_refused_bold_face_does_not_forget_the_regular_face_that_loaded() {
    let mut doc = doc();
    // The user picks Booker-Regular.ttf and Booker-Bold.ttf in "Add font…". Both pass the
    // check of the core, which keeps a copy of each in `fonts/`. The text system loads the
    // regular face and refuses the bold face (`docs/reading/reader.md`, "Added fonts": "If the
    // text system refuses a font that the check passed").
    let mut calls = 0;
    let applied = doc.apply_add_font_files(
        vec![
            (PathBuf::from("/a/Booker-Regular.ttf"), Ok(booker(1))),
            (PathBuf::from("/a/Booker-Bold.ttf"), Ok(booker(2))),
        ],
        |_| {
            calls += 1;
            if calls == 1 {
                Ok(())
            } else {
                Err("The system could not load this font.".to_owned())
            }
        },
    );
    // The regular face loaded: it becomes the font of the page.
    assert_eq!(applied.chosen, Some(ReaderFont::Added(7)));
    // Each number of `forget` goes to `remove_reader_font`, which deletes every face of the
    // family: the regular face that the page now shows would go too.
    assert!(
        !applied.forget.contains(&7),
        "the refused bold face makes the reader forget the family 7, so \
         `remove_reader_font(7)` deletes the regular face that loaded and that is now the \
         font of the page: {applied:?}"
    );
}

#[test]
fn a_refused_bold_face_does_not_forget_the_regular_face_of_an_earlier_add() {
    let mut doc = doc();
    // The user added Booker-Regular.ttf last week. Now the user adds Booker-Bold.ttf, and
    // the text system refuses it. The folder holds both faces of the family.
    let applied = doc.apply_add_font_files(
        vec![(PathBuf::from("/a/Booker-Bold.ttf"), Ok(booker(2)))],
        |_| Err("The system could not load this font.".to_owned()),
    );
    assert_eq!(applied.chosen, None);
    assert!(
        applied.forget.is_empty(),
        "the refused bold face makes the reader forget the family of the regular face that \
         the user added before: {applied:?}"
    );
    assert!(
        doc.font_error.is_some(),
        "the row Font names the refused file"
    );
}
