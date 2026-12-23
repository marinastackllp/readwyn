//! The tables of the device database that the app reads and writes, checked before each
//! read and each guarded write, and the values of their rows.
//!
//! The device writes the database, so a table can be a view, a virtual table, or a table
//! with a generated column: SQLite then works out its rows at each read, and a database
//! of some KB can give rows without end or values of a gigabyte. A table can also lack
//! columns, or carry a trigger that runs code of the database at each write. The app
//! reads only a plain table with the columns that it names, and writes only a plain
//! table with the columns of the write and without a trigger. The real database of a
//! Kobo has plain tables, and `WordList` has no trigger. The check is per table,
//! because other tables of a real Kobo have triggers
//! (`docs/information/kobo.md`, "Writes to the Kobo database").
//!
//! A value of a row can have any type and any bytes: a text that is not UTF-8 gets
//! replacement characters, a key that is not UTF-8 leaves out its row, and a text in a
//! number column is no number.

use rusqlite::types::ValueRef;
use rusqlite::{Connection, OptionalExtension};
use ryn_text::text;

use crate::KoboError;

/// A part of the device state that the app can leave out of a sync, because its table
/// does not read or does not take a write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// The `Bookmark` table.
    Highlights,
    /// The `ratings` table.
    Ratings,
    /// The reading values of the `content` table: status, progress, and time.
    ReadingValues,
    /// The `Shelf` and `ShelfContent` tables.
    Collections,
    /// The `WordList` table.
    Words,
}

/// What the device database leaves out of a sync.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// The parts whose tables exist but do not read: both directions leave them out.
    pub unread: Vec<Part>,
    /// The parts that read but take no write: Readwyn → Device leaves them out.
    pub unwritten: Vec<Part>,
}

/// What the app can do with one table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Table {
    /// A table or a view of this name exists.
    pub(crate) exists: bool,
    /// A plain table with each column that the reads name.
    pub(crate) readable: bool,
    /// Readable, with each column that the writes name, and without a trigger.
    pub(crate) writable: bool,
}

// The columns that the reads and the writes of each table name, separated by spaces: the
// columns of every database version that Readwyn reads (`crate::layout`). A column that only
// some versions have (`TimeSpentReading`, `SyncTime`, `ContextString`, `LastAccessed`, and
// `WordList.DateCreated`) is not named here: the read or the write names it only if the
// layout has it.
// Not UI text: the names of the columns of the device database.
const CONTENT_READ: &str = concat!(
    "ContentID ContentType BookID Title Attribution DateLastRead ReadStatus ",
    "___PercentRead RestOfBookEstimate VolumeIndex"
);
// Not UI text: the names of the columns of the device database.
const CONTENT_WRITE: &str = "FirstTimeReading";
// Not UI text: the names of the columns of the device database.
const RATINGS_READ: &str = "ContentID Rating DateModified";
// Not UI text: the names of the columns of the device database.
const BOOKMARK_READ: &str = concat!(
    "BookmarkID VolumeID ContentID StartContainerPath StartContainerChildIndex StartOffset ",
    "EndContainerPath EndOffset Text Annotation ChapterProgress Hidden DateCreated DateModified"
);
const BOOKMARK_WRITE: &str =
    // Not UI text: the names of the columns of the device database.
    "EndContainerChildIndex ExtraAnnotationData Version Creator UUID UserID Published";
// Not UI text: the names of the columns of the device database.
const WORDS_READ: &str = "Text VolumeId DictSuffix";
// Not UI text: the names of the columns of the device database.
const SHELF_READ: &str = "Name Type _IsDeleted";
// Not UI text: the names of the columns of the device database.
const SHELF_WRITE: &str = "CreationDate Id InternalName LastModified _IsVisible _IsSynced";
// Not UI text: the names of the columns of the device database.
const SHELF_CONTENT_READ: &str = "ShelfName ContentId _IsDeleted";
// Not UI text: the names of the columns of the device database.
const SHELF_CONTENT_WRITE: &str = "DateModified _IsSynced";
// Not UI text: the names of the columns of the device database.
const USER_READ: &str = "UserID";

