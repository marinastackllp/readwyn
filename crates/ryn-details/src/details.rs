//! Editing a book's details by hand: the records of an edit, and the covers and
//! metadata that the edit details sheet offers before anything is saved.

use ryn_api::{
    ApiError, ApiResult, BookDetail, BookEdit, BookId, CoverImage, CoverOrigin, EditReport,
    MetadataLookup,
};
use ryn_covers::checked_image;
use ryn_formats::FormatError;
use ryn_host::config;
use ryn_parse::clean::clean_value;
use ryn_store::{BlobRef, BlobStore, Event, Store};
use ryn_text::text;

use crate::store_error;

/// The cover of an edit as a blob: `None` leaves the cover, `Some(None)` removes it,
/// `Some(Some(_))` is the stored image and its origin.
pub(crate) type StoredCover = Option<Option<(BlobRef, CoverOrigin)>>;

/// Checks the cover of an edit and stores it as a blob (step 1 of the write order). The
/// check decodes the image, so a caller runs this without the library lock. If the edit
/// then fails, the blob stays and no record names it.
pub fn store_cover(
    blobs: &BlobStore,
    cover: Option<&Option<CoverImage>>,
) -> ApiResult<StoredCover> {
    let Some(cover) = cover else {
        return Ok(None);
    };
    let Some(image) = cover else {
        return Ok(Some(None));
    };
    let checked = checked_image(&image.bytes)?;
    let blob = blobs
        .put_bytes(&checked.bytes, &checked.extension)
        .map_err(store_error)?;
    Ok(Some(Some((blob, image.origin.clone()))))
}

/// The records of `edit` against the stored `current` details, and the names of the
/// changed fields. A value equal to the stored one gives no record. The cover of the edit
/// is checked and stored here, with the store that the caller holds; a call that holds
/// the library lock only for the records uses [`store_cover`] and
/// [`edit_events_with_cover`].
pub fn edit_events(
    store: &Store,
    book: BookId,
    current: &BookDetail,
    edit: &BookEdit,
) -> ApiResult<(Vec<Event>, EditReport)> {
    let cover = store_cover(store.blobs(), edit.cover.as_ref())?;
    edit_events_with_cover(store.blobs(), book, current, edit, cover)
}

/// The record of the fetch whose values a save of `edit` keeps, for the Details tab: the
/// sources of `edit`, and the source of a fetched cover. `changed` holds the fields that the
/// save changes. `None` if the save keeps no fetched value.
pub fn fetch_event(
    book: BookId,
    edit: &BookEdit,
    changed: &[String],
    at: ryn_api::Timestamp,
) -> Option<Event> {
    if changed.is_empty() {
        return None;
    }
    let mut sources = edit.fetched_from.clone();
    if let Some(Some(cover)) = &edit.cover
        && let CoverOrigin::Fetched(id) = &cover.origin
        && !id.is_empty()
        && !sources.contains(id)
        // Not UI text: the key of a changed field.
        && changed.iter().any(|field| field == "cover")
    {
        sources.push(id.clone());
    }
    (!sources.is_empty()).then_some(Event::MetadataFetched { book, sources, at })
}

