//! A name of a synced record never passed the clean text rule of "Add books", so the projection
//! cleans it.
//! The text of a book and of the user keeps its characters: Arabic and Hebrew need the controls of
//! the direction. The keys and the IDs keep their bytes, because other records and the files name
//! them.

use std::borrow::Cow;

use ryn_api::SeriesRef;
use ryn_api::conversion::ConversionNote;
use ryn_parse::clean::{clean_value, is_clean};

use crate::event::Event;

/// The most characters of a name in the cache. Not below `MAX_SHELF_NAME` (4,096 bytes), so a name
/// that the app takes is never cut.
pub const MAX_NAME_CHARS: usize = 4_096;

const CUT: char = '…';

fn plain(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_NAME_CHARS && text.trim() == text && is_clean(text)
}

pub fn name(text: &str) -> Option<String> {
    if plain(text) {
        return Some(text.to_owned());
    }
    // The rule removes characters, so it reads more than it keeps. The limit keeps the work of a
    // huge name small.
    let head: String = text.chars().take(MAX_NAME_CHARS * 4).collect();
    let clean = clean_value(&head)?;
    if clean.chars().count() <= MAX_NAME_CHARS {
        return Some(clean);
    }
    let mut cut: String = clean.chars().take(MAX_NAME_CHARS - 1).collect();
    cut.truncate(cut.trim_end().len());
    cut.push(CUT);
    Some(cut)
}

fn names(list: &[String]) -> Vec<String> {
    list.iter().filter_map(|n| name(n)).collect()
}

fn all_plain(list: &[String]) -> bool {
    list.iter().all(|n| plain(n))
}

fn plain_option(value: &Option<String>) -> bool {
    value.as_deref().is_none_or(plain)
}

fn name_option(value: &Option<String>) -> Option<String> {
    value.as_deref().and_then(name)
}

fn changed<'a>(event: Event) -> Option<Cow<'a, Event>> {
    Some(Cow::Owned(event))
}