impl Table {
    /// The state of the table `name`. Names of SQLite compare without case.
    pub(crate) fn read(
        conn: &Connection,
        name: &str,
        reads: &str,
        writes: &str,
    ) -> Result<Table, KoboError> {
        let found: Option<(bool, bool)> = conn
            .query_row(
                "SELECT type = 'view',
                        IFNULL(upper(substr(ltrim(sql), 1, 14)) = 'CREATE VIRTUAL', 0)
                 FROM sqlite_master
                 WHERE name = ?1 COLLATE NOCASE AND type IN ('table', 'view')
                 LIMIT 1",
                [name],
                |r| Ok((r.get::<_, bool>(0)?, r.get::<_, bool>(1)?)),
            )
            .optional()?;
        let Some((view, virtual_table)) = found else {
            return Ok(Table::default());
        };
        let mut columns = Vec::new();
        let mut computed = false;
        {
            let mut stmt = conn.prepare("SELECT name, hidden FROM pragma_table_xinfo(?1)")?;
            let mut rows = stmt.query([name])?;
            while let Some(row) = rows.next()? {
                if let Some(column) = lossy(row.get_ref(0)?) {
                    columns.push(column);
                }
                computed |= integer(row.get_ref(1)?).is_some_and(|hidden| hidden != 0);
            }
        }
        let triggers: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'trigger' AND tbl_name = ?1 COLLATE NOCASE",
            [name],
            |r| r.get(0),
        )?;
        let has = |wanted: &str| {
            wanted
                .split_whitespace()
                .all(|w| columns.iter().any(|c| c.eq_ignore_ascii_case(w)))
        };
        let readable = !view && !virtual_table && !computed && has(reads);
        Ok(Table {
            exists: true,
            readable,
            writable: readable && has(writes) && triggers == 0,
        })
    }
}

/// The tables of the device database that the app uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Schema {
    pub(crate) content: Table,
    pub(crate) ratings: Table,
    pub(crate) bookmark: Table,
    pub(crate) words: Table,
    pub(crate) shelf: Table,
    pub(crate) shelf_content: Table,
    pub(crate) user: Table,
}

impl Schema {
    pub(crate) fn read(conn: &Connection) -> Result<Schema, KoboError> {
        Ok(Schema {
            content: Table::read(conn, "content", CONTENT_READ, CONTENT_WRITE)?,
            ratings: Table::read(conn, "ratings", RATINGS_READ, "")?,
            // Not UI text: the name of a table of the device database.
            bookmark: Table::read(conn, "Bookmark", BOOKMARK_READ, BOOKMARK_WRITE)?,
            words: Table::read(conn, "WordList", WORDS_READ, "")?,
            // Not UI text: the name of a table of the device database.
            shelf: Table::read(conn, "Shelf", SHELF_READ, SHELF_WRITE)?,
            shelf_content: Table::read(
                conn,
                "ShelfContent",
                SHELF_CONTENT_READ,
                SHELF_CONTENT_WRITE,
            )?,
            user: Table::read(conn, "user", USER_READ, "")?,
        })
    }

    /// An error unless the `content` table reads: without its book rows, the app reads
    /// nothing of the device.
    pub(crate) fn require_content(&self) -> Result<(), KoboError> {
        if self.content.readable {
            Ok(())
        } else {
            Err(KoboError::Invalid(
                text!("kobo-database-unusable").to_owned(),
            ))
        }
    }

    /// The collections: both tables, each readable and writable as the pair.
    pub(crate) fn collections(&self) -> Table {
        Table {
            exists: self.shelf.exists && self.shelf_content.exists,
            readable: self.shelf.readable && self.shelf_content.readable,
            writable: self.shelf.writable && self.shelf_content.writable,
        }
    }

    pub(crate) fn left_out(&self) -> LeftOut {
        let parts = [
            (Part::Highlights, self.bookmark),
            (Part::Ratings, self.ratings),
            (Part::ReadingValues, self.content),
            (Part::Collections, self.collections()),
            (Part::Words, self.words),
        ];
        let mut out = LeftOut::default();
        for (part, table) in parts {
            if !table.exists {
                continue;
            }
            if !table.readable {
                out.unread.push(part);
            } else if !table.writable {
                out.unwritten.push(part);
            }
        }
        out
    }
}

/// The text of a value, with a replacement character for each byte that is not UTF-8.
/// A value that is not a text is no text.
pub(crate) fn lossy(value: ValueRef<'_>) -> Option<String> {
    match value {
        ValueRef::Text(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
        _ => None,
    }
}

/// The text of a value that is a text of UTF-8, as a key of a row must be: a key with
/// replacement characters would name another row in a write.
pub(crate) fn exact(value: ValueRef<'_>) -> Option<String> {
    match value {
        ValueRef::Text(bytes) => std::str::from_utf8(bytes).ok().map(str::to_owned),
        _ => None,
    }
}

/// The integer of a value. A real, a text, or a blob is no integer.
pub(crate) fn integer(value: ValueRef<'_>) -> Option<i64> {
    match value {
        ValueRef::Integer(n) => Some(n),
        _ => None,
    }
}

/// The number of a value: an integer or a finite real. A text or a blob is no number.
pub(crate) fn real(value: ValueRef<'_>) -> Option<f64> {
    match value {
        ValueRef::Integer(n) => Some(n as f64),
        ValueRef::Real(r) if r.is_finite() => Some(r),
        _ => None,
    }
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
