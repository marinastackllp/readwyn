//! The automatic voice of a book: the record `VoiceDetected` from what the file of the book
//! says and its text. The add of a book, its conversion, the merge and the split of EPUB books,
//! and `speech::detect` of `ryn-core` make the record. `ryn_speech::variety` gives the rules
//! of the variety of English (`docs/features.md`, "The English variety").

use ryn_api::BookId;
use ryn_formats::EmbeddedMetadata;
use ryn_speech::variety::{self, Evidence};
use ryn_store::Event;

/// The two-letter code of a language of a book: "ta" for "tam". A code without a
/// two-letter form stays as it is: the system may know it.
pub fn language_code(language: &str) -> String {
    ryn_api::language_code::two_letter_of(language).unwrap_or_else(|| language.to_owned())
}

/// The ISBN-13s of a book: its stored identifier and the identifiers of its file. An
/// ISBN-10 becomes the ISBN-13 prefix that it stands for; the check digit does not
/// matter for a prefix.
fn isbns<'a>(values: impl IntoIterator<Item = &'a String>) -> Vec<String> {
    let mut found = Vec::new();
    for value in values {
        // Stored and embedded ISBNs are already digits; this drops any hyphen left.
        let isbn: String = value
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        let isbn = match isbn.len() {
            10 => format!("978{}", &isbn[..9]),
            13 => isbn,
            _ => continue,
        };
        if !found.contains(&isbn) {
            found.push(isbn);
        }
    }
    found
}

/// The record of the automatic voice of a book from what its file says and its text. A
/// book in a language other than English gets no variety: its language speaks.
pub fn voice_event(
    book: BookId,
    language: Option<&str>,
    stored_isbn: Option<&String>,
    metadata: &EmbeddedMetadata,
    text: &str,
) -> Event {
    let language = language.or(metadata.languages.first().map(String::as_str));
    let english = language.is_none_or(|l| language_code(l) == "en");
    let found = english
        .then(|| {
            let isbns = isbns(
                stored_isbn
                    .into_iter()
                    .chain(metadata.identifiers.get("isbn")),
            );
            variety::detect(&Evidence {
                languages: &metadata.languages,
                isbns: &isbns,
                publisher: metadata.publisher.as_deref(),
                text,
            })
        })
        .flatten();
    Event::VoiceDetected {
        book,
        voice: found.as_ref().map(|v| v.tag.clone()),
        source: found.map(|v| v.source),
        rules: variety::RULES,
    }
}
