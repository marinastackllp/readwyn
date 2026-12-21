use super::*;

#[test]
fn a_book_is_spoken_with_its_author_status_and_place() {
    let authors = vec!["George Eliot".to_owned()];
    assert_eq!(
        book_spoken(
            "Middlemarch",
            &authors,
            Some(ReadingStatus::CurrentlyReading),
            Some(34.2)
        ),
        "Middlemarch, by George Eliot, Reading, 34 %"
    );
    assert_eq!(book_spoken("Untitled", &[], None, None), "Untitled");
    assert_eq!(
        book_spoken("Done", &authors, Some(ReadingStatus::Read), Some(100.0)),
        "Done, by George Eliot, Read"
    );
}

#[test]
fn a_rating_is_spoken_in_stars() {
    assert_eq!(rating_words(None), "No rating");
    assert_eq!(rating_words(Some(0)), "No rating");
    assert_eq!(rating_words(Some(16)), "4 of 5 stars");
    assert_eq!(rating_words(Some(14)), "3.5 of 5 stars");
    assert_eq!(rating_words(Some(15)), "3.75 of 5 stars");
}
