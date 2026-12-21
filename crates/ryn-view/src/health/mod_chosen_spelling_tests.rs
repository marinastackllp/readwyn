//! "Save" of "Use one name" right after a click on another spelling sends only the
//! changes to the chosen spelling.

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

    // "Use one name" of a finding opens with the spelling of the most books.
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

    // The user clicks the other spelling: the front end asks for its preview
    // (`LibraryWindow::choose_spelling` → `load_fix_preview`) and presses "Save" before
    // the reply comes (`LibraryWindow::apply_fix`).
    assert!(state.health.choose_spelling("Fyodor Dostoevsky".into()));
    let save = state.apply_fix_request();

    let wrong: Vec<&FixChange> = save
        .iter()
        .flat_map(|request| &request.changes)
        .filter(|change| change.after != "Fyodor Dostoevsky")
        .collect();
    assert!(
        wrong.is_empty(),
        "bug: after the user chose \"Fyodor Dostoevsky\", Save sends the changes of the \
         preview of the spelling that the user left: {wrong:?}"
    );
}
