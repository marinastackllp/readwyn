//! The layouts of the Kobo device database, as test data: the tables that Readwyn reads
//! and writes, at each database version (`DbVersion.version`).
//!
//! The data follows the private note `kobo-database.md`: for each column, its declared
//! type, NOT NULL, the default, the place in the primary key, and the first and the last
//! database version that has it. The production
//! code keeps its own description of the same layouts (`crates/ryn-kobo/src/layout.rs`).
//! The two descriptions are separate on purpose: a mistake in one of them shows as a
//! failed test.

use rusqlite::Connection;

/// The database versions that a known Kobo or Tolino firmware writes, from 126
/// (firmware 3.19, the last firmware of the Kobo Mini) to 222 (firmware 6.0).
pub const FIRMWARE_DATABASE_VERSIONS: [u32; 42] = [
    126, 129, 131, 136, 137, 141, 142, 143, 146, 147, 149, 152, 153, 156, 157, 158, 159, 160, 161,
    162, 163, 165, 166, 168, 170, 171, 174, 175, 176, 188, 189, 190, 191, 193, 195, 196, 200, 201,
    205, 207, 220, 222,
];

/// The default text of a column that the firmware fills with its "zero date".
const ZERO_DATE: &str = "'0000-00-00T00:00:00.000'";

/// One column of a table at a range of database versions.
#[derive(Debug, Clone, Copy)]
struct Field {
    name: &'static str,
    /// The declared type; empty for a column without a type.
    decl: &'static str,
    not_null: bool,
    /// The default as SQL text, for example `-1` or `'false'`.
    default: Option<&'static str>,
    /// The place in the primary key: 1 for the first column of the key.
    key: u8,
    first: u32,
    last: u32,
}

const END: u32 = 222;

const fn f(name: &'static str, decl: &'static str, first: u32) -> Field {
    Field {
        name,
        decl,
        not_null: false,
        default: None,
        key: 0,
        first,
        last: END,
    }
}

impl Field {
    const fn nn(mut self) -> Field {
        self.not_null = true;
        self
    }

    const fn default(mut self, value: &'static str) -> Field {
        self.default = Some(value);
        self
    }

    const fn key(mut self, place: u8) -> Field {
        self.key = place;
        self
    }

    const fn until(mut self, last: u32) -> Field {
        self.last = last;
        self
    }
}

const DB_VERSION: &[Field] = &[f("version", "INTEGER", 1).nn().key(1)];

