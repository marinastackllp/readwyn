//! The names of a record in the form that the cache keeps and the app shows
//! (`docs/security.md`, "Clean text"). A record of the log can come from another device
//! through a synced folder, so it never passed the clean text rule of "Add books". The
//! projection applies the rule to each name of a record before it stores the name: a
//! title, an author, a series, a publisher, a tag, a genre, a language, an identifier, a
//! shelf, the original name of a file, the title of a chapter or a bookmark, the name of a
//! smart shelf, a device, a reading service, and a term of My Words. The record in the log
//! keeps its bytes.
//!
//! The text of a book (a description, the text of a highlight) and a text of the user (a
//! note, a review) keep their characters: a book in Arabic or Hebrew needs its controls of
//! the direction. The keys and the IDs of the app (a device key, a device path, an extra
//! key, a voice) keep their bytes, because other records and the files name them.
//!
//! A name of more than [`MAX_NAME_CHARS`] characters is cut, and it ends in "…", so the
//! sort key, the search text, and every screen stay small.

use std::borrow::Cow;

use ryn_api::SeriesRef;
use ryn_parse::clean::{clean_value, is_clean};

use crate::event::Event;

/// The most characters of a name that the cache keeps (`docs/security.md`, "Local
/// storage"). The longest real titles have some hundred characters. It is not below
/// `MAX_SHELF_NAME` (4,096 bytes), so a name that the app takes is never cut.
pub const MAX_NAME_CHARS: usize = 4_096;

/// The character at the end of a name that the cache cut.
const CUT: char = '…';

/// True if `text` is a name in its shown form: clean, without white space at its ends,
/// not empty, and short. Most names are, and the projection then keeps the record as it is.
fn plain(text: &str) -> bool {
    // A name of at most `MAX_NAME_CHARS` bytes has at most as many characters.
    !text.is_empty() && text.len() <= MAX_NAME_CHARS && text.trim() == text && is_clean(text)
}

/// `text` in its shown form, or `None` if nothing is left of it.
fn name(text: &str) -> Option<String> {
    if plain(text) {
        return Some(text.to_owned());
    }
    // The rule removes characters, so it reads a few more than it keeps. The limit on the
    // input keeps the work of a huge name small.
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

/// The shown form of a list of names: a name of which nothing is left goes.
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

/// A record that the projection changed.
fn changed<'a>(event: Event) -> Option<Cow<'a, Event>> {
    Some(Cow::Owned(event))
}

/// The record `event` as the cache applies it: each name in its shown form. `None` if
/// the record names nothing that is left (a shelf, an identifier scheme, or a term of only
/// removed characters): the record then changes nothing.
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
        Event::AnnotationSet { chapter_title, .. } => {
            if plain_option(chapter_title) {
                return same;
            }
            let mut event = event.clone();
            if let Event::AnnotationSet { chapter_title, .. } = &mut event {
                *chapter_title = name_option(chapter_title);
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
