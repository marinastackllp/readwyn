//! The public API of the business logic.
//!
//! The UI crate depends on this crate only. It holds the domain types, the view state
//! that the UI renders, and the [`Backend`] trait with its area traits ([`calls`]). The
//! business-logic crate `ryn-core` implements them. This crate has no storage, sync-service,
//! device, or importer dependency.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod annotation;
mod appearance;
pub mod author_name;
mod book;
mod book_accessibility;
mod book_files;
mod book_link;
pub mod calls;
pub mod child;
pub mod comic;
pub mod command_line;
pub mod conversion;
pub mod covers;
pub mod crash;
pub mod details;
mod device_import;
mod device_sync;
pub mod devices;
pub mod dict;
pub mod edit_form;
mod error;
pub mod facts;
pub mod fault;
pub mod file_name;
mod file_url;
pub mod fs_open;
pub mod fs_read_ahead;
pub mod fs_retry;
pub mod fs_temp;
pub mod health;
pub mod home;
mod jobs;
pub mod labels;
pub mod language_code;
pub mod languages;
mod library;
pub mod library3d;
pub mod listen;
pub mod many;
pub mod newer;
pub mod notebook;
pub mod omnibus;
pub mod opds;
mod query;
pub mod queue;
pub mod rating;
mod reader;
mod reader_settings;
pub mod reading_place;
pub mod reading_time;
mod render;
pub mod series;
pub mod server;
mod services;
pub mod smart;
pub mod stats;
pub mod sync_notice;
pub mod system;
pub mod text_units;
mod time_fmt;
pub mod toc;
pub mod update;
pub mod voice;
pub mod volume;
pub mod words;
/// The longest review, in bytes: 1 MiB. A long real review is some tens of KB. The core
/// refuses a longer review from a client, because a review goes into the append-only log,
/// and a sync service that gives a longer one fails the sync.
pub const MAX_REVIEW: usize = 1 << 20;

/// The longest shelf name, in bytes: 4 KiB. A real shelf name is a few words. A shelf name
/// comes from a client, a sync service, or a device and goes into the append-only log, so
/// the core refuses a longer name, and a sync service leaves it out.
pub const MAX_SHELF_NAME: usize = 4096;

/// The most shelves of one book that the app takes from outside: 1,000. The calibre
/// importer keeps the Goodreads shelves of a book, and a sync service the shelves of a
/// remote book, up to this count in the order of their names; the others go. A reader puts
/// a book on a few shelves. A book on 100,000 shelves made the list of the books take more
/// than 30 s, and a pull of 15,000 shelves of 4 KB wrote 463 MB. The budget is
/// in `docs/information/security.md`, "A parser: limits, memory, and time".
pub const MAX_BOOK_SHELVES: usize = 1000;

