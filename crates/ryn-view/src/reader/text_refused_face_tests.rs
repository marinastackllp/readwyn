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
    assert_eq!(applied.chosen, Some(ReaderFont::Added(7)));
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
