use super::*;
use ryn_api::health::{FixField, NameSpelling};

fn rename(book: u64, before: &str, after: &str) -> FixChange {
    FixChange {
        book: BookId(book),
        title: format!("Book {book}"),
        field: FixField::Authors,
        before: before.into(),
        after: after.into(),
        authors: vec![after.into()],
        series: None,
    }
}

fn spellings() -> Vec<NameSpelling> {
    vec![
        NameSpelling {
            name: "Fyodor Dostoyevsky".into(),
            books: 3,
        },
        NameSpelling {
            name: "Fyodor Dostoevsky".into(),
            books: 2,
        },
    ]
}

#[test]
fn save_never_applies_the_preview_of_another_spelling() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("books".into()));

    let first = FixRequest::OneName {
        book: BookId(1),
        keep: None,
    };
    state.health.open_fix(first.clone());
    let to_most = FixPreview {
        changes: vec![
            rename(4, "Fyodor Dostoevsky", "Fyodor Dostoyevsky"),
            rename(5, "Fyodor Dostoevsky", "Fyodor Dostoyevsky"),
        ],
        spellings: spellings(),
        keep: Some("Fyodor Dostoyevsky".into()),
    };
    let Some(asked) = state.fix_preview_request() else {
        panic!("the fix shows");
    };
    assert_eq!(asked.request, first);
    assert!(state.apply_fix_preview(&asked, to_most));
    assert!(state.health.toggle_fix_change(0));

    assert!(state.health.choose_spelling("Fyodor Dostoevsky".into()));
    assert_eq!(
        state.apply_fix_request(),
        None,
        "Save sends the changes to the spelling that the user left"
    );

    let to_chosen = FixPreview {
        changes: vec![
            rename(1, "Fyodor Dostoyevsky", "Fyodor Dostoevsky"),
            rename(2, "Fyodor Dostoyevsky", "Fyodor Dostoevsky"),
        ],
        spellings: spellings(),
        keep: Some("Fyodor Dostoevsky".into()),
    };
    let asked = state.fix_preview_request().expect("the fix shows");
    assert_eq!(
        asked.request,
        FixRequest::OneName {
            book: BookId(1),
            keep: Some("Fyodor Dostoevsky".into()),
        }
    );
    assert!(state.apply_fix_preview(&asked, to_chosen.clone()));
    let save = state.apply_fix_request().expect("Save sends the preview");
    assert_eq!(save.changes, to_chosen.changes);
}
