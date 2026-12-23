//! The layouts of the Kobo device database that Readwyn knows, and the check before a
//! write (`docs/information/kobo.md`, "Writes to the Kobo database").
//!
//! The firmware records the version of the database in `DbVersion.version` and upgrades
//! the database step by step. Readwyn reads and writes the databases of versions
//! [`OLDEST_VERSION`] (firmware 3.19) to [`NEWEST_VERSION`] (firmware 6.0), the Kobo-made
//! Tolino firmware 5.x included. Before a write, [`Layout::check`] compares the version
//! and the columns of each table that Readwyn reads or writes with the layout of that
//! version. If they differ, Readwyn writes nothing.
//!
//! The data of this module is Readwyn's own description of the layouts of the private note
//! `kobo-database.md`: for each column, the first and the last database version that has
//! it. The test fixtures keep a separate description
//! (`crates/ryn-fixtures/src/kobo_layouts.rs`), so that a mistake in one of them shows in
//! the tests.
//!
//! Each rule of the Kobo code that depends on the firmware holds for every supported
//! version. The tests run each read and each write against the layout of each database
//! version that a known firmware writes, and against the layouts of the upgrade paths
//! (`crates/ryn-kobo/tests/checks/layout_every_database_version.rs`).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;
use rusqlite::types::Value;
use ryn_api::{DeviceFeature, UnavailableFeature};
use ryn_text::text;

/// The oldest database version that Readwyn writes: firmware 3.19, the last firmware of
/// the Kobo Mini.
pub const OLDEST_VERSION: i64 = 126;
/// The newest database version that Readwyn writes: firmware 6.0.
pub const NEWEST_VERSION: i64 = 222;

