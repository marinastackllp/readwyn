use ryn_api::BookId;
use ryn_formats::EmbeddedMetadata;
use ryn_speech::variety::{self, Evidence};
use ryn_store::Event;

pub fn language_code(language: &str) -> String {
    ryn_api::language_code::two_letter_of(language).unwrap_or_else(|| language.to_owned())
}

/// An ISBN-10 becomes only the prefix of its ISBN-13: the check digit does not matter here.
fn isbns<'a>(values: impl IntoIterator<Item = &'a String>) -> Vec<String> {
    let mut found = Vec::new();
    for value in values {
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
