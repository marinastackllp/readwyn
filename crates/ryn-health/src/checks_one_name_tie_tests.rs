//! "Use one name" chooses the spelling of the most books. In a tie, a spelling in the
//! order of reading ("Jane Austen") comes before a spelling in the sort order ("Austen,
//! Jane"), so the fix does not turn every book to the sort form.

use std::collections::BTreeMap;

use super::*;

fn names(spellings: &[(&str, &[u64])]) -> BTreeMap<String, Vec<BookId>> {
    spellings
        .iter()
        .map(|(name, books)| {
            (
                (*name).to_owned(),
                books.iter().map(|b| BookId(*b)).collect(),
            )
        })
        .collect()
}

#[test]
fn in_a_tie_the_name_in_the_order_of_reading_comes_first() {
    let austen = names(&[("Austen, Jane", &[1]), ("Jane Austen", &[2])]);
    assert_eq!(ranked(&austen)[0].0, "Jane Austen");
    let miller = names(&[("Miller| Madeline", &[1]), ("Madeline Miller", &[2])]);
    assert_eq!(
        ranked(&miller)[0].0,
        "Madeline Miller",
        "the bar of a calibre name is a comma"
    );
}

#[test]
fn the_spelling_of_the_most_books_still_comes_first() {
    let austen = names(&[("Austen, Jane", &[1, 3]), ("Jane Austen", &[2])]);
    assert_eq!(ranked(&austen)[0].0, "Austen, Jane");
}

#[test]
fn a_tie_of_two_names_in_the_same_order_goes_by_name() {
    let tolkien = names(&[("J.R.R. Tolkien", &[1]), ("J. R. R. Tolkien", &[2])]);
    assert_eq!(ranked(&tolkien)[0].0, "J. R. R. Tolkien");
}
