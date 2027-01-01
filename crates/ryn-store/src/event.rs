use std::borrow::Cow;

use ryn_api::{
    AnnotationAnchor, AnnotationContext, AnnotationKind, AnnotationLocation, BookId, Format,
    HighlightColor, LibraryId, ReadOutcome, ReadingStatus, SeriesRef, SyncDirection, Timestamp,
    VoiceSource,
};
use serde::{Deserialize, Serialize};

use crate::blob::BlobRef;

pub const CURRENT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[expect(
    clippy::large_enum_variant,
    reason = "events live only between a change and its log write"
)]
pub enum Event {
    BookAdded {
        book: BookId,
        title: String,
        authors: Vec<String>,
        added_at: Timestamp,
    },
    BookRemoved {
        book: BookId,
    },
    TitleSet {
        book: BookId,
        title: String,
    },
    AuthorsSet {
        book: BookId,
        authors: Vec<String>,
    },
    SeriesSet {
        book: BookId,
        #[serde(with = "finite_series")]
        series: Option<SeriesRef>,
    },
    LanguagesSet {
        book: BookId,
        languages: Vec<String>,
    },
    IdentifierSet {
        book: BookId,
        scheme: String,
        value: Option<String>,
    },
    DescriptionSet {
        book: BookId,
        description: Option<String>,
    },
    PublisherSet {
        book: BookId,
        publisher: Option<String>,
    },
    /// `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`.
    PubdateSet {
        book: BookId,
        pubdate: Option<String>,
    },
    GenresSet {
        book: BookId,
        genres: Vec<String>,
    },
    TagsSet {
        book: BookId,
        tags: Vec<String>,
    },
    PageCountSet {
        book: BookId,
        pages: Option<u32>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        estimated: bool,
    },
    WordCountSet {
        book: BookId,
        words: Option<u64>,
    },
    VoiceDetected {
        book: BookId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        voice: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<VoiceSource>,
        rules: u32,
    },
    /// `voice` is the id of a downloaded voice (`natural-heart`), or a BCP 47 tag for the system
    /// voice (`en`). `None` returns the book to the automatic voice.
    VoiceChosen {
        book: BookId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        voice: Option<String>,
    },
    SectionChosen {
        book: BookId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        genre: Option<String>,
    },
    /// A record without an origin counts as not chosen: calibre does not tell where a cover comes
    /// from.
    CoverSet {
        book: BookId,
        cover: Option<BlobRef>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        origin: Option<ryn_api::CoverOrigin>,
    },
    SpineSet {
        book: BookId,
        spine: Option<BlobRef>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        origin: Option<ryn_api::SpineOrigin>,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        width: u32,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        height: u32,
    },
    FormatAdded {
        book: BookId,
        format: Format,
        blob: BlobRef,
        size: u64,
        original_name: Option<String>,
    },
    FormatRemoved {
        book: BookId,
        format: Format,
    },
    ConversionAdded {
        book: BookId,
        source: BlobRef,
        blob: BlobRef,
        size: u64,
        converter: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notes: Vec<ryn_api::conversion::ConversionNote>,
    },
    ConversionFailed {
        book: BookId,
        source: BlobRef,
        converter: u32,
        reason: ryn_api::conversion::ConversionFailure,
    },
    ConversionNotNeeded {
        book: BookId,
        source: BlobRef,
        converter: u32,
    },
    StatusSet {
        book: BookId,
        status: Option<ReadingStatus>,
        /// `None` if the source of the status gives no date.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Timestamp>,
    },
    ShelfAdded {
        book: BookId,
        shelf: String,
    },
    ShelfRemoved {
        book: BookId,
        shelf: String,
    },
    ReadSet {
        book: BookId,
        read: u32,
        started: Option<Timestamp>,
        finished: Option<Timestamp>,
        outcome: ReadOutcome,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rating: Option<u8>,
    },
    /// 0 to 100. The last record by `seq` wins, also with an earlier `at`: a sync can move the
    /// progress back.
    ProgressRecorded {
        book: BookId,
        #[serde(with = "finite_f32")]
        percent: f32,
        at: Timestamp,
        /// The device key of the Kobo or the Kindle whose sync brought the progress. `None` for any
        /// other progress.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<String>,
        /// `at` orders the progress and is no last-read date.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        undated: bool,
    },
    /// The whole time read on one e-reader: a later record of the same `device` replaces it.
    TimeSpentRecorded {
        book: BookId,
        seconds: u64,
        at: Timestamp,
        /// The device key of the e-reader. `None` for a time that calibre kept
        /// (`ryn_store::DeviceTime`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        device: Option<String>,
    },
    RestEstimateRecorded {
        book: BookId,
        seconds: u64,
        at: Timestamp,
    },
    /// In quarter stars, 1 to 20 (`ryn_api::rating`).
    RatingSet {
        book: BookId,
        rating: Option<u8>,
        at: Timestamp,
    },
    ReviewSet {
        book: BookId,
        review: Option<String>,
        at: Timestamp,
    },
    ReviewSpoilersSet {
        book: BookId,
        spoilers: bool,
        at: Timestamp,
    },
    ServiceReviewUpdated {
        book: BookId,
        service: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        updated: Option<Timestamp>,
    },
    MetadataFetched {
        book: BookId,
        sources: Vec<String>,
        at: Timestamp,
    },
    /// `seconds` adds to the time in the reader.
    ReadingTimeRecorded {
        book: BookId,
        started: Timestamp,
        seconds: u64,
        sample_words: u64,
        sample_seconds: u64,
        #[serde(default, skip_serializing_if = "is_zero")]
        sample_pages: u64,
    },
    ExtraSet {
        book: BookId,
        key: String,
        value: Option<String>,
    },
    DevicePathSet {
        book: BookId,
        device: String,
        path: Option<String>,
    },
    AnnotationSet {
        book: BookId,
        id: String,
        kind: AnnotationKind,
        text: String,
        note: Option<String>,
        chapter_title: Option<String>,
        chapter_index: Option<u32>,
        #[serde(with = "finite_f32")]
        chapter_progress: f32,
        position: String,
        created: Option<Timestamp>,
        modified: Option<Timestamp>,
        /// The device kind (`kobo`), or `mac` (`ryn_api::SOURCE_MAC`) for the reader of Readwyn,
        /// also on Linux and Windows.
        source: String,
        color: HighlightColor,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        context: Option<AnnotationContext>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<AnnotationAnchor>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            with = "finite_location"
        )]
        location: Option<AnnotationLocation>,
    },
    AnnotationRemoved {
        book: BookId,
        id: String,
    },
    BookmarkSet {
        book: BookId,
        id: String,
        chapter: String,
        offset: u32,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        block: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        text: String,
        created: Timestamp,
    },
    BookmarkRemoved {
        book: BookId,
        id: String,
    },
    SmartShelfSet {
        id: String,
        name: String,
        rules: ryn_api::SmartRules,
    },
    SmartShelfRemoved {
        id: String,
    },
    DeviceRegistered {
        key: String,
        model: Option<String>,
        volume: String,
        first_seen: Timestamp,
    },
    DeviceRenamed {
        key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    DeviceForgotten {
        key: String,
    },
    SyncApplied {
        peer: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<SyncDirection>,
        changes: u32,
        unticked: u32,
        left_out: u32,
        at: Timestamp,
    },
    /// `offset` is in the canonical text of the chapter. For a comic, `chapter` is the name of the
    /// page in the archive, and `offset` its index in the reading order. `block`: see
    /// [`ryn_api::ReadingPosition::block`].
    ReadingPositionSet {
        book: BookId,
        chapter: String,
        offset: u32,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        block: u32,
        at: Timestamp,
    },
    ServiceSynced {
        book: BookId,
        service: String,
        at: Timestamp,
    },
    /// The base of the next sync. The shelves are sorted, and `read_at` is a date at midnight UTC.
    ServiceBaseSet {
        book: BookId,
        service: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        account: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remote_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        status: Option<ReadingStatus>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        shelves: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rating: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        review: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        review_spoilers: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        read_at: Option<Timestamp>,
    },
    ServiceProgressSent {
        book: BookId,
        service: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        account: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remote_id: Option<String>,
        percent: u8,
        at: Timestamp,
    },
    /// The key is the term that the user looked up, not the headword, which depends on the
    /// dictionary that answered.
    WordSaved {
        term: String,
        library: LibraryId,
        book: BookId,
        saved_at: Timestamp,
    },
    WordRemoved {
        term: String,
    },
    NotDuplicates {
        books: Vec<BookId>,
    },
    NotDuplicatesUndone {
        books: Vec<BookId>,
    },
    /// The same append copies the data of `removed` to `kept`, so compaction loses nothing. `reads`
    /// is the original whose reading file holds the reading place.
    BooksMerged {
        kept: BookId,
        removed: Vec<BookId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reads: Option<Format>,
    },
    FindingIgnored {
        book: BookId,
        check: String,
        ignored: bool,
    },
    /// [`Event::blobs`] leaves `cover` out: compaction can delete an old cover that no book uses.
    TallerCoverNotFound {
        book: BookId,
        cover: BlobRef,
        sources: Vec<String>,
    },
}

