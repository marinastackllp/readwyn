//! The change records of the log.
//!
//! Each record holds one [`Event`]. The log stores events as JSON. The record envelope
//! carries the format version `v`. Version 1 is the format of the first release. If a
//! later version changes an event, keep the shape of version 1 in a module for that
//! version and convert it in [`decode`]: the log of a user stays readable
//! (`docs/storage.md`).

use std::borrow::Cow;

use ryn_api::{
    AnnotationAnchor, AnnotationContext, AnnotationKind, AnnotationLocation, BookId, Format,
    HighlightColor, LibraryId, ReadOutcome, ReadingStatus, SeriesRef, SyncDirection, Timestamp,
    VoiceSource,
};
use serde::{Deserialize, Serialize};

use crate::blob::BlobRef;

/// The record format version that the app writes.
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
    /// Hides a book. Compaction deletes its records for good.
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
    /// The publication date as `YYYY-MM-DD`. `None` means unknown.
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
    },
    WordCountSet {
        book: BookId,
        words: Option<u64>,
    },
    /// The automatic voice of the book, from its text and its details: a BCP 47 tag such
    /// as "en-AU", or `None` for the system voice of its language. `source` tells where the
    /// voice comes from: `setting`, `spelling`, `isbn`, `publisher`, or `language-tag`.
    /// `rules` is the version of the detection rules (`ryn_speech::variety::RULES`); rules
    /// with a higher version detect the book again.
    VoiceDetected {
        book: BookId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        voice: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<VoiceSource>,
        rules: u32,
    },
    /// The voice that the user chose in Edit details or with the voice chip of the reader:
    /// the id of a downloaded voice (`natural-heart`, `docs/reading/listening.md`), or a
    /// BCP 47 tag for the system voice (`en`). The system voice speaks only looked-up words.
    /// `None` returns the book to the automatic voice.
    VoiceChosen {
        book: BookId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        voice: Option<String>,
    },
    /// The section of the book in the 3D library that the owner chose in Edit details:
    /// a genre ID (`ryn_api::Genre::id`), for example `science-fiction`. `None` returns
    /// the book to the automatic genre. An ID that the app does not know reads as no
    /// choice. The ID of a genre never changes.
    SectionChosen {
        book: BookId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        genre: Option<String>,
    },
    /// The cover of the book, or `None` for no cover. `origin` tells where the cover
    /// comes from: `chosen` (an image file or a pasted image that the user chose),
    /// `book-file` (the cover that the book file marks, at "Add books" or with "Use the cover
    /// in the book file"), or `{"fetched": "<source>"}` (the ID of the metadata source). The
    /// origin is optional: the covers of the calibre import have none, because calibre does
    /// not tell where a cover comes from. A record without an origin counts as not chosen.
    CoverSet {
        book: BookId,
        cover: Option<BlobRef>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        origin: Option<ryn_api::CoverOrigin>,
    },
    /// The spine image of the book for the 3D library, or `None` for no spine
    /// (`docs/storage.md`, "The spine image of a book"). `origin` tells where the image
    /// comes from: `chosen` (an image file or a pasted image that the user chose in Edit
    /// details) or `book-file` (the spine image of the book file). `width` and `height` are
    /// the size of the image in pixels: the record keeps the size, so a rebuild of the cache
    /// reads no image. A record without a spine has no origin and no size.
    ///
    /// The cache applies the record with `apply_spine` and keeps the current spine in the
    /// `books` columns `spine` (the file name of the blob), `spine_origin` (`chosen` or
    /// `book-file`), `spine_width`, and `spine_height`; a book without a spine has none of
    /// them. [`Event::blobs`] names the spine blob, so compaction keeps the blob while a book
    /// that is not removed uses it and deletes it with a removed book, and
    /// `LibraryStats::reclaimable_bytes` counts it.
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
    /// The original `format` leaves the book. Its converted EPUB 3 leaves the file group
    /// with it: the cache deletes the conversion of that original.
    FormatRemoved {
        book: BookId,
        format: Format,
    },
    /// The converted EPUB 3 of an original file in an older format: the second file of
    /// the book's file group. `source` is the blob of the original, `blob` and `size` the
    /// converted EPUB 3. The cache keeps the record in the table `conversions`, with the
    /// notes as a JSON list in the column `notes`.
    ConversionAdded {
        book: BookId,
        source: BlobRef,
        blob: BlobRef,
        size: u64,
        /// The version of the converter (`ryn_convert::CONVERTER_VERSION`).
        converter: u32,
        /// What the converter could not keep (`ryn_convert::Conversion::notes`), for
        /// example the text of a document after a limit: codes with their values
        /// (`ryn_api::conversion`), for example `{"code": "links-left-out", "page": 12}`. A
        /// record without notes leaves the key out. Not empty: the book converted in part,
        /// and Library health shows it ("Converted in part", `docs/library/health.md`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        notes: Vec<ryn_api::conversion::ConversionNote>,
    },
    /// The converter could not convert the original file `source`. The book keeps the
    /// original only. A later converter version tries again.
    ConversionFailed {
        book: BookId,
        source: BlobRef,
        converter: u32,
        /// A code (`ryn_api::conversion`), for example `{"code": "drm"}`: the UI translates
        /// it when it shows it (`locales/en/conversion.ftl`), so a later language of the app
        /// shows the record in that language. The cache keeps the reason as its JSON code in
        /// the column `failure`.
        reason: ryn_api::conversion::ConversionFailure,
    },
    /// The original file `source` needs no conversion: it is an EPUB 3. The app checks each
    /// original once: without the record, each selection of the library reads every EPUB 3
    /// again. A later converter version checks again. The cache keeps the record in the table
    /// `conversions` with no converted blob and no reason.
    ConversionNotNeeded {
        book: BookId,
        source: BlobRef,
        converter: u32,
    },
    StatusSet {
        book: BookId,
        status: Option<ReadingStatus>,
    },
    ShelfAdded {
        book: BookId,
        shelf: String,
    },
    ShelfRemoved {
        book: BookId,
        shelf: String,
    },
    /// Creates or replaces read number `read` of a book.
    ReadSet {
        book: BookId,
        read: u32,
        started: Option<Timestamp>,
        finished: Option<Timestamp>,
        outcome: ReadOutcome,
        /// The rating of a finished read, in quarter stars, 1 to 20 (`ryn_api::rating`), as
        /// [`Event::RatingSet`] holds it. A record without it is a read without a rating.
        /// The cache keeps it in `reads.rating`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rating: Option<u8>,
    },
    /// Reading progress, 0 to 100, as of `at`. The last record in the order of the log (the
    /// order of `seq`) sets the progress and the last-read date of the book, also if its date
    /// is earlier than the stored one: a sync in one direction can move the progress and the
    /// date back.
    ProgressRecorded {
        book: BookId,
        #[serde(with = "finite_f32")]
        percent: f32,
        at: Timestamp,
        /// The device key of the sync of a Kobo or a Kindle that brought the progress
        /// (`kobo:<uuid>`, `kindle:<uuid>`). `None` for the progress of the reader, of "Set",
        /// of an import, and of a record before this field: the reader names the device
        /// ("Opened at your place from Kindle.") only for a progress with a source
        /// (`docs/reading/reader.md`, "The pages and the turn buttons"). The cache keeps the
        /// source of the last progress of each book (`progress_source`), only for a key of a
        /// Kobo or a Kindle of at most 128 bytes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    },
    /// The total time spent reading, as of `at`. A Kobo sync from the device writes it with
    /// the value of the device (`docs/features.md` row 7). The samples of the
    /// [`Event::ReadingTimeRecorded`] records stay.
    TimeSpentRecorded {
        book: BookId,
        seconds: u64,
        at: Timestamp,
    },
    /// The device estimate of the time left to read, as of `at`.
    RestEstimateRecorded {
        book: BookId,
        seconds: u64,
        at: Timestamp,
    },
    /// The rating in quarter stars, 1 to 20 (`ryn_api::rating`), as of `at`. This record,
    /// [`Event::ReadSet`], and [`Event::ServiceBaseSet`] hold a rating as a whole number from
    /// 1 to 20: 14 is 3½ stars, and 15 is 3¾ stars. A number with a fraction does not read.
    /// This record always has the field `rating`: `null` removes the rating.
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
    /// The flag "Contains spoilers" of the review, as of `at`. A book without the record
    /// has no spoilers. The flag is reading data: a reading-service sync sees it as a local
    /// change. The cache keeps it in `books.review_spoilers`.
    ReviewSpoilersSet {
        book: BookId,
        spoilers: bool,
        at: Timestamp,
    },
    /// The last change of the book's review on a reading service, as a sync saw it.
    /// `None`: the service has no review of the book. The cache keeps the dates in the table
    /// `service_reviews`.
    ServiceReviewUpdated {
        book: BookId,
        service: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        updated: Option<Timestamp>,
    },
    /// A metadata fetch changed the book, with the values of `sources` (the IDs of the
    /// metadata sources whose values the book took: `openlibrary`, `google`), at `at`. A
    /// fetch or a save of fetched values writes it only if it changes the book. The cache
    /// keeps the last one in `books.metadata_sources` and `books.metadata_at`.
    MetadataFetched {
        book: BookId,
        sources: Vec<String>,
        at: Timestamp,
    },
    /// Time read in the reader of this app, from `started` on (`docs/reading/time.md`).
    /// `seconds` adds to the time read of the book; a [`Event::TimeSpentRecorded`] sets the
    /// time read again. `sample_words` and `sample_seconds` are the part of it that measures
    /// the reading speed: the words read forward and the time they took. The cache keeps each
    /// record in the table `reading_time`. The speed of the library is the sum of its
    /// samples.
    ReadingTimeRecorded {
        book: BookId,
        started: Timestamp,
        seconds: u64,
        sample_words: u64,
        sample_seconds: u64,
        /// The pages read forward in the page reader of a comic, in `sample_seconds`.
        /// A comic has no words; a record of an ebook has no pages (`docs/reading/comics.md`,
        /// "Reading time"). The cache keeps it in `reading_time.sample_pages`. The reading
        /// speed of words counts only the records without pages.
        #[serde(default, skip_serializing_if = "is_zero")]
        sample_pages: u64,
    },
    /// A field that has no native place, for example a calibre custom column.
    ExtraSet {
        book: BookId,
        key: String,
        value: Option<String>,
    },
    /// Where a device stores the book. `device` is the device key, for example
    /// `kobo:<uuid>` (see `docs/storage.md`).
    DevicePathSet {
        book: BookId,
        device: String,
        path: Option<String>,
    },
    /// Creates or replaces annotation `id` of a book: a highlight, or a highlight with a
    /// note, made on a device.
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
        /// The device's own position, kept as it is.
        position: String,
        created: Option<Timestamp>,
        modified: Option<Timestamp>,
        /// Where the annotation was made: the device kind, for example `kobo`, or `mac`
        /// (`ryn_api::SOURCE_MAC`) for the reader of Readwyn on any system, also on Linux and
        /// Windows.
        source: String,
        /// Required. A sync takes the colour from the device, and a device without colours
        /// gives yellow.
        color: HighlightColor,
        /// The surrounding text. `None` if the sync could not read it from the book: the
        /// context is optional, as the location is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        context: Option<AnnotationContext>,
        /// The position in the library's EPUB. `None` if the sync could not place the
        /// highlight in it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<AnnotationAnchor>,
        /// The position in the book and the printed page. `None` if the sync could not
        /// place the highlight in the book.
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
    /// Creates or replaces bookmark `id` of a book: a place that the reader marked
    /// (`docs/reading/reader.md`, "Bookmarks"). The place is a chapter path (`chapter`, the
    /// path in the EPUB) and an offset in the chapter's canonical text (`offset`), as in
    /// [`Event::ReadingPositionSet`]. `title` and `text` are what the list of bookmarks
    /// shows: the chapter path (a record can be without it, before the first entry of the
    /// table of contents) and the start of the text at the place (at most 200 characters;
    /// empty for a place without text). `created` is the time that the user set it.
    ///
    /// For a comic, the record holds a page in the form of the reading position of a comic:
    /// `chapter` is the name of the page in the archive, `offset` is its index in reading
    /// order, the record has no `title`, and `text` is empty. The cache keeps the bookmarks
    /// in the table `bookmarks`, by book and ID, and a rebuild gives them again from the
    /// records. Compaction deletes the records of a removed book.
    BookmarkSet {
        book: BookId,
        id: String,
        chapter: String,
        offset: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        text: String,
        created: Timestamp,
    },
    /// Removes bookmark `id` of the book.
    BookmarkRemoved {
        book: BookId,
        id: String,
    },
    /// Creates or replaces smart shelf `id` (a UUID): its `name` and its `rules`: `matching`
    /// ("all" or "any") and a list of rules, each with a `field`, a `condition`, and a
    /// `value` as text. The record holds no books: the books of the shelf are what its rules
    /// match when a query runs (`docs/library/view.md`, "Smart shelves"). The records of a
    /// smart shelf name no book, so compaction keeps them, as it keeps the records of a
    /// device; a book that leaves a smart shelf writes no record. The cache keeps the shelves
    /// in the table `smart_shelves` (the ID, the name, and the rules as JSON), and a rebuild
    /// gives them again from the records. The cache keeps no member of a smart shelf.
    SmartShelfSet {
        id: String,
        name: String,
        rules: ryn_api::SmartRules,
    },
    /// Removes smart shelf `id`.
    SmartShelfRemoved {
        id: String,
    },
    /// A device that synced with the library. `key` is the device key that other records
    /// use, for example `kobo:<uuid>` (see `docs/storage.md`). The cache keeps the first
    /// registration of a key in the table `devices`, and the device panel names the device
    /// from it. After a factory reset of a device (`docs/devices/kobo.md`, "Device identity:
    /// `.readwyn/device-id`"), the records of the old key stay in the log and are not used.
    DeviceRegistered {
        key: String,
        /// The model name, for example `Kobo Libra Colour`, if the device tells.
        model: Option<String>,
        /// The volume name, for example `KOBOeReader`.
        volume: String,
        first_seen: Timestamp,
    },
    /// The name that the user gave a reading device. `None` returns the device to its
    /// model name. The cache keeps the name in the `devices` column `name`.
    DeviceRenamed {
        key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// The user forgot a reading device: the cache drops the row of the device in
    /// `devices`, its rows in `device_paths`, and its rows in `syncs`. The records of the
    /// device stay in the log. Its next sync or send registers it again, with a new
    /// first-seen date.
    DeviceForgotten {
        key: String,
    },
    /// A sync that the user applied. `peer` is the device key (`kobo:<uuid>`) or the
    /// reading service (`service:<id>`). `direction` is the direction of a device sync;
    /// a reading-service sync has none. `changes` counts the applied changes, `unticked`
    /// the changes that the user left unticked, and `left_out` the things that the sync
    /// left out. The cache keeps the record in the table `syncs`: "Recent syncs" and the
    /// date of the last sync of a device read it.
    SyncApplied {
        peer: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<SyncDirection>,
        changes: u32,
        unticked: u32,
        left_out: u32,
        at: Timestamp,
    },
    /// Where the reader is in the book: a chapter path and an offset in the chapter's
    /// canonical text, as of `at`. For a comic, `chapter` is the name of the page in the
    /// archive, and `offset` is its index in the reading order.
    ReadingPositionSet {
        book: BookId,
        chapter: String,
        offset: u32,
        at: Timestamp,
    },
    /// The last time a reading service and the library agreed on this book: the last sync of
    /// the book that left out none of its changes. The cache keeps it in the table
    /// `service_synced`.
    ServiceSynced {
        book: BookId,
        service: String,
        at: Timestamp,
    },
    /// The value of each field of the book that the last sync with a reading service sent or
    /// took: the base of the next sync (`docs/library/sync-services.md`, "The base"): the
    /// status, the shelves, the rating, the review, the spoiler flag, and the date read as a
    /// day. A field without a value is not in the record. The shelves are sorted, and
    /// `read_at` is a date at midnight UTC. The cache keeps it in the table `service_base`.
    ///
    /// `remote_id` is the id of the book on the service that the values are of. The base
    /// counts only while the book has that identifier (`Cache::service_base`). A record
    /// without it does not count.
    ///
    /// `account` is the account of the service that the values are of
    /// (`ryn_sync::SyncService::account`). The base counts only for a sync with that account
    /// (`ServiceBase::is_of`).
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
        /// In quarter stars, as [`Event::RatingSet`].
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rating: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        review: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        review_spoilers: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        read_at: Option<Timestamp>,
    },
    /// The progress in whole percent that the app sent to a reading service for the book, at
    /// `at`, the time of the send (`docs/library/sync-services.md`, "Progress"). The cache
    /// keeps the last one of each book and service in the table `service_progress`.
    /// `account` and `remote_id` are the account and the id of the book on the service that
    /// got it, as in [`Event::ServiceBaseSet`].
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
    /// A term saved to My Words: the term, its library ID and book ID, and the date of the
    /// save (`saved_at`). Only the My Words log holds it. The key of the term is the term
    /// that the user looked up (`ryn_api::word_key`), for example "forlornness", not the
    /// headword ("forlorn"): the headword depends on the dictionary that answered. The Kobo
    /// also keys its words by the looked-up text.
    ///
    /// A term is saved once. If My Words has the key, a record with an earlier date replaces
    /// the term, the book, and the date, and a record with a later date changes nothing. So
    /// the term keeps the case, the book, and the date of its first save, also when a device
    /// sync brings an earlier save. The cache keeps the terms in the table `words` (key,
    /// term, library, book, date).
    WordSaved {
        term: String,
        library: LibraryId,
        book: BookId,
        saved_at: Timestamp,
    },
    /// Removes a term from My Words, in any case.
    WordRemoved {
        term: String,
    },
    // Library health (`docs/library/health.md`).
    /// "Not duplicates": no two of `books` match again. A removed book matches nothing. The
    /// record changes no book, so compaction keeps it. The cache keeps each mark as a number
    /// and one row for each of its books, in the table `not_duplicates` (`mark`, `book`):
    /// two books are not duplicates if one mark names both.
    NotDuplicates {
        books: Vec<BookId>,
    },
    /// The Undo of "Not duplicates": each mark whose books are exactly the set `books`, in
    /// any order, goes. A mark with more or fewer books stays. The books of that mark can
    /// match again. The record changes no book, so compaction keeps it.
    NotDuplicatesUndone {
        books: Vec<BookId>,
    },
    /// A merge: `kept` got the files and the reading data of `removed`. The same append
    /// holds the records that copy to `kept` the files, the conversion records, the cover,
    /// the spine image (if `kept` has none, with its origin), the shelves, the reading data,
    /// the time read, the annotations, the bookmarks, the identifiers, and the device paths,
    /// and a `book_removed` record for each removed book. So `kept` has its own records, and
    /// compaction of the removed books loses nothing. The cache keeps the removed books with
    /// their kept book and the time in the table `merges`. If a later merge removes `kept`,
    /// compaction keeps the record while the chain of merges ends at a book of the library:
    /// a change that another Mac queued for a book of `removed` finds that book.
    ///
    /// `reads` (optional) is the format of the original whose reading file holds the reading
    /// place that the merge gave `kept`. The cache gives that original a time 1 ms before
    /// the earliest other original of `kept` (`formats.added_at`), if it is not already the
    /// earliest, so the kept book reads that file (`docs/storage.md`, "File groups"). A
    /// version without the field reads the record and keeps the order of the times of the
    /// records.
    BooksMerged {
        kept: BookId,
        removed: Vec<BookId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reads: Option<Format>,
    },
    /// "Ignore for this book": the finding of the check `check` (`ryn_api::health::Check::id`,
    /// for example `missing-details`) does not show for the book. `ignored: false` shows it
    /// again. The ID of a check never changes. The cache keeps the ignored findings in the
    /// table `ignored_findings`.
    FindingIgnored {
        book: BookId,
        check: String,
        ignored: bool,
    },
    /// A search for a taller cover asked `sources` (metadata source IDs: `openlibrary`,
    /// `google`) and found none for the cover `cover` (its file name) of the book: the search
    /// asked every source, every source answered, and none had a taller cover.
    ///
    /// - The Small cover check skips the book while it has that cover
    ///   (`docs/library/health.md`, "Small cover"). A new cover makes the check apply again.
    /// - The record changes its book, so compaction deletes it with a removed book.
    /// - The record names the cover blob but keeps no blob ([`Event::blobs`] leaves it out):
    ///   compaction can delete an old cover that no book uses.
    /// - The cache keeps the last record of each book in the table `settled_covers` (the
    ///   book, the cover file name, and the source IDs joined by commas). The Small cover
    ///   check reads only a row whose cover is the cover of the book.
    TallerCoverNotFound {
        book: BookId,
        cover: BlobRef,
        sources: Vec<String>,
    },
}

