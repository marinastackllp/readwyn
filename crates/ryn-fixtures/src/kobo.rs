//! A builder for a synthetic Kobo device: a mount folder with `.kobo/KoboReader.sqlite`.
//!
//! The database has the layout of one database version ([`KoboLayout`]): by default the
//! layout of the owner's Kobo Libra Colour (database version 176). [`write_device_at`]
//! makes the layout of any other version.

use std::fs;
use std::path::Path;

use rusqlite::{Connection, ToSql, params};

pub use crate::kobo_layouts::{FIRMWARE_DATABASE_VERSIONS, KoboLayout};

/// One book row of the Kobo `content` table.
#[derive(Debug, Clone)]
pub struct KoboBook {
    /// The path relative to the device root, for example `Books/Dune.epub`.
    pub path: String,
    pub title: String,
    pub attribution: String,
    /// 0 unread, 1 reading, 2 finished.
    pub read_status: i64,
    pub percent_read: i64,
    /// For example `2024-07-01T09:30:00Z`.
    pub date_last_read: Option<String>,
    pub time_spent_reading: i64,
    pub rest_of_book_estimate: i64,
    /// A rating of 1 to 5 stars and the time it was set.
    pub rating: Option<(i64, String)>,
    /// True if the book is on the SD card (`file:///mnt/sd/`).
    pub on_card: bool,
    /// Chapter files in reading order, each with its table-of-contents title, if any.
    pub chapters: Vec<(String, Option<String>)>,
    pub highlights: Vec<KoboHighlight>,
    /// The OPF folder of a KEPUB. Chapter IDs then read `<book>!<folder>!<file>`; with
    /// `None` they read `<book>!!<file>`.
    pub opf_folder: Option<String>,
    /// The book file. `None` writes a placeholder.
    pub file: Option<Vec<u8>>,
    /// Rows of the `WordList` table (My Words) of the book: the text and `DateCreated`,
    /// for example `("Perfunctory", "2026-01-09T20:47:22Z")`. `DictSuffix` is `-en`.
    pub words: Vec<(String, String)>,
    /// The collections (`Shelf` and `ShelfContent` rows) that hold the book.
    pub collections: Vec<String>,
}

/// One row of the Kobo `Bookmark` table.
#[derive(Debug, Clone)]
pub struct KoboHighlight {
    pub id: String,
    /// `highlight`, `note`, `dogear`, or `markup`. `None` writes NULL, as older firmware
    /// without the `Type` column would read.
    pub kind: Option<String>,
    /// The chapter file, with an optional `#anchor`.
    pub chapter: String,
    pub text: Option<String>,
    pub note: Option<String>,
    pub chapter_progress: f64,
    /// `DateCreated` has no time zone on a Kobo: `2025-03-30T11:15:15.102`.
    pub created: String,
    /// `DateModified` ends in `Z`: `2025-03-30T11:15:15Z`.
    pub modified: String,
    pub hidden: bool,
    /// The start span and the character offset in it, for example `("kobo.3.1", 0)`.
    /// `None` writes a made-up span.
    pub start: Option<(String, u32)>,
    pub end: Option<(String, u32)>,
    /// The `Color` value: 0 yellow, 1 pink, 2 blue, 3 green on a Kobo Libra Colour.
    pub color: i64,
}

impl KoboHighlight {
    pub fn new(id: &str, chapter: &str, text: &str, note: Option<&str>) -> KoboHighlight {
        KoboHighlight {
            id: id.to_owned(),
            kind: Some(if note.is_some() { "note" } else { "highlight" }.to_owned()),
            chapter: chapter.to_owned(),
            text: Some(text.to_owned()),
            note: note.map(str::to_owned),
            chapter_progress: 0.5,
            created: "2025-03-30T11:15:15.102".to_owned(),
            modified: "2025-03-30T11:15:15Z".to_owned(),
            hidden: false,
            start: None,
            end: None,
            color: 0,
        }
    }
}

impl KoboBook {
    pub fn new(path: &str, title: &str, attribution: &str) -> KoboBook {
        KoboBook {
            path: path.to_owned(),
            title: title.to_owned(),
            attribution: attribution.to_owned(),
            read_status: 0,
            percent_read: 0,
            date_last_read: None,
            time_spent_reading: 0,
            rest_of_book_estimate: 0,
            rating: None,
            on_card: false,
            chapters: Vec::new(),
            highlights: Vec::new(),
            opf_folder: None,
            file: None,
            words: Vec::new(),
            collections: Vec::new(),
        }
    }

