//! File groups: each book in an older format (PalmDOC, MOBI, AZW3, combo files, OEB 1.x,
//! EPUB 2) or in PDF gets a converted EPUB 3 next to its original file. The reader opens
//! the converted EPUB 3, and "Send to device" sends it. See `docs/storage.md`.

use std::path::Path;

use ryn_api::conversion::{ConversionFailure, ConversionNote};
use ryn_api::{ApiResult, BookId, ConversionReport, Format, LibraryId};
use ryn_formats::{EmbeddedMetadata, FormatError};
use ryn_store::{BlobRef, BlobStore, Event, Store};

use ryn_host::store::{lock_store, store_error};

use crate::AddHost;

pub(crate) use ryn_host::convert::{Outcome, convert_stored};

/// The number of "needs no conversion" records that go to the log in one append.
const NOT_NEEDED_BATCH: usize = 256;

/// What the voice detection reads of the converted EPUB 3 at `path`: its metadata and its
/// text. A read that the disk failed stops the conversion with the message of the fault,
/// so that no book keeps a voice from a text that did not read. A file that does not parse
/// gives no metadata or no text, as `speech::detect` of `ryn-core` reads it.
fn converted_text(path: &Path) -> ApiResult<(EmbeddedMetadata, String)> {
    let fault = |error: FormatError| match error {
        FormatError::Io(e) => Err(ryn_host::config::io_error(path, e)),
        _ => Ok(()),
    };
    let metadata = match ryn_formats::read_metadata(path, Format::Epub) {
        Ok(metadata) => metadata,
        Err(error) => {
            fault(error)?;
            EmbeddedMetadata::default()
        }
    };
    let text = match ryn_formats::extract_text(path, Format::Epub) {
        Ok(text) => text,
        Err(error) => {
            fault(error)?;
            String::new()
        }
    };
    Ok((metadata, text))
}

/// The record of the automatic voice of `book` from the metadata and the text of its
/// converted EPUB 3, with the stored language and ISBN of the book, as
/// `speech::detect` of `ryn-core` makes it from the file that the reader reads.
fn voice_record(
    host: &dyn AddHost,
    store: &Store,
    book: BookId,
    metadata: &EmbeddedMetadata,
    text: &str,
) -> ApiResult<Event> {
    let detail = host.detail(store, book)?;
    let language = detail.row.languages.first().map(String::as_str);
    Ok(ryn_host::voice::voice_event(
        book,
        language,
        detail.identifiers.get("isbn"),
        metadata,
        text,
    ))
}

/// An outcome whose converted EPUB 3 is a blob (step 1 of the write order).
pub(crate) enum Stored {
    /// The original needs no conversion.
    NotNeeded,
    /// The blob of the converted EPUB 3, its size in bytes, and the notes of the converter.
    Converted {
        blob: BlobRef,
        size: u64,
        notes: Vec<ConversionNote>,
    },
    /// A file that does not convert ([`Outcome::Failed`] or [`Outcome::Damaged`]), and the
    /// reason.
    Failed(ConversionFailure),
}

impl Stored {
    /// Stores the converted EPUB 3 of `outcome` as a blob. A caller runs this without the
    /// library lock: the EPUB 3 can be tens of megabytes. If the caller then finds that
    /// the file needs no record any more (another caller converted it), the blob stays and
    /// no record names it (`docs/storage.md`, "Write order").
    pub(crate) fn of(blobs: &BlobStore, outcome: Outcome) -> ApiResult<Stored> {
        Ok(match outcome {
            Outcome::NotNeeded => Stored::NotNeeded,
            Outcome::Converted { epub, notes } => Stored::Converted {
                blob: blobs.put_bytes(&epub, "epub").map_err(store_error)?,
                size: epub.len() as u64,
                notes,
            },
            Outcome::Failed(reason) | Outcome::Damaged(reason) => Stored::Failed(reason),
        })
    }
}