impl Event {
    pub fn book(&self) -> Option<BookId> {
        Some(match self {
            Event::BookAdded { book, .. }
            | Event::BookRemoved { book }
            | Event::TitleSet { book, .. }
            | Event::AuthorsSet { book, .. }
            | Event::SeriesSet { book, .. }
            | Event::LanguagesSet { book, .. }
            | Event::IdentifierSet { book, .. }
            | Event::DescriptionSet { book, .. }
            | Event::PublisherSet { book, .. }
            | Event::PubdateSet { book, .. }
            | Event::GenresSet { book, .. }
            | Event::TagsSet { book, .. }
            | Event::PageCountSet { book, .. }
            | Event::WordCountSet { book, .. }
            | Event::VoiceDetected { book, .. }
            | Event::VoiceChosen { book, .. }
            | Event::SectionChosen { book, .. }
            | Event::CoverSet { book, .. }
            | Event::SpineSet { book, .. }
            | Event::FormatAdded { book, .. }
            | Event::FormatRemoved { book, .. }
            | Event::ConversionAdded { book, .. }
            | Event::ConversionFailed { book, .. }
            | Event::ConversionNotNeeded { book, .. }
            | Event::StatusSet { book, .. }
            | Event::ShelfAdded { book, .. }
            | Event::ShelfRemoved { book, .. }
            | Event::ReadSet { book, .. }
            | Event::ProgressRecorded { book, .. }
            | Event::TimeSpentRecorded { book, .. }
            | Event::RestEstimateRecorded { book, .. }
            | Event::RatingSet { book, .. }
            | Event::ReviewSet { book, .. }
            | Event::ReviewSpoilersSet { book, .. }
            | Event::ServiceReviewUpdated { book, .. }
            | Event::MetadataFetched { book, .. }
            | Event::ReadingTimeRecorded { book, .. }
            | Event::ExtraSet { book, .. }
            | Event::DevicePathSet { book, .. }
            | Event::AnnotationSet { book, .. }
            | Event::AnnotationRemoved { book, .. }
            | Event::BookmarkSet { book, .. }
            | Event::BookmarkRemoved { book, .. }
            | Event::ReadingPositionSet { book, .. }
            | Event::ServiceSynced { book, .. }
            | Event::ServiceBaseSet { book, .. }
            | Event::ServiceProgressSent { book, .. }
            | Event::FindingIgnored { book, .. }
            | Event::TallerCoverNotFound { book, .. } => *book,
            Event::BooksMerged { kept, .. } => *kept,
            // The book of a saved term is a book of another log.
            Event::DeviceRegistered { .. }
            | Event::DeviceRenamed { .. }
            | Event::DeviceForgotten { .. }
            | Event::SyncApplied { .. }
            | Event::WordSaved { .. }
            | Event::WordRemoved { .. }
            | Event::SmartShelfSet { .. }
            | Event::SmartShelfRemoved { .. }
            | Event::NotDuplicates { .. }
            | Event::NotDuplicatesUndone { .. } => return None,
        })
    }