const CONTENT: &[Field] = &[
    f("ContentID", "TEXT", 1).nn().key(1),
    f("ContentType", "TEXT", 1).nn(),
    f("MimeType", "TEXT", 1).nn(),
    f("BookID", "TEXT", 1),
    f("BookTitle", "TEXT", 1),
    f("ImageId", "TEXT", 1),
    f("Title", "TEXT COLLATE NOCASE", 1),
    f("Attribution", "TEXT COLLATE NOCASE", 1),
    f("Description", "TEXT", 1),
    f("DateCreated", "TEXT", 1),
    f("ShortCoverKey", "TEXT", 1),
    f("adobe_location", "TEXT", 1),
    f("Publisher", "TEXT", 1),
    f("IsEncrypted", "BOOL", 1),
    f("DateLastRead", "TEXT", 1),
    f("FirstTimeReading", "BOOL", 1),
    f("ChapterIDBookmarked", "TEXT", 1),
    f("ParagraphBookmarked", "INTEGER", 1),
    f("BookmarkWordOffset", "INTEGER", 1),
    f("NumShortcovers", "INTEGER", 1),
    f("VolumeIndex", "INTEGER", 1),
    f("___NumPages", "INTEGER", 1),
    f("ReadStatus", "INTEGER", 1),
    f("___SyncTime", "TEXT", 1),
    f("___UserID", "TEXT", 1).nn(),
    f("PublicationId", "TEXT", 6),
    f("___FileOffset", "INTEGER", 8),
    f("___FileSize", "INTEGER", 8),
    f("___PercentRead", "INTEGER", 8),
    f("___ExpirationStatus", "INTEGER", 8),
    f("FavouritesIndex", "", 14).nn().default("-1"),
    f("Accessibility", "INTEGER", 16).default("1"),
    f("ContentURL", "TEXT", 20),
    f("Language", "TEXT", 23),
    f("BookshelfTags", "TEXT", 26),
    f("IsDownloaded", "BIT", 33).nn().default("1"),
    f("FeedbackType", "INTEGER", 40).default("0"),
    f("AverageRating", "INTEGER", 40).default("0"),
    f("Depth", "INTEGER", 42),
    f("PageProgressDirection", "TEXT", 44),
    f("InWishlist", "BOOL", 45).nn().default("FALSE"),
    f("ISBN", "TEXT", 46),
    f("WishlistedDate", "TEXT", 47).default(ZERO_DATE),
    f("FeedbackTypeSynced", "INTEGER", 50).default("0"),
    f("IsSocialEnabled", "BOOL", 54).nn().default("TRUE"),
    f("EpubType", "INT", 55).nn().default("-1"),
    f("Monetization", "INTEGER", 61).default("2"),
    f("ExternalId", "TEXT", 63),
    f("Series", "TEXT", 64),
    f("SeriesNumber", "TEXT", 64),
    f("Subtitle", "TEXT", 64),
    f("WordCount", "INTEGER", 66).default("-1"),
    f("Fallback", "TEXT", 69),
    f("RestOfBookEstimate", "INTEGER", 76),
    f("CurrentChapterEstimate", "INTEGER", 77),
    f("CurrentChapterProgress", "FLOAT", 77),
    f("PocketStatus", "INTEGER", 83).default("0"),
    f("UnsyncedPocketChanges", "TEXT", 83),
    f("ImageUrl", "TEXT", 83),
    f("DateAdded", "TEXT", 83),
    f("WorkId", "TEXT", 87),
    f("Properties", "TEXT", 90),
    f("RenditionSpread", "TEXT", 93),
    f("RatingCount", "INTEGER", 111).default("0"),
    f("ReviewsSyncDate", "TEXT", 112),
    f("MediaOverlay", "TEXT", 115),
    f("MediaOverlayType", "TEXT", 115),
    // Step 126 of firmware 4.0 and later; a database that firmware 3.19 took to version
    // 126 has none of these ten columns ([`KoboLayout::upgraded_from_3_19`]).
    f("RedirectPreviewUrl", "TEXT", 126),
    f("PreviewFileSize", "INTEGER", 126),
    f("EntitlementId", "TEXT", 126),
    f("CrossRevisionId", "TEXT", 126),
    f("DownloadUrl", "TEXT", 126),
    f("ReadStateSynced", "BIT", 126).nn().default("false"),
    f("TimesStartedReading", "INTEGER", 126),
    f("TimeSpentReading", "INTEGER", 126),
    f("LastTimeStartedReading", "TEXT", 126),
    f("LastTimeFinishedReading", "TEXT", 126),
    f("ApplicableSubscriptions", "TEXT", 127),
    f("ExternalIds", "TEXT", 128),
    f("PurchaseRevisionId", "TEXT", 131),
    f("SeriesID", "TEXT", 136),
    f("SeriesNumberFloat", "REAL", 136),
    f("AdobeLoanExpiration", "TEXT", 140),
    f("HideFromHomePage", "bit", 141),
    f("IsInternetArchive", "BOOL", 142).nn().default("FALSE"),
    f("titleKana", "TEXT", 143),
    f("subtitleKana", "TEXT", 143),
    f("seriesKana", "TEXT", 143),
    f("attributionKana", "TEXT", 143),
    f("publisherKana", "TEXT", 143),
    f("IsPurchaseable", "BOOL", 146).default("TRUE"),
    f("IsSupported", "BOOL", 146).default("TRUE"),
    f("AnnotationsSyncToken", "TEXT", 153),
    f("DateModified", "TEXT", 163).default(ZERO_DATE),
    f("StorePages", "INTEGER", 167).default("0"),
    f("StoreWordCount", "INTEGER", 167).default("0"),
    f("StoreTimeToReadLowerEstimate", "INTEGER", 167).default("0"),
    f("StoreTimeToReadUpperEstimate", "INTEGER", 167).default("0"),
    f("Duration", "INTEGER", 167).default("0"),
    f("IsAbridged", "BOOL", 167).default("NULL"),
    f("SyncConflictType", "INTEGER", 173).default("0"),
    f("isLcpEpub", "BOOL", 177).nn().default("FALSE"),
    f("familySharing", "INTEGER", 182).default("0"),
    f("familySharingRelation", "TEXT", 182).default("NULL"),
    f("subscriptionType", "INTEGER", 182).default("-1"),
    f("metaDataJson", "TEXT", 185),
    f("isAdobeDrm", "BOOL", 187).nn().default("FALSE"),
    f("IsTextToSpeechAllowed", "INTEGER", 202).default("1"),
    f("imageMetaDataJson", "TEXT", 203),
    f("parserUsed", "INTEGER", 209),
    f("CloudSyncStatus", "INTEGER", 213).default("0"),
    f("KoboCloudVersion", "INTEGER", 216).default("1"),
];