impl Event {
    /// The book that the event changes. Device records change no book.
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
            // The book of a saved term is a book of another log: a term changes no book.
            Event::DeviceRegistered { .. }
            | Event::DeviceRenamed { .. }
            | Event::DeviceForgotten { .. }
            | Event::SyncApplied { .. }
            | Event::WordSaved { .. }
            | Event::WordRemoved { .. }
            | Event::SmartShelfSet { .. }
            | Event::SmartShelfRemoved { .. }
            // The books of the mark stay in the log: a removed book matches nothing.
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

/// The deepest nesting of lists and maps that an event keeps (`docs/security.md`, "Local
/// storage"). The deepest real event (a smart shelf, a highlight with its place) nests
/// 5 levels. A value nested deeper reads as `null`: the decoder of a tagged event reads
/// each level with recursion, and it refuses more than 128 levels, so one deep value would
/// make the whole record unreadable and stop the library.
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

/// `raw`, a JSON text, with each list or map nested deeper than `max` levels replaced by
/// `null`. The scan keeps no stack, so a value of any depth costs one pass. A text within
/// the limit stays as it is.
fn shallow(raw: &str, max: usize) -> Cow<'_, str> {
    let bytes = raw.as_bytes();
    let mut out: Option<String> = None;
    // The start of the text that `out` does not hold yet.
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

/// The index after the list or the map that starts at `start`, or the end of `bytes` if
/// it does not end.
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

/// Where a scan of a JSON text is: inside a string or not.
#[derive(Default)]
struct JsonText {
    string: bool,
    escaped: bool,
}

impl JsonText {
    /// Takes the next byte of the text. True if the byte belongs to a string: its quotes,
    /// its escapes, and its characters.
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

/// The nearest value that JSON can hold. JSON has no infinity and no NaN: the encoder
/// writes them as `null`, which does not read as a number, so one such record would make
/// its segment unreadable after a rewrite (`docs/security.md`). NaN becomes 0.
fn finite(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(f32::MIN, f32::MAX)
    }
}

/// An `f32` field of an event, always finite. The decoder reads the number as an `f64`
/// and clamps it to the range of `f32`: a cast of a larger number would give infinity. The
/// encoder writes a non-finite value as the nearest finite one.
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

/// The location of an annotation with a finite position: as [`finite_f32`], for the
/// `f32` of [`AnnotationLocation`].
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

/// A series with a finite number. JSON has no infinity and no NaN: the encoder writes them
/// as `null`, which does not read as a number, so the next open of the library would find
/// a broken record in the middle of its segment (`docs/security.md`). An infinite number
/// is written as the nearest finite one, and NaN as 1, the number of a book that has no
/// number. The decoder reads every finite number unchanged.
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
