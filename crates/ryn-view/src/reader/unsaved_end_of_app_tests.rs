use ryn_api::{BookId, HighlightChange, LibraryId, PartialBackend};

use super::*;

fn target() -> BookTarget {
    BookTarget {
        library: LibraryId("lib".into()),
        book: BookId(7),
    }
}

fn begin(unsaved: &UnsavedNotes, id: &str, base: Option<&str>, text: &str) -> NoteStore {
    let edit = NoteEdit::note(id.into(), text.into());
    unsaved.begin(target(), edit, base.map(str::to_owned), false)
}

#[test]
fn a_newer_text_replaces_the_texts_before_it_and_their_notes() {
    let unsaved = UnsavedNotes::default();
    let first = begin(&unsaved, "h", Some("stored"), "first");
    let _ = begin(&unsaved, "h", Some("stored"), "second");
    let kept = unsaved.kept(&target(), "h").expect("the text").note;
    assert_eq!(kept.text.as_deref(), Some("second"));
    for stored in ["stored", "first"] {
        let change = kept.change_of(Some(stored));
        assert_eq!(change, Some(HighlightChange::note(Some("second".into()))));
    }
    struct NoStore;
    impl PartialBackend for NoStore {
        fn update_highlight(
            &self,
            _: &LibraryId,
            _: BookId,
            _: &str,
            _: &HighlightChange,
        ) -> ApiResult<()> {
            panic!("an old text goes over a newer one");
        }
    }
    first.run(&NoStore).unwrap();
}