const USER: &[Field] = &[
    f("UserID", "TEXT", 1).nn().key(1),
    f("UserKey", "TEXT", 1).nn(),
    f("UserDisplayName", "TEXT", 1),
    f("UserEmail", "TEXT", 1),
    f("___DeviceID", "TEXT", 1).nn().until(66),
    f("___DeviceID", "TEXT", 67),
    f("FacebookAuthToken", "TEXT", 67),
    f("HasMadePurchase", "BIT", 67).default("FALSE"),
    f("IsOneStoreAccount", "BIT", 81).default("FALSE"),
    f("IsChildAccount", "BIT", 81).default("FALSE"),
    f("RefreshToken", "TEXT", 114),
    f("AuthToken", "TEXT", 116),
    f("AuthType", "TEXT", 116),
    f("Loyalty", "BLOB", 120),
    // Step 126 of firmware 4.0 and later ([`KoboLayout::upgraded_from_3_19`]).
    f("IsLibraryMigrated", "BIT", 126).nn().default("true"),
    f("SyncContinuationToken", "TEXT", 126),
    f("Subscription", "INT", 127).nn().default("0"),
    f("LibrarySyncType", "TEXT", 128),
    f("LibrarySyncTime", "TEXT", 128),
    f("SyncTokenAppVersion", "TEXT", 131),
    f("Storefront", "TEXT", 148),
    f("NewUserPromoCurrency", "TEXT", 149),
    f("NewUserPromoValue", "REAL", 149).nn().default("-1.0"),
    f("KoboAccessToken", "TEXT", 152),
    f("KoboAccessTokenExpiry", "TEXT", 152),
    f("AnnotationsSyncToken", "TEXT", 153),
    f("PrivacyPermissions", "BLOB", 160),
    f("AnnotationsMigrated", "BIT", 162).nn().default("false"),
    f("NotebookSyncTime", "TEXT", 173),
    f("NotebookSyncToken", "TEXT", 173),
    f("StackSubscription", "INT", 210).nn().default("0"),
    f("DeviceRegistrationId", "TEXT", 211),
];

const BOOKMARK: &[Field] = &[
    f("BookmarkID", "TEXT", 11).nn().key(1),
    f("VolumeID", "TEXT", 11).nn(),
    f("ContentID", "TEXT", 11).nn(),
    f("StartContainerPath", "TEXT", 11).nn(),
    f("StartContainerChildIndex", "INTEGER", 11).nn(),
    f("StartOffset", "INTEGER", 11).nn(),
    f("EndContainerPath", "TEXT", 11).nn(),
    f("EndContainerChildIndex", "INTEGER", 11).nn(),
    f("EndOffset", "INTEGER", 11).nn(),
    f("Text", "TEXT", 11),
    f("Annotation", "TEXT", 11),
    f("ExtraAnnotationData", "BLOB", 11),
    f("DateCreated", "TEXT", 11),
    f("ChapterProgress", "REAL", 13).nn().default("0"),
    f("Hidden", "BOOL", 13).nn().default("0"),
    f("Version", "TEXT", 28),
    f("DateModified", "TEXT", 28),
    f("Creator", "TEXT", 38),
    f("UUID", "TEXT", 38),
    f("UserID", "TEXT", 98),
    // Step 98 of firmware 3.4.1 does not add it ([`KoboLayout::upgraded_by_3_4_1`]).
    f("SyncTime", "TEXT", 98),
    f("Published", "BIT", 100).default("false"),
    f("ContextString", "TEXT", 161),
    f("Type", "TEXT", 164),
    f("Color", "INTEGER", 175).default("0"),
    f("markupJson", "TEXT", 189),
];