    /// The book path as chapter IDs and bookmark chapter IDs use it: without `file://`.
    pub fn chapter_prefix(&self) -> String {
        let root = if self.on_card { "sd" } else { "onboard" };
        format!("/mnt/{root}/{}", self.path)
    }

    pub fn content_id(&self) -> String {
        let root = if self.on_card { "sd" } else { "onboard" };
        format!("file:///mnt/{root}/{}", self.path)
    }
}

/// True if the table of the database has the column.
fn has_column(conn: &Connection, table: &str, column: &str) -> bool {
    conn.prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .any(|name| name.is_ok_and(|name| name == column))
}

/// Inserts a row with the values of the columns that the table has. The other columns
/// get their defaults. A layout without the table gets no row.
fn insert(conn: &Connection, table: &str, values: &[(&str, &dyn ToSql)]) {
    let present: Vec<&(&str, &dyn ToSql)> = values
        .iter()
        .filter(|(column, _)| has_column(conn, table, column))
        .collect();
    if present.is_empty() {
        return;
    }
    let names: Vec<String> = present.iter().map(|(c, _)| format!("\"{c}\"")).collect();
    let marks: Vec<String> = (1..=present.len()).map(|n| format!("?{n}")).collect();
    let params: Vec<&dyn ToSql> = present.iter().map(|(_, v)| *v).collect();
    conn.execute(
        &format!(
            "INSERT INTO \"{table}\" ({}) VALUES ({})",
            names.join(", "),
            marks.join(", ")
        ),
        params.as_slice(),
    )
    .unwrap();
}

/// Adds a row to the device's `WordList` table, for example a word whose book is not on
/// the device. A layout without `DateCreated` gets the row without it.
pub fn add_word(mount: &Path, text: &str, volume_id: &str, dict_suffix: &str, created: &str) {
    let conn = Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
    insert(
        &conn,
        "WordList",
        &[
            ("Text", &text),
            ("VolumeId", &volume_id),
            ("DictSuffix", &dict_suffix),
            ("DateCreated", &created),
        ],
    );
}

/// Adds a collection (a `Shelf` row) if the device has none of that name.
fn add_collection(conn: &Connection, name: &str) {
    let exists: i64 = conn
        .query_row("SELECT COUNT(*) FROM Shelf WHERE Name = ?1", [name], |r| {
            r.get(0)
        })
        .unwrap();
    if exists > 0 {
        return;
    }
    let date = "2026-01-09T20:47:22Z";
    insert(
        conn,
        "Shelf",
        &[
            ("CreationDate", &date),
            ("Id", &name),
            ("InternalName", &name),
            ("LastModified", &date),
            ("Name", &name),
            ("Type", &"UserTag"),
            ("_IsDeleted", &"false"),
            ("_IsVisible", &"true"),
            ("_IsSynced", &"true"),
        ],
    );
}

pub fn add_empty_collection(mount: &Path, name: &str) {
    let conn = Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
    add_collection(&conn, name);
}

/// Drops the collection tables. No firmware of database version 51 or later has such a
/// database; a reader must still not fail on it.
pub fn drop_collections(mount: &Path) {
    let conn = Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute_batch("DROP TABLE Shelf; DROP TABLE ShelfContent;")
        .unwrap();
}

/// `span#kobo\.3\.1`: the container path that a Kobo writes for a span.
fn span_path(span: &Option<(String, u32)>, n: usize, made_up: usize) -> String {
    let id = span
        .as_ref()
        .map(|(id, _)| id.clone())
        .unwrap_or_else(|| format!("kobo.{}.{made_up}", n + 1));
    format!("span#{}", id.replace('.', "\\."))
}

/// Writes a device at `mount`, with the database layout of the owner's Kobo Libra Colour
/// (database version 176). The book files are written as small placeholder files.
pub fn write_device(mount: &Path, books: &[KoboBook]) {
    write_device_at(mount, books, &KoboLayout::owners_libra_colour());
}