/// A column: its name, and the first and the last database version that has it.
type Column = (&'static str, i64, i64);

const N: i64 = NEWEST_VERSION;

// Not UI text: the names of the columns of the device database.
const CONTENT: &[Column] = &[
    ("ContentID", 1, N),
    ("ContentType", 1, N),
    ("MimeType", 1, N),
    ("BookID", 1, N),
    ("BookTitle", 1, N),
    ("ImageId", 1, N),
    ("Title", 1, N),
    ("Attribution", 1, N),
    ("Description", 1, N),
    ("DateCreated", 1, N),
    ("ShortCoverKey", 1, N),
    ("adobe_location", 1, N),
    ("Publisher", 1, N),
    ("IsEncrypted", 1, N),
    ("DateLastRead", 1, N),
    ("FirstTimeReading", 1, N),
    ("ChapterIDBookmarked", 1, N),
    ("ParagraphBookmarked", 1, N),
    ("BookmarkWordOffset", 1, N),
    ("NumShortcovers", 1, N),
    ("VolumeIndex", 1, N),
    ("___NumPages", 1, N),
    ("ReadStatus", 1, N),
    ("___SyncTime", 1, N),
    ("___UserID", 1, N),
    ("PublicationId", 6, N),
    ("___FileOffset", 8, N),
    ("___FileSize", 8, N),
    ("___PercentRead", 8, N),
    ("___ExpirationStatus", 8, N),
    ("FavouritesIndex", 14, N),
    ("Accessibility", 16, N),
    ("ContentURL", 20, N),
    ("Language", 23, N),
    ("BookshelfTags", 26, N),
    ("IsDownloaded", 33, N),
    ("FeedbackType", 40, N),
    ("AverageRating", 40, N),
    ("Depth", 42, N),
    ("PageProgressDirection", 44, N),
    ("InWishlist", 45, N),
    ("ISBN", 46, N),
    ("WishlistedDate", 47, N),
    ("FeedbackTypeSynced", 50, N),
    ("IsSocialEnabled", 54, N),
    ("EpubType", 55, N),
    ("Monetization", 61, N),
    ("ExternalId", 63, N),
    ("Series", 64, N),
    ("SeriesNumber", 64, N),
    ("Subtitle", 64, N),
    ("WordCount", 66, N),
    ("Fallback", 69, N),
    ("RestOfBookEstimate", 76, N),
    ("CurrentChapterEstimate", 77, N),
    ("CurrentChapterProgress", 77, N),
    ("PocketStatus", 83, N),
    ("UnsyncedPocketChanges", 83, N),
    ("ImageUrl", 83, N),
    ("DateAdded", 83, N),
    ("WorkId", 87, N),
    ("Properties", 90, N),
    ("RenditionSpread", 93, N),
    ("RatingCount", 111, N),
    ("ReviewsSyncDate", 112, N),
    ("MediaOverlay", 115, N),
    ("MediaOverlayType", 115, N),
    ("RedirectPreviewUrl", 126, N),
    ("PreviewFileSize", 126, N),
    ("EntitlementId", 126, N),
    ("CrossRevisionId", 126, N),
    ("DownloadUrl", 126, N),
    ("ReadStateSynced", 126, N),
    ("TimesStartedReading", 126, N),
    ("TimeSpentReading", 126, N),
    ("LastTimeStartedReading", 126, N),
    ("LastTimeFinishedReading", 126, N),
    ("ApplicableSubscriptions", 127, N),
    ("ExternalIds", 128, N),
    ("PurchaseRevisionId", 131, N),
    ("SeriesID", 136, N),
    ("SeriesNumberFloat", 136, N),
    ("AdobeLoanExpiration", 140, N),
    ("HideFromHomePage", 141, N),
    ("IsInternetArchive", 142, N),
    ("titleKana", 143, N),
    ("subtitleKana", 143, N),
    ("seriesKana", 143, N),
    ("attributionKana", 143, N),
    ("publisherKana", 143, N),
    ("IsPurchaseable", 146, N),
    ("IsSupported", 146, N),
    ("AnnotationsSyncToken", 153, N),
    ("DateModified", 163, N),
    ("StorePages", 167, N),
    ("StoreWordCount", 167, N),
    ("StoreTimeToReadLowerEstimate", 167, N),
    ("StoreTimeToReadUpperEstimate", 167, N),
    ("Duration", 167, N),
    ("IsAbridged", 167, N),
    ("SyncConflictType", 173, N),
    ("isLcpEpub", 177, N),
    ("familySharing", 182, N),
    ("familySharingRelation", 182, N),
    ("subscriptionType", 182, N),
    ("metaDataJson", 185, N),
    ("isAdobeDrm", 187, N),
    ("IsTextToSpeechAllowed", 202, N),
    ("imageMetaDataJson", 203, N),
    ("parserUsed", 209, N),
    ("CloudSyncStatus", 213, N),
    ("KoboCloudVersion", 216, N),
];

// Not UI text: the names of the columns of the device database.
const BOOKMARK: &[Column] = &[
    ("BookmarkID", 11, N),
    ("VolumeID", 11, N),
    ("ContentID", 11, N),
    ("StartContainerPath", 11, N),
    ("StartContainerChildIndex", 11, N),
    ("StartOffset", 11, N),
    ("EndContainerPath", 11, N),
    ("EndContainerChildIndex", 11, N),
    ("EndOffset", 11, N),
    ("Text", 11, N),
    ("Annotation", 11, N),
    ("ExtraAnnotationData", 11, N),
    ("DateCreated", 11, N),
    ("ChapterProgress", 13, N),
    ("Hidden", 13, N),
    ("Version", 28, N),
    ("DateModified", 28, N),
    ("Creator", 38, N),
    ("UUID", 38, N),
    ("UserID", 98, N),
    ("SyncTime", 98, N),
    ("Published", 100, N),
    ("ContextString", 161, N),
    ("Type", 164, N),
    ("Color", 175, N),
    ("markupJson", 189, N),
];

// Not UI text: the names of the columns of the device database.
const RATINGS: &[Column] = &[
    ("ContentID", 39, N),
    ("Rating", 39, N),
    ("Review", 39, N),
    ("UserID", 39, 47),
    ("DateModified", 39, N),
];

// Not UI text: the names of the columns of the device database.
const WORD_LIST: &[Column] = &[
    ("Text", 133, N),
    ("VolumeId", 133, N),
    ("DictSuffix", 133, N),
    ("DateCreated", 138, N),
];

// Not UI text: the names of the columns of the device database.
const SHELF: &[Column] = &[
    ("CreationDate", 51, N),
    ("Id", 51, N),
    ("InternalName", 51, N),
    ("LastModified", 51, N),
    ("Name", 51, N),
    ("Type", 51, N),
    ("_IsDeleted", 51, N),
    ("_IsVisible", 51, N),
    ("_IsSynced", 51, N),
    ("_SyncTime", 128, N),
    ("LastAccessed", 139, N),
];

// Not UI text: the names of the columns of the device database.
const SHELF_CONTENT: &[Column] = &[
    ("ShelfName", 51, N),
    ("ContentId", 51, N),
    ("DateModified", 51, N),
    ("_IsDeleted", 51, N),
    ("_IsSynced", 51, N),
];

// Not UI text: the names of the columns of the device database.
const USER: &[Column] = &[
    ("UserID", 1, N),
    ("UserKey", 1, N),
    ("UserDisplayName", 1, N),
    ("UserEmail", 1, N),
    ("___DeviceID", 1, N),
    ("FacebookAuthToken", 67, N),
    ("HasMadePurchase", 67, N),
    ("IsOneStoreAccount", 81, N),
    ("IsChildAccount", 81, N),
    ("RefreshToken", 114, N),
    ("AuthToken", 116, N),
    ("AuthType", 116, N),
    ("Loyalty", 120, N),
    ("IsLibraryMigrated", 126, N),
    ("SyncContinuationToken", 126, N),
    ("Subscription", 127, N),
    ("LibrarySyncType", 128, N),
    ("LibrarySyncTime", 128, N),
    ("SyncTokenAppVersion", 131, N),
    ("Storefront", 148, N),
    ("NewUserPromoCurrency", 149, N),
    ("NewUserPromoValue", 149, N),
    ("KoboAccessToken", 152, N),
    ("KoboAccessTokenExpiry", 152, N),
    ("AnnotationsSyncToken", 153, N),
    ("PrivacyPermissions", 160, N),
    ("AnnotationsMigrated", 162, N),
    ("NotebookSyncTime", 173, N),
    ("NotebookSyncToken", 173, N),
    ("StackSubscription", 210, N),
    ("DeviceRegistrationId", 211, N),
];

/// The tables that Readwyn reads or writes: the name, the first database version that
/// has the table, and its columns.
// Not UI text: the names of the tables of the device database.
const TABLES: [(&str, i64, &[Column]); 7] = [
    ("content", 1, CONTENT),
    ("Bookmark", 11, BOOKMARK),
    ("ratings", 39, RATINGS),
    ("Shelf", 51, SHELF),
    ("ShelfContent", 51, SHELF_CONTENT),
    ("WordList", 133, WORD_LIST),
    ("user", 1, USER),
];

/// Columns that one upgrade path of the firmware never added. A database of such a path
/// lacks every column of the group, also after later upgrades; a database of the other
/// paths has every column of it.
struct PathVariant {
    first: i64,
    last: i64,
    columns: &'static [(&'static str, &'static str)],
}

/// Firmware 3.19 has its own step 126. A Kobo that ran it keeps none of the columns of
/// the step 126 of firmware 4.0. Firmware 5.x and 6.0 make a new database, so the path
/// ends at version 176.
const STEP_126_OF_3_19: PathVariant = PathVariant {
    first: 126,
    last: 176,
    // Not UI text: the names of the tables and the columns of the device database.
    columns: &[
        ("content", "RedirectPreviewUrl"),
        ("content", "PreviewFileSize"),
        ("content", "EntitlementId"),
        ("content", "CrossRevisionId"),
        ("content", "DownloadUrl"),
        ("content", "ReadStateSynced"),
        ("content", "TimesStartedReading"),
        ("content", "TimeSpentReading"),
        ("content", "LastTimeStartedReading"),
        ("content", "LastTimeFinishedReading"),
        ("user", "IsLibraryMigrated"),
        ("user", "SyncContinuationToken"),
    ],
};

/// Step 98 of firmware 3.4.1 adds `Bookmark.UserID` without `Bookmark.SyncTime`.
const STEP_98_OF_3_4_1: PathVariant = PathVariant {
    first: 99,
    last: 176,
    // Not UI text: the names of a table and a column of the device database.
    columns: &[("Bookmark", "SyncTime")],
};

const VARIANTS: [&PathVariant; 2] = [&STEP_126_OF_3_19, &STEP_98_OF_3_4_1];

/// Columns that firmware 5.18 adds with a coded name, and that step 222 of firmware 6.0
/// renames: the table, the plain name, the coded name, and the versions that can have the
/// coded name.
// Not UI text: the names of the tables and the columns of the device database.
const CODED_NAMES: [(&str, &str, &str, i64, i64); 3] = [
    (
        "content",
        "CloudSyncStatus",
        "_67f0b77817466bce_Status",
        213,
        221,
    ),
    (
        "content",
        "KoboCloudVersion",
        "_2b8c1dda4abddd25_Version",
        216,
        221,
    ),
    ("user", "StackSubscription", "_14d35ff1c5b210b5_", 210, 221),
];

/// Why Readwyn does not write to a device database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutProblem {
    /// `DbVersion` has no number.
    NoVersion,
    /// A database of a firmware older than 3.19.
    TooOld(i64),
    /// A database of a firmware newer than 6.0 that Readwyn does not know.
    TooNew(i64),
    /// The columns of a table differ from the layout of the version.
    Table { version: i64, table: &'static str },
}

impl LayoutProblem {
    /// The reason that the user sees: one sentence for the error of the write and for
    /// the list "Not available on this Kobo" of the Sync screen.
    pub fn reason(&self) -> String {
        match self {
            LayoutProblem::NoVersion => text!("kobo-layout-no-version").to_owned(),
            LayoutProblem::TooOld(version) => text!("kobo-layout-too-old", version = *version),
            LayoutProblem::TooNew(version) => text!("kobo-layout-too-new", version = *version),
            LayoutProblem::Table { version, table } => {
                text!("kobo-layout-table", table = *table, version = *version)
            }
        }
    }
}

/// The version and the columns of the tables that Readwyn uses, as a device database has
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// `DbVersion.version`, as the firmware reads it: the value of the first row as an
    /// integer. `None` if the table, its row, or the number is missing.
    pub version: Option<i64>,
    /// The columns of each table of [`TABLES`], in lower case (SQLite compares the names
    /// without case). A table that the database does not have is missing.
    tables: BTreeMap<&'static str, BTreeSet<String>>,
}