const RATINGS: &[Field] = &[
    f("ContentID", "TEXT", 39).nn().key(1),
    f("Rating", "INTEGER", 39),
    f("Review", "TEXT", 39),
    f("UserID", "TEXT", 39).nn().key(2).until(47),
    f("DateModified", "TEXT", 39).nn(),
];

const SHELF: &[Field] = &[
    f("CreationDate", "TEXT", 51),
    f("Id", "TEXT", 51).until(64),
    f("Id", "TEXT", 65).key(1),
    f("InternalName", "TEXT", 51).key(1).until(64),
    f("InternalName", "TEXT", 65),
    f("LastModified", "TEXT", 51),
    f("Name", "TEXT", 51),
    f("Type", "TEXT", 51),
    f("_IsDeleted", "BOOL", 51),
    f("_IsVisible", "BOOL", 51),
    f("_IsSynced", "BOOL", 51),
    f("_SyncTime", "TEXT", 128),
    f("LastAccessed", "TEXT", 139),
];

const SHELF_CONTENT: &[Field] = &[
    f("ShelfName", "TEXT", 51).key(1),
    f("ContentId", "TEXT", 51).key(2),
    f("DateModified", "TEXT", 51),
    f("_IsDeleted", "BOOL", 51),
    f("_IsSynced", "BOOL", 51),
];

const WORD_LIST: &[Field] = &[
    f("Text", "TEXT", 133).key(1),
    f("VolumeId", "TEXT", 133),
    f("DictSuffix", "TEXT", 133),
    f("DateCreated", "TEXT", 138),
];

/// Each table: its name, the first database version that has it, and its columns.
const TABLES: [(&str, u32, &[Field]); 8] = [
    ("DbVersion", 1, DB_VERSION),
    ("content", 1, CONTENT),
    ("user", 1, USER),
    ("Bookmark", 11, BOOKMARK),
    ("ratings", 39, RATINGS),
    ("Shelf", 51, SHELF),
    ("ShelfContent", 51, SHELF_CONTENT),
    ("WordList", 133, WORD_LIST),
];

/// The columns of the step 126 of firmware 4.0 and later. A database that firmware 3.19
/// took to version 126 got another step 126 and keeps none of them, also after later
/// upgrades.
const STEP_126: [(&str, &str); 12] = [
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
];

/// The coded names of firmware 5.18 for three columns: the table, the plain name, and
/// the coded name. Step 222 of firmware 6.0 renames them to the plain names.
const CODED_NAMES: [(&str, &str, &str); 3] = [
    ("content", "CloudSyncStatus", "_67f0b77817466bce_Status"),
    ("content", "KoboCloudVersion", "_2b8c1dda4abddd25_Version"),
    ("user", "StackSubscription", "_14d35ff1c5b210b5_"),
];

/// The layout of one device database: its database version and the path that made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KoboLayout {
    pub version: u32,
    /// Firmware 3.19 took the database to version 126 with its own step 126, so the
    /// columns of the step 126 of firmware 4.0 are missing. Only for versions 126 to 176.
    pub upgraded_from_3_19: bool,
    /// Firmware 3.4.1 ran step 98 without `Bookmark.SyncTime`. Only for versions 99 to
    /// 176.
    pub upgraded_by_3_4_1: bool,
    /// Three columns have the coded names of firmware 5.18 (versions 210 to 221).
    pub coded_names: bool,
}