/// Writes a device at `mount` whose database has the layout `layout`. A value of a book
/// whose column the layout lacks is not written: `TimeSpentReading` before step 126 of
/// firmware 4.0, `Type` before database version 164, `Color` before 175, the words before
/// 133. The book files are written as small placeholder files.
pub fn write_device_at(mount: &Path, books: &[KoboBook], layout: &KoboLayout) {
    let kobo = mount.join(".kobo");
    fs::create_dir_all(&kobo).unwrap();
    fs::write(
        kobo.join("version"),
        "N0000000000000,4.1.15,4.38.21908,4.1.15,4.1.15,00000000-0000-0000-0000-000000000387\n",
    )
    .unwrap();
    let conn = Connection::open(kobo.join("KoboReader.sqlite")).unwrap();
    layout.create_tables(&conn);
    for book in books {
        let content_id = book.content_id();
        insert(
            &conn,
            "content",
            &[
                ("ContentID", &content_id),
                ("ContentType", &"6"),
                ("MimeType", &"application/epub+zip"),
                ("Title", &book.title),
                ("Attribution", &book.attribution),
                ("DateLastRead", &book.date_last_read),
                ("ReadStatus", &book.read_status),
                ("___PercentRead", &book.percent_read),
                ("TimeSpentReading", &book.time_spent_reading),
                ("RestOfBookEstimate", &book.rest_of_book_estimate),
                ("FirstTimeReading", &"true"),
                ("___UserID", &""),
            ],
        );
        // A chapter row, which a reader must skip.
        insert(
            &conn,
            "content",
            &[
                ("ContentID", &format!("{content_id}#(0)chapter1.xhtml")),
                ("ContentType", &"9"),
                ("MimeType", &"application/xhtml+xml"),
                ("BookID", &content_id),
                ("Title", &"Chapter 1"),
                ("___PercentRead", &50),
                ("___UserID", &""),
            ],
        );
        if let Some((rating, date)) = &book.rating {
            conn.execute(
                "INSERT INTO ratings (ContentID, Rating, DateModified) VALUES (?1, ?2, ?3)",
                params![content_id, rating, date],
            )
            .unwrap();
        }
        let prefix = format!(
            "{}!{}",
            book.chapter_prefix(),
            book.opf_folder.clone().unwrap_or_default()
        );
        for (index, (file, toc_title)) in book.chapters.iter().enumerate() {
            let index = index as i64;
            insert(
                &conn,
                "content",
                &[
                    ("ContentID", &format!("{prefix}!{file}")),
                    ("ContentType", &"9"),
                    ("MimeType", &"application/xhtml+xml"),
                    ("BookID", &content_id),
                    ("Title", file),
                    ("VolumeIndex", &index),
                    ("___UserID", &""),
                ],
            );
            if let Some(title) = toc_title {
                insert(
                    &conn,
                    "content",
                    &[
                        ("ContentID", &format!("{prefix}!{file}-1")),
                        ("ContentType", &"899"),
                        ("MimeType", &"application/x-kobo-epub+zip"),
                        ("BookID", &content_id),
                        ("Title", title),
                        ("VolumeIndex", &index),
                        ("___UserID", &""),
                    ],
                );
            }
        }
        for (n, highlight) in book.highlights.iter().enumerate() {
            insert(
                &conn,
                "Bookmark",
                &[
                    ("BookmarkID", &highlight.id),
                    ("VolumeID", &content_id),
                    ("ContentID", &format!("{prefix}!{}", highlight.chapter)),
                    ("StartContainerPath", &span_path(&highlight.start, n, 1)),
                    ("StartContainerChildIndex", &-99),
                    (
                        "StartOffset",
                        &highlight.start.as_ref().map(|s| s.1).unwrap_or(0),
                    ),
                    ("EndContainerPath", &span_path(&highlight.end, n, 2)),
                    ("EndContainerChildIndex", &-99),
                    (
                        "EndOffset",
                        &highlight.end.as_ref().map(|e| e.1).unwrap_or(12),
                    ),
                    ("Text", &highlight.text),
                    ("Annotation", &highlight.note),
                    ("DateCreated", &highlight.created),
                    ("ChapterProgress", &highlight.chapter_progress),
                    ("Hidden", &if highlight.hidden { "true" } else { "false" }),
                    ("DateModified", &highlight.modified),
                    ("Type", &highlight.kind),
                    ("Color", &highlight.color),
                ],
            );
        }
        for (text, created) in &book.words {
            insert(
                &conn,
                "WordList",
                &[
                    ("Text", text),
                    ("VolumeId", &content_id),
                    ("DictSuffix", &"-en"),
                    ("DateCreated", created),
                ],
            );
        }
        for name in &book.collections {
            add_collection(&conn, name);
            insert(
                &conn,
                "ShelfContent",
                &[
                    ("ShelfName", name),
                    ("ContentId", &content_id),
                    ("DateModified", &"2026-01-09T20:47:22Z"),
                    ("_IsDeleted", &"false"),
                    ("_IsSynced", &"true"),
                ],
            );
        }
        if book.on_card {
            continue;
        }
        let file = mount.join(&book.path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        match &book.file {
            Some(bytes) => fs::write(&file, bytes).unwrap(),
            None if !file.exists() => fs::write(&file, b"placeholder").unwrap(),
            None => {}
        }
    }
}

/// A book of the Kobo store: a row without a path, and a file with the ID as its name in
/// the hidden folder `.kobo/kepub`.
#[derive(Debug, Clone)]
pub struct KoboStoreBook {
    /// The `ContentID`.
    pub id: String,
    pub title: String,
    pub attribution: String,
    pub mime_type: String,
    /// `None` for a book whose file is not on the device.
    pub file: Option<Vec<u8>>,
    /// `IsDownloaded`.
    pub downloaded: bool,
    /// `content_keys` holds a key for the book: it has copy protection.
    pub key: bool,
    /// `Accessibility`: 1 for a book that the account owns.
    pub accessibility: i64,
}

impl KoboStoreBook {
    /// A book of the account with the KEPUB `file`, without copy protection.
    pub fn new(id: &str, title: &str, attribution: &str, file: Option<Vec<u8>>) -> KoboStoreBook {
        KoboStoreBook {
            id: id.to_owned(),
            title: title.to_owned(),
            attribution: attribution.to_owned(),
            mime_type: "application/x-kobo-epub+zip".to_owned(),
            downloaded: file.is_some(),
            file,
            key: false,
            accessibility: 1,
        }
    }
}

/// Adds `books` of the Kobo store to the device at `mount` ([`write_device`]).
pub fn add_store_books(mount: &Path, books: &[KoboStoreBook]) {
    let conn = Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS content_keys (
           volumeId TEXT NOT NULL, elementId TEXT NOT NULL, elementKey TEXT,
           PRIMARY KEY (volumeId, elementId))",
    )
    .unwrap();
    let folder = mount.join(".kobo/kepub");
    fs::create_dir_all(&folder).unwrap();
    for book in books {
        insert(
            &conn,
            "content",
            &[
                ("ContentID", &book.id),
                ("ContentType", &"6"),
                ("MimeType", &book.mime_type),
                ("Title", &book.title),
                ("Attribution", &book.attribution),
                ("ReadStatus", &0),
                ("___PercentRead", &0),
                ("Accessibility", &book.accessibility),
                (
                    "IsDownloaded",
                    &if book.downloaded { "true" } else { "false" },
                ),
                ("___UserID", &"00000000-0000-0000-0000-000000000001"),
            ],
        );
        if book.key {
            conn.execute(
                "INSERT INTO content_keys VALUES (?1, 'chapter1.xhtml', 'a made-up key')",
                [&book.id],
            )
            .unwrap();
        }
        if let Some(bytes) = &book.file {
            fs::write(folder.join(&book.id), bytes).unwrap();
        }
    }
}