impl Layout {
    pub fn read(conn: &Connection) -> rusqlite::Result<Layout> {
        let mut tables = BTreeMap::new();
        for (table, _, _) in TABLES {
            let columns = columns_of(conn, table)?;
            if !columns.is_empty() {
                tables.insert(table, columns);
            }
        }
        let has_version = !columns_of(conn, "DbVersion")?.is_empty();
        let version = if has_version {
            let mut stmt = conn.prepare("SELECT version FROM DbVersion LIMIT 1")?;
            let mut rows = stmt.query([])?;
            match rows.next()? {
                Some(row) => match row.get::<_, Value>(0)? {
                    Value::Integer(n) => Some(n),
                    Value::Text(text) => text.trim().parse().ok(),
                    _ => None,
                },
                None => None,
            }
        } else {
            None
        };
        Ok(Layout { version, tables })
    }

    /// True if the database has the table.
    pub fn has_table(&self, table: &str) -> bool {
        self.tables
            .keys()
            .any(|name| name.eq_ignore_ascii_case(table))
    }

    /// True if the database has the column of the table.
    pub fn has(&self, table: &str, column: &str) -> bool {
        self.tables
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(table))
            .is_some_and(|(_, columns)| columns.contains(&column.to_ascii_lowercase()))
    }

    /// `Ok` if Readwyn knows this layout: the version is one that Readwyn writes, and
    /// each table that Readwyn reads or writes has the columns of that version, with the
    /// known differences of the upgrade paths ([`VARIANTS`], [`CODED_NAMES`]).
    pub fn check(&self) -> Result<(), LayoutProblem> {
        let version = self.version.ok_or(LayoutProblem::NoVersion)?;
        if version < OLDEST_VERSION {
            return Err(LayoutProblem::TooOld(version));
        }
        if version > NEWEST_VERSION {
            return Err(LayoutProblem::TooNew(version));
        }
        // The columns that the upgrade path of this database never added.
        let mut left_out: BTreeSet<(&str, String)> = BTreeSet::new();
        for variant in VARIANTS {
            if !(variant.first..=variant.last).contains(&version) {
                continue;
            }
            let present = variant
                .columns
                .iter()
                .filter(|(table, column)| self.has(table, column))
                .count();
            if present == 0 {
                left_out.extend(
                    variant
                        .columns
                        .iter()
                        .map(|(table, column)| (*table, column.to_ascii_lowercase())),
                );
            } else if present < variant.columns.len() {
                let table = variant.columns[0].0;
                return Err(LayoutProblem::Table { version, table });
            }
        }
        for (table, first, columns) in TABLES {
            let empty = BTreeSet::new();
            let actual = self.tables.get(table).unwrap_or(&empty);
            let mut expected: BTreeSet<String> = if version < first {
                BTreeSet::new()
            } else {
                columns
                    .iter()
                    .filter(|(_, from, to)| (*from..=*to).contains(&version))
                    .map(|(name, _, _)| name.to_ascii_lowercase())
                    .filter(|name| !left_out.contains(&(table, name.clone())))
                    .collect()
            };
            for (coded_table, plain, coded, from, to) in CODED_NAMES {
                let (plain, coded) = (plain.to_ascii_lowercase(), coded.to_ascii_lowercase());
                if coded_table == table
                    && (from..=to).contains(&version)
                    && actual.contains(&coded)
                    && expected.remove(&plain)
                {
                    expected.insert(coded);
                }
            }
            if *actual != expected {
                return Err(LayoutProblem::Table { version, table });
            }
        }
        Ok(())
    }
}