/// The records of `edit` as [`edit_events`] gives them, with the cover that
/// [`store_cover`] stored in place of `edit.cover`.
pub fn edit_events_with_cover(
    blobs: &BlobStore,
    book: BookId,
    current: &BookDetail,
    edit: &BookEdit,
    cover: StoredCover,
) -> ApiResult<(Vec<Event>, EditReport)> {
    let row = &current.row;
    let mut events = Vec::new();
    let mut changed = Vec::new();
    let mut push = |event: Event, field: &str| {
        events.push(event);
        changed.push(field.to_owned());
    };
    // Each name of an edit gets the clean text rule (`ryn_parse::clean`): another Mac
    // can send it, and the owner sees it in the library, the catalogue, and on a device.
    if let Some(title) = &edit.title {
        let Some(title) = clean_value(title) else {
            return Err(ApiError::invalid(text!("core-book-needs-title")));
        };
        if title != row.title {
            push(Event::TitleSet { book, title }, "title");
        }
    }
    if let Some(authors) = &edit.authors {
        let mut list: Vec<String> = Vec::new();
        for author in authors {
            if let Some(author) = clean_value(author)
                && !list.contains(&author)
            {
                list.push(author);
            }
        }
        if list.is_empty() {
            // Not UI text: the stored name of a book without an author, which the store compares (ryn_store::author_sort).
            list.push("Unknown".to_owned());
        }
        if list != row.authors {
            push(
                Event::AuthorsSet {
                    book,
                    authors: list,
                },
                "authors",
            );
        }
    }
    if let Some(series) = &edit.series {
        let series = series
            .clone()
            .map(|mut s| {
                s.name = clean_value(&s.name).unwrap_or_default();
                s
            })
            .filter(|s| !s.name.is_empty());
        if series != row.series {
            push(Event::SeriesSet { book, series }, "series");
        }
    }
    if let Some(publisher) = &edit.publisher {
        let publisher = clean_name(publisher.as_deref());
        if publisher != current.publisher {
            push(Event::PublisherSet { book, publisher }, "publisher");
        }
    }
    if let Some(pubdate) = &edit.pubdate {
        let pubdate = match pubdate.as_deref().map(ryn_api::details::parse_pubdate) {
            Some(Ok(date)) => date,
            Some(Err(help)) => return Err(ApiError::invalid(help)),
            None => None,
        };
        if pubdate != current.pubdate {
            push(Event::PubdateSet { book, pubdate }, "published");
        }
    }
    if let Some(language) = &edit.language {
        let languages = match language.as_deref().map(str::trim) {
            Some(code) if !code.is_empty() => {
                let code = ryn_api::language_code::three_letter(code);
                let mut list = vec![code.clone()];
                list.extend(row.languages.iter().filter(|l| **l != code).cloned());
                list
            }
            _ => Vec::new(),
        };
        if languages != row.languages {
            push(Event::LanguagesSet { book, languages }, "language");
        }
    }
    if let Some(voice) = &edit.voice {
        let voice = voice
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            // A voice of the curated list keeps its identity; a system voice is a BCP 47
            // tag.
            .map(|v| match ryn_tts::catalog::voice(v) {
                Some(spec) => spec.id.to_owned(),
                None => ryn_speech::normalize_tag(v),
            });
        if voice != current.voice.chosen {
            push(Event::VoiceChosen { book, voice }, "voice");
        }
    }
    if let Some(section) = edit.section
        && section != current.section.chosen
    {
        push(
            Event::SectionChosen {
                book,
                genre: section.map(|g| g.id().to_owned()),
            },
            "section",
        );
    }
    if let Some(pages) = edit.page_count
        && (pages != current.page_count || current.page_count_estimated)
    {
        push(
            Event::PageCountSet {
                book,
                pages,
                estimated: false,
            },
            "pages",
        );
    }
    if let Some(genres) = &edit.genres {
        let genres = names(genres);
        if genres != current.genres {
            push(Event::GenresSet { book, genres }, "genres");
        }
    }
    if let Some(tags) = &edit.tags {
        let tags = names(tags);
        if tags != current.tags {
            push(Event::TagsSet { book, tags }, "tags");
        }
    }
    if let Some(description) = &edit.description {
        let description = text(description.as_deref());
        if description != current.description {
            push(Event::DescriptionSet { book, description }, "description");
        }
    }
    for (scheme, value) in &edit.identifiers {
        let scheme = scheme.trim().to_lowercase();
        if scheme.is_empty() {
            continue;
        }
        let value = clean_name(value.as_deref()).map(|v| identifier(&scheme, &v));
        if value.as_ref() != current.identifiers.get(&scheme) {
            // Not UI text: the key of a changed field; ryn-view gives its words (book::actions::field_words).
            let field = format!("{scheme} identifier");
            push(
                Event::IdentifierSet {
                    book,
                    scheme,
                    value,
                },
                &field,
            );
        }
    }
    if let Some(cover) = cover {
        let path = cover.as_ref().map(|(blob, _)| blobs.path(blob));
        if path != row.cover_path {
            let (blob, origin) = cover.unzip();
            push(
                Event::CoverSet {
                    book,
                    cover: blob,
                    origin,
                },
                "cover",
            );
        }
    }
    Ok((
        events,
        EditReport {
            changed_fields: changed,
        },
    ))
}

/// Trimmed text, or `None` if nothing is left. The text of a book (a description) keeps
/// its characters.
fn text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

/// A name under the clean text rule, trimmed, or `None` if nothing is left.
fn clean_name(value: Option<&str>) -> Option<String> {
    value.and_then(clean_value)
}

/// Names under the clean text rule, trimmed, without empty ones and without repeats, in
/// their order.
fn names(list: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in list {
        if let Some(name) = clean_value(name)
            && !out.contains(&name)
        {
            out.push(name);
        }
    }
    out
}

/// An identifier as stored: an ISBN keeps its digits and a final `X` only.
fn identifier(scheme: &str, value: &str) -> String {
    if scheme == "isbn" {
        ryn_formats::normalize_isbn(value).unwrap_or_else(|| {
            value
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == 'X' || *c == 'x')
                .map(|c| c.to_ascii_uppercase())
                .collect()
        })
    } else {
        value.to_owned()
    }
}

/// The cover that a book file marks, from the first file that has one.
pub fn book_file_cover(detail: &BookDetail) -> ApiResult<CoverImage> {
    let mut fault = None;
    for file in &detail.files {
        let metadata = match ryn_formats::read_metadata(&file.path, file.format) {
            Ok(metadata) => metadata,
            Err(FormatError::Io(e)) => {
                fault.get_or_insert_with(|| config::io_error(&file.path, e));
                continue;
            }
            Err(_) => continue,
        };
        if let Some(cover) = metadata.cover
            && let Ok(mut image) = checked_image(&cover.bytes)
        {
            image.origin = CoverOrigin::BookFile;
            return Ok(image);
        }
    }
    Err(fault.unwrap_or_else(|| ApiError::not_found(text!("core-file-has-no-cover"))))
}

/// The lookup of the merged metadata of the sources. `name` gives the name of a source
/// by its ID, for the source of each value.
pub fn lookup(merged: ryn_metadata::Merged, name: impl Fn(&str) -> String) -> MetadataLookup {
    let source = merged.field_sources.get("cover").cloned();
    let cover = merged
        .cover
        .and_then(|c| checked_image(&c.bytes).ok())
        .map(|mut image| {
            image.origin = CoverOrigin::Fetched(source.unwrap_or_default());
            image
        });
    let field_sources = merged
        .field_sources
        .iter()
        .filter(|(field, _)| cover.is_some() || field.as_str() != "cover")
        .map(|(field, source)| (field.clone(), name(source)))
        .collect();
    MetadataLookup {
        sources_used: merged.sources_used,
        description: merged.description,
        page_count: merged.page_count,
        genres: merged.genres,
        identifiers: merged.identifiers,
        cover,
        field_sources,
    }
}

#[cfg(test)]
#[path = "details_tests.rs"]
mod tests;
