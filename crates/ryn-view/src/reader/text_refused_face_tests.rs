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

fn booker(face: u8, other_faces: &[u8], new_file: &str) -> FontAdd {
    let face_data = |n: &u8| vec![*n; 16];
    FontAdd {
        font: AddedFont {
            id: 7,
            family: "Booker".into(),
            faces: vec![face_data(&face)],
        },
        other_faces: other_faces.iter().map(face_data).collect(),
        new_files: vec![new_file.into()],
        system_family: None,
    }
}

#[test]
fn a_refused_bold_face_does_not_forget_the_regular_face_that_loaded() {
    let regular = (
        PathBuf::from("/a/Booker-Regular.ttf"),
        Ok(booker(0, &[], "/fonts/regular.font")),
    );
    let bold = || {
        (
            PathBuf::from("/a/Booker-Bold.ttf"),
            Ok(booker(1, &[0], "/fonts/bold.font")),
        )
    };
    for (regular_came, files, chosen) in [
        (
            "with the bold face",
            vec![regular, bold()],
            Some(ReaderFont::Added(7)),
        ),
        ("with an earlier add", vec![bold()], None),
    ] {
        let mut doc = doc();
        let applied = doc.apply_add_font_files(files, &[], |font| {
            if font.faces[0][0] == 0 {
                Ok(())
            } else {
                Err("The system could not load this font.".to_owned())
            }
        });
        assert_eq!(applied.chosen, chosen, "{regular_came}");
        assert_eq!(
            applied.forget,
            [(7, vec![PathBuf::from("/fonts/bold.font")])],
            "{regular_came}: only the file of the refused bold face goes"
        );
        assert!(
            doc.font_error.is_some(),
            "{regular_came}: the row Font names the refused file"
        );
    }
}

#[test]
fn a_good_face_brings_the_other_stored_faces_of_its_family() {
    let mut loaded = vec![];
    let applied = doc().apply_add_font_files(
        vec![(
            PathBuf::from("/a/Booker-Bold.ttf"),
            Ok(booker(1, &[0], "/fonts/bold.font")),
        )],
        &[],
        |font| {
            loaded.push(font.faces[0][0]);
            if font.faces[0][0] == 0 {
                return Err("The system could not load this font.".to_owned());
            }
            Ok(())
        },
    );
    assert_eq!(loaded, [1, 0]);
    assert_eq!(applied.chosen, Some(ReaderFont::Added(7)));
    assert!(applied.forget.is_empty(), "{applied:?}");
}