    pub fn blobs(&self) -> Vec<&BlobRef> {
        match self {
            Event::CoverSet {
                cover: Some(blob), ..
            } => vec![blob],
            Event::SpineSet {
                spine: Some(blob), ..
            } => vec![blob],
            Event::FormatAdded { blob, .. } => vec![blob],
            Event::ConversionAdded { blob, .. } => vec![blob],
            _ => Vec::new(),
        }
    }
}

/// The decoder refuses more than 128 levels, so one deeper value would make the whole record
/// unreadable. The deepest real event nests 5 levels.
pub const MAX_EVENT_DEPTH: usize = 32;

pub fn decode(version: u32, raw: &str) -> Result<Event, String> {
    match version {
        1 => {
            let raw = shallow(raw, MAX_EVENT_DEPTH);
            serde_json::from_str(&raw).map_err(|e| e.to_string())
        }
        other => Err(format!(
            // Not UI text: an error of the storage, for developers.
            "record format version {other} is newer than this app (it reads up to {CURRENT_VERSION})"
        )),
    }
}

fn shallow(raw: &str, max: usize) -> Cow<'_, str> {
    let bytes = raw.as_bytes();
    let mut out: Option<String> = None;
    let mut copied = 0;
    let mut depth = 0usize;
    let mut text = JsonText::default();
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if text.in_string(byte) {
            i += 1;
            continue;
        }
        match byte {
            b'[' | b'{' if depth >= max => {
                let end = value_end(bytes, i);
                let kept = out.get_or_insert_with(|| String::with_capacity(raw.len()));
                kept.push_str(&raw[copied..i]);
                kept.push_str("null");
                copied = end;
                i = end;
                continue;
            }
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    match out {
        None => Cow::Borrowed(raw),
        Some(mut kept) => {
            kept.push_str(&raw[copied..]);
            Cow::Owned(kept)
        }
    }
}

