//! EPUB merge and split (`docs/conversion/epub-merge-split.md`). A merge adds a new book whose
//! original is one EPUB 3 made from the EPUBs of the merged books; a split adds a new
//! book for each part. The records of the new books, and the removal of the source books
//! if the user asks for it, go in one write. The reading data of the source books stays
//! with them: the new books start without highlights, progress, or reads.

use ryn_text::text;
use std::path::Path;

use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, Format, LibraryId, MergeReport, MergeRequest,
    SeriesRef, SplitEntry, SplitOutline, SplitReport, SplitRequest, Timestamp,
};
use ryn_convert::omnibus::{self, MergeBook, MergeOptions, NewBook, SplitOptions};
use ryn_store::{BlobRef, BlobStore, Event};

use ryn_host::store::store_error;
use ryn_host::{blobs, voice};

use crate::OmnibusHost;

/// The EPUB of a book that merge and split read: the converted EPUB 3 of its file group,
/// else its EPUB original.
fn epub_of(detail: &BookDetail) -> ApiResult<std::path::PathBuf> {
    if detail.comic.is_some() {
        return Err(ApiError::invalid(text!(
            "core-omnibus-comic",
            title = detail.row.title.as_str()
        )));
    }
    detail
        .reading_epub()
        .map(|f| f.path.clone())
        .ok_or_else(|| {
            ApiError::invalid(text!(
                "core-omnibus-no-epub",
                title = detail.row.title.as_str()
            ))
        })
}

/// The bytes of the EPUB blob at `path`. A blob that is a link, a pipe, or a device is
/// not read (`ryn_host::blobs`).
fn read(path: &Path) -> ApiResult<Vec<u8>> {
    blobs::read(path)
}

/// A merge and a split read the reading EPUB of each book.
fn convert_error(error: ryn_convert::ConvertError) -> ApiError {
    ApiError::invalid(ryn_host::convert::epub_error_message(&error))
}

fn new_uid() -> String {
    format!("urn:uuid:{}", uuid::Uuid::new_v4())
}

/// The metadata of a new book that the store keeps.
struct Made {
    epub: Vec<u8>,
    title: String,
    authors: Vec<String>,
    series: Option<SeriesRef>,
    cover: Option<Vec<u8>>,
}

/// A made book whose EPUB 3 and cover are blobs, and whose metadata, voice, and word
/// count are read from the EPUB 3. [`stored`] makes it without the library lock.
struct Stored {
    epub: BlobRef,
    size: u64,
    title: String,
    authors: Vec<String>,
    series: Option<SeriesRef>,
    languages: Vec<String>,
    cover: Option<BlobRef>,
    /// The record `voice_detected`, made for a placeholder book: [`add_events`] gives it
    /// the new book ID.
    voice: Event,
    words: u64,
}

/// Stores the EPUB 3 and the cover of a made book as blobs (step 1 of the write order),
/// and reads the metadata, the voice, and the word count from the EPUB 3. This runs
/// without the library lock: the blob is tens of megabytes, and the reads parse it. If the
/// write then fails, the blobs stay and no record names them (`docs/storage.md`, "Write
/// order").
fn stored(blobs: &BlobStore, made: Made) -> ApiResult<Stored> {
    let epub = blobs
        .put_bytes(&made.epub, Format::Epub.extension())
        .map_err(store_error)?;
    let path = blobs.path(&epub);
    let metadata = ryn_formats::read_metadata(&path, Format::Epub).unwrap_or_default();
    let mut authors: Vec<String> = made
        .authors
        .iter()
        .map(|a| a.trim().to_owned())
        .filter(|a| !a.is_empty())
        .collect();
    if authors.is_empty() {
        // The stored name of a book without an author, which the store compares
        // (`ryn_store::author_sort`). Not UI text: a value of the library.
        authors.push("Unknown".to_owned());
    }
    let mut languages: Vec<String> = metadata
        .languages
        .iter()
        .map(|l| ryn_api::language_code::three_letter(l))
        .filter(|l| !l.is_empty() && l != "und")
        .collect();
    languages.dedup();
    let cover = match made.cover.as_deref() {
        Some(cover) => match ryn_formats::image_extension(cover) {
            Some(extension) => Some(blobs.put_bytes(cover, extension).map_err(store_error)?),
            None => None,
        },
        None => None,
    };
    let text = ryn_formats::extract_text(&path, Format::Epub).unwrap_or_default();
    let voice = voice::voice_event(
        BookId(0),
        languages.first().map(String::as_str),
        None,
        &metadata,
        &text,
    );
    Ok(Stored {
        epub,
        size: made.epub.len() as u64,
        title: made.title.trim().to_owned(),
        authors,
        series: made.series,
        languages,
        cover,
        voice,
        words: ryn_formats::count_words(&text),
    })
}

