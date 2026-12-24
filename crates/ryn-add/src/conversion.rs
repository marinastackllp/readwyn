use ryn_api::conversion::{ConversionFailure, ConversionNote};
use ryn_api::fault::Fault;
use ryn_api::{ApiResult, BookId, ConversionReport, Format, LibraryId};
use ryn_formats::EmbeddedMetadata;
use ryn_store::{BlobRef, BlobStore, Event, Store};

use ryn_host::store::{lock_store, store_error};
use ryn_host::voice::evidence;

use crate::AddHost;

pub(crate) use ryn_host::convert::{Outcome, convert_stored};

const NOT_NEEDED_BATCH: usize = 256;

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

pub(crate) enum Stored {
    NotNeeded,
    Converted {
        blob: BlobRef,
        size: u64,
        notes: Vec<ConversionNote>,
    },
    Failed(ConversionFailure),
}

impl Stored {
    /// Call it without the library lock: the EPUB 3 can be tens of megabytes.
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
    pub fn convert_missing(&self, library: &LibraryId) -> ApiResult<ConversionReport> {
        self.convert_each_missing(library)
            .map_err(|error| self.refine_store_error(library, error))
    }

    fn convert_each_missing(&self, library: &LibraryId) -> ApiResult<ConversionReport> {
        let store = self.store(library)?;
        let (todo, blobs) = {
            let store = lock_store(&store)?;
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
        let mut not_needed = Vec::new();
        let mut unread = None;
        for (book, blob, path) in todo {
            let outcome = match convert_stored(&path) {
                Ok(outcome) => Stored::of(&blobs, outcome)?,
                Err(error) if error.message == Fault::FolderGone.message() => return Err(error),
                Err(error) => {
                    log::warn!("a book file does not read: {}: {error}", path.display());
                    unread.get_or_insert(error);
                    continue;
                }
            };
            // The voice record goes in the append of the conversion: a stop between two appends
            // would leave a converted book with no voice.
            let text = match &outcome {
                Stored::Converted { blob, .. } => Some(evidence(&blobs.path(blob), Format::Epub)?),
                Stored::NotNeeded | Stored::Failed(_) => None,
            };
            let mut store = lock_store(&store)?;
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
            if not_needed.len() >= NOT_NEEDED_BATCH {
                store
                    .append(std::mem::take(&mut not_needed))
                    .map_err(store_error)?;
            }
        }
        let mut store = lock_store(&store)?;
        if !not_needed.is_empty() {
            store.append(not_needed).map_err(store_error)?;
        }
        if let Some(error) = unread {
            return Err(error);
        }
        let version = store.version();
        self.add_fields()
            .conversion_checked
            .lock()
            .insert(library.clone(), version);
        Ok(report)
    }
}

#[cfg(test)]
#[path = "conversion_checked_tests.rs"]
mod checked_tests;