fn value_end(bytes: &[u8], start: usize) -> usize {
    let mut depth = 0usize;
    let mut text = JsonText::default();
    for (i, &byte) in bytes.iter().enumerate().skip(start) {
        if text.in_string(byte) {
            continue;
        }
        match byte {
            b'[' | b'{' => depth += 1,
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    bytes.len()
}

#[derive(Default)]
struct JsonText {
    string: bool,
    escaped: bool,
}

impl JsonText {
    fn in_string(&mut self, byte: u8) -> bool {
        if self.string {
            if self.escaped {
                self.escaped = false;
            } else if byte == b'\\' {
                self.escaped = true;
            } else if byte == b'"' {
                self.string = false;
            }
            return true;
        }
        if byte == b'"' {
            self.string = true;
            return true;
        }
        false
    }
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

fn is_zero_u32(value: &u32) -> bool {
    *value == 0
}

/// JSON has no infinity and no NaN: the encoder writes `null`, which does not read as a number.
fn finite(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(f32::MIN, f32::MAX)
    }
}

mod finite_f32 {
    use serde::{Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(value: &f32, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f32(super::finite(*value))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
        let value = f64::deserialize(deserializer)?;
        Ok(if value.is_nan() {
            0.0
        } else {
            value.clamp(f64::from(f32::MIN), f64::from(f32::MAX)) as f32
        })
    }
}

mod finite_location {
    use ryn_api::AnnotationLocation;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(super) fn serialize<S: Serializer>(
        value: &Option<AnnotationLocation>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.clone().map(finite).serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<AnnotationLocation>, D::Error> {
        Ok(Option::<AnnotationLocation>::deserialize(deserializer)?.map(finite))
    }

    fn finite(mut location: AnnotationLocation) -> AnnotationLocation {
        location.position = super::finite(location.position);
        location
    }
}

mod finite_series {
    use ryn_api::SeriesRef;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(super) fn serialize<S: Serializer>(
        value: &Option<SeriesRef>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.clone().map(finite).serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<SeriesRef>, D::Error> {
        Ok(Option::<SeriesRef>::deserialize(deserializer)?.map(finite))
    }

    fn finite(mut series: SeriesRef) -> SeriesRef {
        series.index = if series.index.is_nan() {
            1.0
        } else {
            series.index.clamp(f64::MIN, f64::MAX)
        };
        series
    }
}

#[cfg(test)]
#[path = "event_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "event_deep_values_tests.rs"]
mod deep_values_tests;