/// One entry of calibre's device book list, `metadata.calibre`.
#[derive(Debug, Clone)]
pub struct CalibreDeviceEntry {
    pub lpath: String,
    pub uuid: Option<String>,
    pub application_id: Option<i64>,
    pub title: String,
    pub authors: Vec<String>,
}

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Writes the files that calibre keeps on a device storage: `metadata.calibre` with the
/// book list and `driveinfo.calibre` with the location code (`main` or `A` for the card).
pub fn write_calibre_device_files(
    root: &Path,
    location_code: &str,
    entries: &[CalibreDeviceEntry],
) {
    fs::create_dir_all(root).unwrap();
    let items: Vec<String> = entries
        .iter()
        .map(|e| {
            format!(
                "  {{\n    \"lpath\": {},\n    \"uuid\": {},\n    \"application_id\": {},\n    \"title\": {},\n    \"authors\": [{}],\n    \"size\": 1234,\n    \"mime\": \"application/epub+zip\"\n  }}",
                json_string(&e.lpath),
                e.uuid.as_deref().map(json_string).unwrap_or_else(|| "null".into()),
                e.application_id.map(|i| i.to_string()).unwrap_or_else(|| "null".into()),
                json_string(&e.title),
                e.authors.iter().map(|a| json_string(a)).collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    fs::write(
        root.join("metadata.calibre"),
        format!("[\n{}\n]", items.join(",\n")),
    )
    .unwrap();
    fs::write(
        root.join("driveinfo.calibre"),
        format!(
            "{{\"device_store_uuid\": \"00000000-0000-4000-8000-0000000000{}\", \"location_code\": {}, \"prefix\": {}, \"calibre_version\": \"8.0.0\"}}",
            if location_code == "main" { "01" } else { "02" },
            json_string(location_code),
            json_string(&format!("{}/", root.display()))
        ),
    )
    .unwrap();
}