impl KoboLayout {
    /// The layout that a device of this database version has after the usual upgrades.
    /// A version from 210 to 221 has the coded names: only firmware 5.18 leaves a database
    /// at such a version.
    pub fn new(version: u32) -> KoboLayout {
        KoboLayout {
            version,
            upgraded_from_3_19: false,
            upgraded_by_3_4_1: false,
            coded_names: (210..=221).contains(&version),
        }
    }

    /// The layout of the database of the owner's Kobo Libra Colour (firmware 4.45.23792).
    pub fn owners_libra_colour() -> KoboLayout {
        KoboLayout::new(176)
    }

    fn skips(&self, table: &str, column: &str) -> bool {
        (self.upgraded_from_3_19 && STEP_126.contains(&(table, column)))
            || (self.upgraded_by_3_4_1 && table == "Bookmark" && column == "SyncTime")
    }

    fn name_of(&self, table: &str, column: &'static str) -> &'static str {
        if !self.coded_names {
            return column;
        }
        CODED_NAMES
            .iter()
            .find(|(t, plain, _)| *t == table && *plain == column)
            .map_or(column, |(_, _, coded)| coded)
    }

    /// True if the layout has the table.
    pub fn has_table(&self, table: &str) -> bool {
        TABLES
            .iter()
            .any(|(name, first, _)| *name == table && *first <= self.version)
    }

    /// True if the layout has the column.
    pub fn has_column(&self, table: &str, column: &str) -> bool {
        self.columns(table).iter().any(|c| c == column)
    }

    /// The column names of a table at this layout, in the order of the table. Empty if
    /// the layout has no such table.
    pub fn columns(&self, table: &str) -> Vec<String> {
        self.fields(table)
            .iter()
            .map(|field| self.name_of(table, field.name).to_owned())
            .collect()
    }

    fn fields(&self, table: &str) -> Vec<Field> {
        let Some((_, first, fields)) = TABLES.iter().find(|(name, _, _)| *name == table) else {
            return Vec::new();
        };
        if *first > self.version {
            return Vec::new();
        }
        fields
            .iter()
            .filter(|field| field.first <= self.version && self.version <= field.last)
            .filter(|field| !self.skips(table, field.name))
            .copied()
            .collect()
    }

    /// The `CREATE TABLE` statement of a table at this layout.
    fn create(&self, table: &str) -> Option<String> {
        let fields = self.fields(table);
        if fields.is_empty() {
            return None;
        }
        let mut parts: Vec<String> = fields
            .iter()
            .map(|field| {
                let mut part = format!("\"{}\"", self.name_of(table, field.name));
                if !field.decl.is_empty() {
                    part.push(' ');
                    part.push_str(field.decl);
                }
                if field.not_null {
                    part.push_str(" NOT NULL");
                }
                if let Some(default) = field.default {
                    part.push_str(" DEFAULT ");
                    part.push_str(default);
                }
                part
            })
            .collect();
        let mut key: Vec<&Field> = fields.iter().filter(|field| field.key > 0).collect();
        key.sort_by_key(|field| field.key);
        if !key.is_empty() {
            let names: Vec<String> = key
                .iter()
                .map(|field| format!("\"{}\"", self.name_of(table, field.name)))
                .collect();
            parts.push(format!("PRIMARY KEY ({})", names.join(", ")));
        }
        Some(format!("CREATE TABLE \"{table}\" ({})", parts.join(", ")))
    }

    /// Creates the tables of this layout that Readwyn uses, and `DbVersion` with the
    /// version, in an empty database.
    pub fn create_tables(&self, conn: &Connection) {
        for (table, _, _) in TABLES {
            if let Some(sql) = self.create(table) {
                conn.execute_batch(&sql).unwrap();
            }
        }
        conn.execute(
            "INSERT INTO DbVersion (version) VALUES (?1)",
            [self.version],
        )
        .unwrap();
    }
}

#[cfg(test)]
#[path = "kobo_layouts_tests.rs"]
mod tests;
