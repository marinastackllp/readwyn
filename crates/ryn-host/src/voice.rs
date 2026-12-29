use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, BookDetail, BookId, Format};
use ryn_formats::{EmbeddedMetadata, FormatError};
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

fn is_english(language: Option<&str>) -> bool {
    language.is_none_or(|l| language_code(l) == "en")
}

/// A read that the disk failed is an error, so that no book keeps a voice from a text that did not
/// read.
pub fn evidence(path: &Path, format: Format) -> ApiResult<(EmbeddedMetadata, String)> {
    let fault = |error: FormatError| match error {
        FormatError::Io(e) => Err(crate::config::io_error(path, e)),
        _ => Ok(()),
    };
    let metadata = match ryn_formats::read_metadata(path, format) {
        Ok(metadata) => metadata,
        Err(error) => {
            fault(error)?;
            EmbeddedMetadata::default()
        }
    };
    let text = match ryn_formats::extract_text(path, format) {
        Ok(text) => text,
        Err(error) => {
            fault(error)?;
            String::new()
        }
    };
    Ok((metadata, text))
}

pub fn detect(detail: &BookDetail, file: Option<(Format, PathBuf)>) -> ApiResult<Event> {
    let language = detail.row.languages.first().map(String::as_str);
    let (metadata, text) = match file {
        Some((format, path)) if is_english(language) => evidence(&path, format)?,
        _ => Default::default(),
    };
    let isbn = detail.identifiers.get("isbn");
    Ok(voice_event(detail.row.id, language, isbn, &metadata, &text))
}

/// Rules 0 are older than all others: the next look at the voice of the book detects it again.
pub fn detect_later(detail: &BookDetail) -> Event {
    Event::VoiceDetected {
        book: detail.row.id,
        voice: detail.voice.automatic.clone(),
        source: detail.voice.source,
        rules: 0,
    }
}

pub fn voice_event(
    book: BookId,
    language: Option<&str>,
    stored_isbn: Option<&String>,
    metadata: &EmbeddedMetadata,
    text: &str,
) -> Event {
    let language = language.or(metadata.languages.first().map(String::as_str));
    let found = is_english(language)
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

#[cfg(test)]
#[path = "voice_tests.rs"]
mod tests;