pub(super) fn shown(event: &Event) -> Option<Cow<'_, Event>> {
    let same = Some(Cow::Borrowed(event));
    match event {
        Event::BookAdded {
            book,
            title,
            authors,
            added_at,
        } => {
            if plain(title) && all_plain(authors) {
                return same;
            }
            changed(Event::BookAdded {
                book: *book,
                title: name(title).unwrap_or_default(),
                authors: names(authors),
                added_at: *added_at,
            })
        }
        Event::TitleSet { book, title } => {
            if plain(title) {
                return same;
            }
            changed(Event::TitleSet {
                book: *book,
                title: name(title).unwrap_or_default(),
            })
        }
        Event::AuthorsSet { book, authors } => {
            if all_plain(authors) {
                return same;
            }
            changed(Event::AuthorsSet {
                book: *book,
                authors: names(authors),
            })
        }
        Event::SeriesSet { book, series } => {
            if series.as_ref().is_none_or(|s| plain(&s.name)) {
                return same;
            }
            changed(Event::SeriesSet {
                book: *book,
                series: series.as_ref().and_then(|s| {
                    name(&s.name).map(|name| SeriesRef {
                        name,
                        index: s.index,
                    })
                }),
            })
        }
        Event::LanguagesSet { book, languages } => {
            if all_plain(languages) {
                return same;
            }
            changed(Event::LanguagesSet {
                book: *book,
                languages: names(languages),
            })
        }
        Event::IdentifierSet {
            book,
            scheme,
            value,
        } => {
            if plain(scheme) && plain_option(value) {
                return same;
            }
            changed(Event::IdentifierSet {
                book: *book,
                scheme: name(scheme)?,
                value: name_option(value),
            })
        }
        Event::PublisherSet { book, publisher } => {
            if plain_option(publisher) {
                return same;
            }
            changed(Event::PublisherSet {
                book: *book,
                publisher: name_option(publisher),
            })
        }
        Event::PubdateSet { book, pubdate } => {
            if plain_option(pubdate) {
                return same;
            }
            changed(Event::PubdateSet {
                book: *book,
                pubdate: name_option(pubdate),
            })
        }
        Event::GenresSet { book, genres } => {
            if all_plain(genres) {
                return same;
            }
            changed(Event::GenresSet {
                book: *book,
                genres: names(genres),
            })
        }
        Event::TagsSet { book, tags } => {
            if all_plain(tags) {
                return same;
            }
            changed(Event::TagsSet {
                book: *book,
                tags: names(tags),
            })
        }
        Event::FormatAdded {
            book,
            format,
            blob,
            size,
            original_name,
        } => {
            if plain_option(original_name) {
                return same;
            }
            changed(Event::FormatAdded {
                book: *book,
                format: *format,
                blob: blob.clone(),
                size: *size,
                original_name: name_option(original_name),
            })
        }
        Event::ShelfAdded { book, shelf } => {
            if plain(shelf) {
                return same;
            }
            changed(Event::ShelfAdded {
                book: *book,
                shelf: name(shelf)?,
            })
        }
        Event::ShelfRemoved { book, shelf } => {
            if plain(shelf) {
                return same;
            }
            changed(Event::ShelfRemoved {
                book: *book,
                shelf: name(shelf)?,
            })
        }
        Event::ServiceReviewUpdated {
            book,
            service,
            updated,
        } => {
            if plain(service) {
                return same;
            }
            changed(Event::ServiceReviewUpdated {
                book: *book,
                service: name(service)?,
                updated: *updated,
            })
        }
        Event::ServiceSynced { book, service, at } => {
            if plain(service) {
                return same;
            }
            changed(Event::ServiceSynced {
                book: *book,
                service: name(service)?,
                at: *at,
            })
        }
        Event::ServiceBaseSet {
            service,
            account,
            remote_id,
            shelves,
            ..
        } => {
            if plain(service)
                && plain_option(account)
                && plain_option(remote_id)
                && shelves.iter().all(|s| plain(s))
            {
                return same;
            }
            let mut event = event.clone();
            if let Event::ServiceBaseSet {
                service,
                account,
                remote_id,
                shelves,
                ..
            } = &mut event
            {
                *service = name(service)?;
                *account = name_option(account);
                *remote_id = name_option(remote_id);
                *shelves = names(shelves);
            }
            changed(event)
        }
        Event::ServiceProgressSent {
            service,
            account,
            remote_id,
            ..
        } => {
            if plain(service) && plain_option(account) && plain_option(remote_id) {
                return same;
            }
            let mut event = event.clone();
            if let Event::ServiceProgressSent {
                service,
                account,
                remote_id,
                ..
            } = &mut event
            {
                *service = name(service)?;
                *account = name_option(account);
                *remote_id = name_option(remote_id);
            }
            changed(event)
        }
        Event::ConversionAdded { notes, .. } => {
            if notes.is_empty() {
                return same;
            }
            let mut event = event.clone();
            if let Event::ConversionAdded { notes, .. } = &mut event {
                for document in notes.iter_mut().filter_map(ConversionNote::document_mut) {
                    *document = name(document).unwrap_or_default();
                }
            }
            changed(event)
        }
        Event::MetadataFetched { book, sources, at } => {
            if all_plain(sources) {
                return same;
            }
            changed(Event::MetadataFetched {
                book: *book,
                sources: names(sources),
                at: *at,
            })
        }
        Event::VoiceDetected {
            book,
            voice,
            source,
            rules,
        } => {
            if plain_option(voice) {
                return same;
            }
            changed(Event::VoiceDetected {
                book: *book,
                voice: name_option(voice),
                source: *source,
                rules: *rules,
            })
        }
        Event::VoiceChosen { book, voice } => {
            if plain_option(voice) {
                return same;
            }
            changed(Event::VoiceChosen {
                book: *book,
                voice: name_option(voice),
            })
        }
        Event::AnnotationSet {
            chapter_title,
            source,
            ..
        } => {
            if plain_option(chapter_title) && plain(source) {
                return same;
            }
            let mut event = event.clone();
            if let Event::AnnotationSet {
                chapter_title,
                source,
                ..
            } = &mut event
            {
                *chapter_title = name_option(chapter_title);
                *source = name(source).unwrap_or_default();
            }
            changed(event)
        }
        Event::BookmarkSet { title, .. } => {
            if plain_option(title) {
                return same;
            }
            let mut event = event.clone();
            if let Event::BookmarkSet { title, .. } = &mut event {
                *title = name_option(title);
            }
            changed(event)
        }
        Event::SmartShelfSet {
            id,
            name: shelf,
            rules,
        } => {
            if plain(shelf) {
                return same;
            }
            changed(Event::SmartShelfSet {
                id: id.clone(),
                name: name(shelf).unwrap_or_default(),
                rules: rules.clone(),
            })
        }
        Event::DeviceRegistered {
            key,
            model,
            volume,
            first_seen,
        } => {
            if plain_option(model) && plain(volume) {
                return same;
            }
            changed(Event::DeviceRegistered {
                key: key.clone(),
                model: name_option(model),
                volume: name(volume).unwrap_or_default(),
                first_seen: *first_seen,
            })
        }
        Event::DeviceRenamed { key, name: new } => {
            if plain_option(new) {
                return same;
            }
            changed(Event::DeviceRenamed {
                key: key.clone(),
                name: name_option(new),
            })
        }
        Event::WordSaved {
            term,
            library,
            book,
            saved_at,
        } => {
            if plain(term) {
                return same;
            }
            changed(Event::WordSaved {
                term: name(term)?,
                library: library.clone(),
                book: *book,
                saved_at: *saved_at,
            })
        }
        Event::WordRemoved { term } => {
            if plain(term) {
                return same;
            }
            changed(Event::WordRemoved { term: name(term)? })
        }
        _ => same,
    }
}
