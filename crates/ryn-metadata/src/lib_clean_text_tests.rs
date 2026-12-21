//! What a source answers gets the clean text rule (`docs/security.md`, "Clean text").

use super::*;

#[test]
fn the_genres_and_identifiers_of_an_answer_lose_their_hidden_characters() {
    let answer = FetchedMetadata {
        source: "openlibrary".to_owned(),
        identifiers: [
            ("isbn".to_owned(), "978\u{200b}0306406157".to_owned()),
            ("goodreads".to_owned(), "1001\u{202e}9".to_owned()),
            ("google".to_owned(), "\u{feff}".to_owned()),
        ]
        .into_iter()
        .collect(),
        description: Some("Line one.\nLine two.".to_owned()),
        genres: vec!["Science\u{202e} Fiction".to_owned(), "\u{2060}".to_owned()],
        ..FetchedMetadata::default()
    };
    let clean = answer.cleaned();
    assert_eq!(
        clean.identifiers.get("isbn").map(String::as_str),
        Some("9780306406157")
    );
    assert_eq!(
        clean.identifiers.get("goodreads").map(String::as_str),
        Some("10019")
    );
    assert!(!clean.identifiers.contains_key("google"));
    assert_eq!(clean.genres, ["Science Fiction"]);
    // The description is text of the book: it keeps its lines.
    assert_eq!(clean.description.as_deref(), Some("Line one.\nLine two."));
}
