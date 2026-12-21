use super::*;

#[test]
fn replace_with_changes_the_books_unless_it_holds_their_names() {
    let same = Shared::Same(vec!["Fiction".to_owned()]);
    assert!(!same.replaced_by(&["Fiction".to_owned()]));
    assert!(same.replaced_by(&[]));
    // An empty list over mixed values keeps them.
    let mixed = Shared::<Vec<String>>::Mixed;
    assert!(!mixed.replaced_by(&[]));
    assert!(mixed.replaced_by(&["Fiction".to_owned()]));
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn add_keeps_the_names_of_the_book_and_adds_the_missing_ones() {
    let change = NamesChange::Add(names(&["To sort", "book club"]));
    assert_eq!(
        change.apply(&names(&["Book club", "Victorian"])),
        names(&["Book club", "Victorian", "To sort"])
    );
}

#[test]
fn remove_takes_out_a_name_in_any_case() {
    let change = NamesChange::Remove(names(&["romance"]));
    assert_eq!(
        change.apply(&names(&["Classics", "Romance"])),
        names(&["Classics"])
    );
    assert_eq!(change.apply(&names(&["Classics"])), names(&["Classics"]));
}

#[test]
fn replace_gives_every_book_the_same_list() {
    let change = NamesChange::Replace(names(&["Jane Austen"]));
    assert_eq!(change.apply(&names(&["Anon"])), names(&["Jane Austen"]));
}

#[test]
fn an_add_or_a_remove_of_nothing_is_no_change() {
    assert!(NamesChange::Add(vec![" ".into()]).is_noop());
    assert!(!NamesChange::Replace(Vec::new()).is_noop());
    let edit = BooksEdit {
        tags: Some(NamesChange::Add(Vec::new())),
        ..BooksEdit::default()
    };
    assert!(edit.is_empty());
}

/// Each removal of an edit of many books goes over the wire as JSON, where `null` must
/// read again as `Some(None)`.
#[test]
fn every_removal_of_an_edit_of_many_books_survives_json() {
    let edit = BooksEdit {
        series: Some(None),
        publisher: Some(None),
        pubdate: Some(None),
        language: Some(None),
        section: Some(None),
        ..BooksEdit::default()
    };
    let text = serde_json::to_string(&edit).unwrap();
    let back: BooksEdit = serde_json::from_str(&text).unwrap();
    assert_eq!(back, edit, "{text}");

    let text = serde_json::to_string(&BooksEdit::default()).unwrap();
    let back: BooksEdit = serde_json::from_str(&text).unwrap();
    assert_eq!(back, BooksEdit::default(), "{text}");
}