/// The records that add a stored book: the book, its EPUB 3 as its original, its series,
/// its languages, its cover, its word count and page count, and its voice. `book` is a
/// new book ID: the cache gives the next one only after the write. `added_at` is the time
/// of the store.
fn add_events(book: BookId, stored: Stored, added_at: Timestamp) -> Vec<Event> {
    let title = stored.title;
    let mut events = vec![
        Event::BookAdded {
            book,
            // Not UI text: the stored title of a book without a title, a value of the library.
            title: if title.is_empty() {
                "Untitled"
            } else {
                title.as_str()
            }
            .to_owned(),
            authors: stored.authors,
            added_at,
        },
        Event::FormatAdded {
            book,
            format: Format::Epub,
            blob: stored.epub,
            size: stored.size,
            original_name: Some(format!("{title}.epub")),
        },
    ];
    if stored.series.is_some() {
        events.push(Event::SeriesSet {
            book,
            series: stored.series,
        });
    }
    if !stored.languages.is_empty() {
        events.push(Event::LanguagesSet {
            book,
            languages: stored.languages,
        });
    }
    if let Some(cover) = stored.cover {
        // The cover that the new EPUB marks, as for an added book: not chosen.
        events.push(Event::CoverSet {
            book,
            cover: Some(cover),
            origin: Some(ryn_api::CoverOrigin::BookFile),
        });
    }
    events.push(match stored.voice {
        Event::VoiceDetected {
            voice,
            source,
            rules,
            ..
        } => Event::VoiceDetected {
            book,
            voice,
            source,
            rules,
        },
        other => other,
    });
    if stored.words > 0 {
        events.push(Event::WordCountSet {
            book,
            words: Some(stored.words),
        });
        events.push(Event::PageCountSet {
            book,
            pages: Some(ryn_formats::estimate_pages(stored.words)),
        });
    }
    events
}

/// The bytes of the cover blob of `detail`: `None` only if the book has no cover. The store
/// gives no path for a blob that is a link, a pipe, or a device. A cover that does not read
/// is an error, as for the EPUB: a merge without it can remove the only book that holds it.
fn cover_bytes(detail: &BookDetail) -> ApiResult<Option<Vec<u8>>> {
    let path = detail.row.cover_path.as_deref();
    path.map(blobs::read).transpose()
}