impl crate::KoboDevice {
    /// The parts of e-reader support that this Kobo lacks, with the reasons. The Sync
    /// screen lists them, and the review has no rows of them.
    ///
    /// - A layout that Readwyn does not know ([`Layout::check`]) takes every part of
    ///   Readwyn → Device: Readwyn writes nothing to such a database.
    /// - A database without `Bookmark.Color` (database versions before 175: the 4.38 line
    ///   and older) has no highlight colours.
    /// - A database without `content.TimeSpentReading` (a Kobo that ran firmware 3.19) has
    ///   no time read.
    /// - A database without `WordList` (before firmware 4.3) has no My Words.
    ///
    /// A device whose database cannot be read lacks nothing here: the read of the sync
    /// names that error.
    pub fn unavailable(&self) -> Vec<UnavailableFeature> {
        let Ok(layout) = self.layout() else {
            return Vec::new();
        };
        let item = |feature, reason: String| UnavailableFeature { feature, reason };
        let mut out = Vec::new();
        // Not UI text: the names of a table and a column of the device database.
        if !layout.has("content", "TimeSpentReading") {
            out.push(item(
                DeviceFeature::TimeSpent,
                text!("kobo-lacks-time").to_owned(),
            ));
        }
        // Not UI text: the names of a table and a column of the device database.
        if !layout.has("Bookmark", "Color") {
            out.push(item(
                DeviceFeature::HighlightColors,
                text!("kobo-lacks-colours").to_owned(),
            ));
        }
        // Not UI text: the name of a table of the device database.
        let words = layout.has_table("WordList");
        if !words {
            out.push(item(
                DeviceFeature::MyWords,
                text!("kobo-lacks-words").to_owned(),
            ));
        }
        // Not UI text: the names of the tables of the device database.
        let shelves = layout.has_table("Shelf") && layout.has_table("ShelfContent");
        if !shelves {
            out.push(item(
                DeviceFeature::Collections,
                text!("kobo-lacks-collections").to_owned(),
            ));
        }
        if let Err(problem) = layout.check() {
            let reason = problem.reason();
            let mut to_device = vec![
                DeviceFeature::ProgressToDevice,
                DeviceFeature::ReadingToDevice,
                DeviceFeature::HighlightsToDevice,
            ];
            if words {
                to_device.push(DeviceFeature::MyWordsToDevice);
            }
            if shelves {
                to_device.push(DeviceFeature::CollectionsToDevice);
            }
            out.extend(to_device.into_iter().map(|f| item(f, reason.clone())));
        }
        out
    }
}

/// The column names of a table in lower case. Empty if the database has no such table.
fn columns_of(conn: &Connection, table: &str) -> rusqlite::Result<BTreeSet<String>> {
    conn.prepare("SELECT name FROM pragma_table_info(?1)")?
        .query_map([table], |r| r.get::<_, String>(0))?
        .map(|name| name.map(|n| n.to_ascii_lowercase()))
        .collect()
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