/// The records of a stored outcome of the conversion of the original `source` of `book`.
pub(crate) fn events(book: BookId, source: &BlobRef, stored: Stored) -> Vec<Event> {
    match stored {
        Stored::NotNeeded => vec![Event::ConversionNotNeeded {
            book,
            source: source.clone(),
            converter: ryn_convert::CONVERTER_VERSION,
        }],
        Stored::Converted { blob, size, notes } => vec![Event::ConversionAdded {
            book,
            source: source.clone(),
            blob,
            size,
            converter: ryn_convert::CONVERTER_VERSION,
            notes,
        }],
        Stored::Failed(reason) => vec![Event::ConversionFailed {
            book,
            source: source.clone(),
            converter: ryn_convert::CONVERTER_VERSION,
            reason,
        }],
    }
}

impl dyn AddHost + '_ {
    /// Converts every original that has no conversion record yet. The library lock is
    /// held only to list the files and to store each result, not during a conversion. An
    /// error that names no cause gets the fault that a probe of the library folder and the
    /// cache folder finds (`fault_probe`).
    pub fn convert_missing(&self, library: &LibraryId) -> ApiResult<ConversionReport> {
        self.convert_each_missing(library)
            .map_err(|error| self.refine_store_error(library, error))
    }

    fn convert_each_missing(&self, library: &LibraryId) -> ApiResult<ConversionReport> {
        let store = self.store(library)?;
        let (todo, blobs) = {
            let store = lock_store(&store)?;
            // Each selection of a library asks again. If nothing changed since the last
            // check, nothing new needs a conversion.
            let version = store.version();
            if self.add_fields().conversion_checked.lock().get(library) == Some(&version) {
                return Ok(ConversionReport::default());
            }
            let todo = store
                .cache()
                .files_to_convert(ryn_convert::CONVERTER_VERSION)
                .map_err(store_error)?
                .into_iter()
                .map(|(book, _format, blob)| {
                    let path = store.blobs().path(&blob);
                    (book, blob, path)
                })
                .collect::<Vec<_>>();
            (todo, store.blobs().clone())
        };
        let mut report = ConversionReport::default();
        // The records that a file needs no conversion are many and small: they go to the
        // log in batches, not one flush each.
        let mut not_needed = Vec::new();
        let total = todo.len();
        for (i, (book, blob, path)) in todo.into_iter().enumerate() {
            // The converted EPUB 3 becomes a blob without the lock.
            let outcome = Stored::of(&blobs, convert_stored(&path)?)?;
            // The voice of a book comes from the text that the reader reads
            // (`speech::detect`). A converted EPUB 3 gives it now, without the lock, and its
            // record goes in the append of the conversion: a stop between two appends would
            // leave a converted book with no voice, and a retry would not give the voice
            // that a conversion without a stop gives.
            let text = match &outcome {
                Stored::Converted { blob, .. } => Some(converted_text(&blobs.path(blob))?),
                Stored::NotNeeded | Stored::Failed(_) => None,
            };
            let mut store = lock_store(&store)?;
            // Another caller may have converted the file meanwhile.
            let still = store
                .cache()
                .needs_conversion(book, &blob, ryn_convert::CONVERTER_VERSION)
                .map_err(store_error)?;
            if still {
                match &outcome {
                    Stored::Converted { .. } => report.converted.push(book),
                    Stored::Failed(reason) => report.failed.push((book, reason.message())),
                    Stored::NotNeeded => {}
                }
                let is_not_needed = matches!(outcome, Stored::NotNeeded);
                let mut events = events(book, &blob, outcome);
                if let Some((metadata, text)) = &text {
                    events.push(voice_record(self, &store, book, metadata, text)?);
                }
                if is_not_needed {
                    not_needed.extend(events);
                } else {
                    store.append(events).map_err(store_error)?;
                }
            }
            if !not_needed.is_empty() && (not_needed.len() >= NOT_NEEDED_BATCH || i + 1 == total) {
                store
                    .append(std::mem::take(&mut not_needed))
                    .map_err(store_error)?;
            }
        }
        let version = lock_store(&store)?.version();
        self.add_fields()
            .conversion_checked
            .lock()
            .insert(library.clone(), version);
        Ok(report)
    }
}

/// A check of the books to convert keeps the version of the library.
#[cfg(test)]
#[path = "conversion_checked_tests.rs"]
mod checked_tests;