impl dyn OmnibusHost + '_ {
    pub fn merge_books_now(
        &self,
        library: &LibraryId,
        request: &MergeRequest,
    ) -> ApiResult<MergeReport> {
        let mut seen = std::collections::HashSet::new();
        let ids: Vec<BookId> = request
            .books
            .iter()
            .copied()
            .filter(|b| seen.insert(*b))
            .collect();
        if ids.len() < 2 {
            return Err(ApiError::invalid(text!("core-omnibus-two-books")));
        }
        let details = self.with_store(library, |store| {
            ids.iter()
                .map(|&book| self.detail(store, book))
                .collect::<ApiResult<Vec<_>>>()
        })?;
        // The EPUBs are read and merged without the lock of the library.
        let mut sources = Vec::with_capacity(details.len());
        for detail in &details {
            sources.push(MergeBook {
                epub: read(&epub_of(detail)?)?,
                title: detail.row.title.clone(),
                // Only a cover page shows the cover of a book: a merge without cover pages
                // does not hold the stored cover of each book (`docs/security.md`).
                cover: if request.cover_pages {
                    cover_bytes(detail)?
                } else {
                    None
                },
            });
        }
        let cover = request
            .cover
            .and_then(|c| details.iter().find(|d| d.row.id == c))
            .map(cover_bytes)
            .transpose()?
            .flatten();
        let epub = omnibus::merge(
            &sources,
            &MergeOptions {
                book: NewBook {
                    title: request.title.clone(),
                    authors: request.authors.clone(),
                    series: request.series.as_ref().map(|s| (s.name.clone(), s.index)),
                    uid: new_uid(),
                },
                cover: cover.clone(),
                cover_pages: request.cover_pages,
            },
        )
        .map_err(convert_error)?;
        let made = Made {
            epub,
            title: request.title.clone(),
            authors: request.authors.clone(),
            series: request.series.clone().filter(|s| !s.name.trim().is_empty()),
            cover,
        };
        // The new EPUB is stored and read without the lock of the library too.
        let blobs = self.with_store(library, |store| Ok(store.blobs().clone()))?;
        let made = stored(&blobs, made)?;
        let book = self.with_store(library, |store| {
            let book = store.next_book_id().map_err(store_error)?;
            let mut events = add_events(book, made, store.now());
            if request.remove_books {
                for &source in &ids {
                    ryn_host::store::reading_state(store, source)?;
                    events.push(Event::BookRemoved { book: source });
                }
            }
            ryn_host::store::append(store, events)?;
            Ok(book)
        })?;
        Ok(MergeReport { book })
    }

    pub fn split_outline_now(&self, library: &LibraryId, book: BookId) -> ApiResult<SplitOutline> {
        let detail = self.book(library, book)?;
        let outline = omnibus::outline(&read(&epub_of(&detail)?)?).map_err(convert_error)?;
        Ok(SplitOutline {
            entries: outline
                .entries
                .into_iter()
                .map(|e| SplitEntry {
                    label: e.label,
                    depth: e.depth,
                    words_before: e.words_before,
                    splittable: e.splittable,
                    front_page: e.front_page,
                })
                .collect(),
            words: outline.words,
            words_per_page: ryn_formats::WORDS_PER_PAGE,
        })
    }

    pub fn split_book_now(
        &self,
        library: &LibraryId,
        request: &SplitRequest,
    ) -> ApiResult<SplitReport> {
        if request.parts.is_empty() {
            return Err(ApiError::invalid(text!("core-omnibus-check-entry")));
        }
        let detail = self.book(library, request.book)?;
        let epub = read(&epub_of(&detail)?)?;
        let authors = detail.row.authors.clone();
        let parts = omnibus::split(
            &epub,
            &SplitOptions {
                parts: request
                    .parts
                    .iter()
                    .map(|p| omnibus::SplitPart {
                        entry: p.entry as usize,
                        book: NewBook {
                            title: p.title.clone(),
                            authors: authors.clone(),
                            series: None,
                            uid: new_uid(),
                        },
                    })
                    .collect(),
            },
        )
        .map_err(convert_error)?;
        // The parts are stored and read without the lock of the library too.
        let blobs = self.with_store(library, |store| Ok(store.blobs().clone()))?;
        let mut made = Vec::with_capacity(parts.len());
        for (part, epub) in request.parts.iter().zip(parts) {
            made.push(stored(
                &blobs,
                Made {
                    epub,
                    title: part.title.clone(),
                    authors: authors.clone(),
                    series: None,
                    cover: None,
                },
            )?);
        }
        let books = self.with_store(library, |store| {
            let first = store.next_book_id().map_err(store_error)?;
            let mut books = Vec::with_capacity(made.len());
            let mut events = Vec::new();
            for (k, part) in made.into_iter().enumerate() {
                let book = BookId(first.0 + k as u64);
                books.push(book);
                events.extend(add_events(book, part, store.now()));
            }
            if request.remove_book {
                ryn_host::store::reading_state(store, request.book)?;
                events.push(Event::BookRemoved { book: request.book });
            }
            ryn_host::store::append(store, events)?;
            Ok(books)
        })?;
        Ok(SplitReport { books })
    }
}

#[cfg(all(test, unix))]
#[path = "omnibus_blob_links_and_pipes_tests.rs"]
mod blob_links_and_pipes_tests;