pub use annotation::{
    Annotation, AnnotationAnchor, AnnotationContext, AnnotationKind, AnnotationLocation, Footnote,
    HighlightChange, HighlightColor, LabelPlace, PageNumber, SOURCE_MAC,
};
pub use appearance::{
    Accent, Accessibility, Appearance, LargerText, Scheme, StoredAccessibility, SystemAccessibility,
};
pub use book::{
    BookDetail, BookId, BookRow, CoverStrip, FileInfo, Format, PrimaryAction, ReadOutcome,
    ReadRecord, ReadingStatus, StripFill, WordCountReport, book_rows, book_rows_mut,
};
pub use book_accessibility::BookAccessibility;
pub use book_files::{
    AddProgress, AddReport, AddStep, ConversionReport, FileCheck, SkipReason, check_by_extension,
};
pub use book_link::BookLink;
pub use calls::Backend;
#[cfg(feature = "test-support")]
pub use calls::PartialBackend;
pub use comic::{
    BookKind, ComicBook, ComicFacts, ComicPage, ReadingDirection, Spread, comic_direction,
    comic_percent, page_at_share, place_page, spread_of, spreads,
};
pub use command_line::{CommandLine, CommandLineState};
pub use covers::{CoverChange, CoverKept, CoverOrigin, CoverSize, FoundCovers, KeptCover};
pub use crash::CrashReport;
pub use details::{BookEdit, CoverImage, CoverSource, EditReport, FetchQuery, MetadataLookup};
pub use device_import::{
    CalibreDeviceBook, CannotImport, DeviceBookFacts, DeviceImportBook, DeviceImportBooks,
    DeviceImportLook, DeviceImportReport,
};
pub use device_sync::{
    ChangeKind, HighlightVersion, LeftOutWord, SyncAction, SyncChoices, SyncDirection, SyncField,
    SyncItem, SyncPreview, SyncReport, SyncRow, has_note, keeps_note,
};
pub use devices::{
    BACKUP_DEVICE_LEN, BACKUP_TIME_LEN, ChangeCount, DeviceBackup, DeviceBlockReason,
    DeviceBlocked, DeviceBookInfo, DeviceConnection, DeviceContents, DeviceFeature, DeviceFile,
    DeviceFileFormat, DeviceInfo, DeviceKind, DeviceOptions, KindleContentType, KnownDevice,
    LeftOutKind, LeftOutRow, OnDeviceConnect, RegisteredDevice, RestoreReport, SendReport,
    SyncCounts, SyncRecord, UnavailableFeature, backup_device, backup_time,
};
pub use dict::{
    Attribution, Derivative, DictionaryInfo, DictionaryState, Entry, Lookup, Notice, PartOfSpeech,
    Phrase, Reading, Sense,
};
pub use error::{ApiError, ApiResult, ErrorKind, ErrorMark};
pub use facts::{BookOrigin, FetchReport, MetadataFetch, ServiceReview, identifier_link};
pub use file_url::{file_url, file_url_path};
pub use fs_open::FolderUse;
pub use jobs::{ImportStep, Job, JobDevice, JobId, JobKind, JobState};
pub use labels::{group_digits, language_name};
pub use languages::{LanguageSetting, Script, ScriptFont, ScriptFontUse};
pub use library::{
    CalibreBook, CalibreScan, CompactReport, ImportInto, ImportReport, LibraryId, LibraryInfo,
    LibraryStats, id_folder_name, import_library_name, library_name_free,
};
pub use library3d::{
    BookSection, DEFAULT_LOOK_SPEED, Family, Genre, Library3dBook, Library3dMaterials,
    Library3dSettings, Library3dSpine, Library3dState, Rgb, SPINE_IMAGE_HEIGHT, SPINE_IMAGE_WIDTH,
    SpineInfo, SpineKind, SpineOrigin, SpinePreview, SpineSource,
};
pub use listen::{
    AudiobookState, ListenControl, ListenRequest, ListenSource, ListenStart, ListenState,
    ListenStatus, SpeakLanguage, SpeakSettings, VoiceCredit, VoiceOption, VoicePack, VoiceQuality,
};
pub use many::{BooksDetails, BooksEdit, BooksEditReport, NamesChange, Shared};
pub use notebook::{
    ExportFormat, HighlightExport, HighlightHits, NotebookCounts, export_highlights, save_export,
};
pub use omnibus::{
    MergeDefaults, MergeReport, MergeRequest, SplitEntry, SplitOutline, SplitPart, SplitReport,
    SplitRequest, merge_defaults,
};
pub use opds::{
    CatalogueNotice, DEFAULT_OPDS_PORT, NewReaderApp, ReaderApp, ReaderApps, catalogue_address,
};
pub use query::{
    BookQuery, FacetKind, FacetValue, Facets, Filter, SortKey, StatusFilter, matching_values,
    search_marks,
};
pub use queue::Queued;
pub use reader::{
    BookMatch, BookSearch, Bookmark, FileContent, FileId, FileOpening, MAX_PAGE_STARTS,
    MatchContext, OpenFile, PageStarts, ReaderBook, ReadingPosition,
};
pub use reader_settings::{
    AddedFont, LineSpacing, PageTheme, PageTurn, RESERVED_FONT_FAMILIES, ReaderFont, ReaderMargins,
    ReaderSettings, ReaderStyle, ReadingView, TextLook, TextSpacing,
};
pub use reading_time::TimeLeft;
pub use render::{
    BlockBorder, BlockPlace, BlockRole, Formula, ImageBlock, Inline, Length, LinkTarget, ListPlace,
    MAX_FONT_SCALE, MAX_LETTER_SPACE, MAX_RUBY_CHARS, MAX_WEB_LINK_BYTES, MIN_FONT_SCALE,
    NewHighlight, PictureEnd, PlacedHighlight, RenderBlock, RenderChapter, RunStyle, StyledRun,
    TableStyle, TextAlignment, TextBlock, TextTransform, font_scale, web_link_address,
};
/// The maths of a book: `ryn-view` and the UI reach `ryn-math` here.
pub use ryn_math as math;
pub use series::{STACK, SeriesGroup, SeriesNext, SeriesPage, SeriesPlace, SeriesRef, SeriesStep};
pub use server::{
    AccessRequest, ConnectedMacs, Connection, DamagedFile, Level, LinkState, ListenAddress,
    Network, OfflineBooks, PairRequest, PairedMac, PairingCode, PendingChanges, RefusedBook,
    ServerStatus, ShowRequest, Target,
};
pub use services::{
    AuthStart, DeveloperKeyState, GoodreadsImportPreview, ImportFoundBy, ImportLeftReason,
    ImportNotImported, MAX_GOODREADS_EXPORT_BYTES, ServiceBookState, ServiceChange,
    ServiceChangeLeftOut, ServiceDirection, ServiceField, ServiceInfo, ServiceKey, ServiceLeftOut,
    ServiceLeftReason, ServiceLink, ServiceProgress, ServiceProgressNote, ServiceProgressSent,
    ServiceStateChange, ServiceSyncPreview, ServiceSyncReport, progress_percent, same_review,
    same_review_on_service,
};
pub use smart::{
    RuleState, SmartCondition, SmartField, SmartMatch, SmartPreview, SmartRule, SmartRules,
    SmartShelf, SmartValue,
};
pub use stats::{
    Day, FINISHED_SHOWN, FinishedBook, ReadingStats, ReviewAuthors, ReviewBook, ReviewCard,
    ReviewTeaser, STREAK_SECONDS, ShelfMonth, StatsBar, StatsQuery, StatsRange, StatsScope, Streak,
    TOP_ENTRIES, TopEntry, TopLists, YearReview,
};
pub use sync_notice::SyncNotice;
pub use time_fmt::{Timestamp, local_offset};
pub use toc::TocEntry;
pub use update::{UpdateKind, UpdateNotice};
pub use voice::{BookVoice, VoiceSource};
pub use words::{MyWords, SavedWord, WordBook, WordBookInfo, WordGroup, word_key};

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
