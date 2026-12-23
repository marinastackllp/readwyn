//! Writes highlights to the Kobo's `Bookmark` table, reading values to the `content` and
//! `ratings` tables, words to the `WordList` table (My Words), and the details of a sent
//! book to its `content` row ([`crate::send`]).
//!
//! The rows look like the rows that the Kobo writes itself for a KEPUB book (the private
//! note `kobo-rows.md`). A new `Bookmark` row ([`NewBookmark`]) has these values:
//!
//! - `BookmarkID`: the ID of the library highlight (`NewBookmark::id`); the Kobo writes a
//!   lowercase UUID. A hidden row with this ID shows again
//!   ([`KoboDevice::write_annotations`]).
//! - `VolumeID`: the book's `ContentID`, `file:///mnt/onboard/<path>.kepub.epub`.
//! - `ContentID`: the chapter's `ContentID` of the `content` table, without `file://`:
//!   `/mnt/onboard/<path>.kepub.epub!!<file>`.
//! - `StartContainerPath` and `EndContainerPath`: `span#kobo\.<paragraph>\.<sentence>`.
//!   `StartContainerChildIndex` and `EndContainerChildIndex`: `-99`.
//! - `StartOffset` and `EndOffset`: the offset in the span, in UTF-16 units of the text as
//!   an XML parser reads it ([`crate::kepub`], `ryn_formats::ChapterText::span_position`):
//!   a CR LF of the file is one unit, and a CR of a character reference (`&#13;`) is a
//!   unit.
//! - `Text` and `Annotation`: the highlight text, and the note (NULL without a note).
//! - `ExtraAnnotationData`, `Version`, `Creator`, `UUID`, `SyncTime`, and
//!   `ContextString`: NULL.
//! - `DateCreated`: the creation time of the highlight in the library, in UTC with
//!   milliseconds and no zone ([`created_text`]). `DateModified`: the last change of the
//!   highlight in the library, or its creation time without a change, in UTC with `Z`
//!   (`2026-10-03T20:19:47Z`). The Kobo shows `DateModified` as the date of a highlight
//!   in its list of annotations, so a row gets the time of the highlight, not the time
//!   of the sync. A changed row ([`BookmarkChange`]) gets the last change of the
//!   library's highlight.
//! - `ChapterProgress`: the position in the chapter, 0 to 1.
//! - `Hidden` and `Published`: the text `false` ([`crate::device_flag`]).
//! - `UserID`: the `UserID` of the device's `user` table, the same in every row.
//! - `Type`: `highlight` or `note`. `Color`: 0 to 3, through the mapping table of
//!   [`crate::color`].
//!
//! An older firmware lacks some columns of `Bookmark` (`Columns`): the write and its
//! checks use the columns that the table has. A hidden row of the same `BookmarkID`
//! shows again with the values of the new row; a visible row of the same `BookmarkID`
//! fails the write.
//!
//! Safety: before each write, the database is copied to a backup folder on the Mac. All
//! changes run in one transaction. The rows are read back and checked before the commit
//! and again after it; if the second check fails, the backup is put back. The write
//! ends with a WAL checkpoint, so no `-wal` file stays on the device. Nothing is written
//! while the Kobo still has book files that are not in its database (it is adding
//! books).

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex};
use rusqlite::{Connection, OptionalExtension, ToSql, params};
use ryn_api::{HighlightColor, Timestamp};
use ryn_device::backups::prune_backups;
use ryn_device::{Membership, modified_text};

use crate::collections;
use crate::layout::Layout;
use crate::schema::{Part, Schema};
pub use crate::send::DetailsChange;
use crate::stops::{self, Step};
use crate::{KoboDevice, KoboError, color, io_error};

#[derive(Debug, Clone, PartialEq)]
pub struct NewBookmark {
    pub id: String,
    /// The book's `ContentID`, for example `file:///mnt/onboard/Books/A - B.kepub.epub`.
    pub volume_id: String,
    /// The chapter's `ContentID`, as the `content` table has it.
    pub content_id: String,
    /// The start and end container paths and offsets.
    pub start: (String, u32),
    pub end: (String, u32),
    pub text: String,
    pub note: Option<String>,
    pub chapter_progress: f64,
    pub created: Timestamp,
    /// The last change of the highlight in the library, as `DateModified`. The Kobo
    /// shows this date in the list of annotations.
    pub modified: Timestamp,
    pub color: HighlightColor,
}

/// What a change of a highlight does with its note on the Kobo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteChange {
    /// The note of the Kobo stays as it is.
    Keep,
    /// The highlight gets this note, or none.
    Set(Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkChange {
    pub id: String,
    pub note: NoteChange,
    pub color: HighlightColor,
    /// The last change of the highlight in the library, as `DateModified`. `None`
    /// writes the time of the write.
    pub modified: Option<Timestamp>,
}

/// A change of the reading values of one book on the Kobo. `None` leaves a value.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookChange {
    /// The book's `ContentID`, for example `file:///mnt/onboard/Books/A - B.kepub.epub`.
    pub content_id: String,
    /// 0 unread, 1 reading, 2 finished.
    pub read_status: Option<i64>,
    /// The percent read and the time of the last read.
    pub progress: Option<(u8, Option<Timestamp>)>,
    /// Stars, 1 to 5.
    pub rating: Option<u8>,
    pub time_spent_seconds: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewWord {
    pub text: String,
    /// The book's `ContentID`.
    pub volume_id: String,
    /// `-en`, or `-<lang>-en` (see [`crate::words::dict_suffix`]).
    pub dict_suffix: String,
    pub created: Timestamp,
}

/// A new book and date of a word that the Kobo has: the row of `text`, its `Text` as the
/// device has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordChange {
    pub text: String,
    pub volume_id: String,
    pub created: Timestamp,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeviceWrite {
    pub inserts: Vec<NewBookmark>,
    pub updates: Vec<BookmarkChange>,
    pub deletes: Vec<String>,
    pub books: Vec<BookChange>,
    pub word_inserts: Vec<NewWord>,
    pub word_updates: Vec<WordChange>,
    /// The `Text` of each `WordList` row to delete.
    pub word_deletes: Vec<String>,
    /// Books to put in collections. A collection that the device does not have is made.
    pub collection_adds: Vec<Membership>,
    /// Books to take out of collections. The collection stays, also when it is empty.
    pub collection_removes: Vec<Membership>,
    /// The details of books that a send gives the Kobo, with the sizes of their new files
    /// ([`crate::send`]).
    pub details: Vec<DetailsChange>,
}

impl DeviceWrite {
    pub fn is_empty(&self) -> bool {
        self.inserts.is_empty()
            && self.updates.is_empty()
            && self.deletes.is_empty()
            && self.books.is_empty()
            && self.word_inserts.is_empty()
            && self.word_updates.is_empty()
            && self.word_deletes.is_empty()
            && self.collection_adds.is_empty()
            && self.collection_removes.is_empty()
            && self.details.is_empty()
    }

    /// The write without the changes of each table that exists but takes no write (a
    /// view, a table that computes its values or lacks columns, or a table with a
    /// trigger), and the parts that it leaves out. A trigger runs code of the device
    /// database inside the write: a prepared database can make each change write
    /// gigabytes. A table that does not exist stays in the write, which then fails as
    /// before.
    pub(crate) fn writable(&self, schema: &Schema) -> (DeviceWrite, Vec<Part>) {
        let mut out = self.clone();
        let mut left_out = Vec::new();
        let mut leave_out = |part: Part, changed: bool| {
            if changed && !left_out.contains(&part) {
                left_out.push(part);
            }
        };
        if schema.bookmark.exists && !schema.bookmark.writable {
            leave_out(
                Part::Highlights,
                !out.inserts.is_empty() || !out.updates.is_empty() || !out.deletes.is_empty(),
            );
            out.inserts.clear();
            out.updates.clear();
            out.deletes.clear();
        }
        for book in &mut out.books {
            if !schema.content.writable {
                leave_out(
                    Part::ReadingValues,
                    book.read_status.is_some()
                        || book.progress.is_some()
                        || book.time_spent_seconds.is_some(),
                );
                book.read_status = None;
                book.progress = None;
                book.time_spent_seconds = None;
            }
            if schema.ratings.exists && !schema.ratings.writable {
                leave_out(Part::Ratings, book.rating.is_some());
                book.rating = None;
            }
        }
        out.books.retain(|book| {
            book.read_status.is_some()
                || book.progress.is_some()
                || book.time_spent_seconds.is_some()
                || book.rating.is_some()
        });
        // The details of a sent book go into its `content` row. Without them, the send
        // replaces the book file as a send of another content does (`crate::send`).
        if !schema.content.writable {
            leave_out(Part::ReadingValues, !out.details.is_empty());
            out.details.clear();
        }
        let collections = schema.collections();
        if collections.exists && !collections.writable {
            leave_out(
                Part::Collections,
                !out.collection_adds.is_empty() || !out.collection_removes.is_empty(),
            );
            out.collection_adds.clear();
            out.collection_removes.clear();
        }
        if schema.words.exists && !schema.words.writable {
            leave_out(
                Part::Words,
                !out.word_inserts.is_empty()
                    || !out.word_updates.is_empty()
                    || !out.word_deletes.is_empty(),
            );
            out.word_inserts.clear();
            out.word_updates.clear();
            out.word_deletes.clear();
        }
        (out, left_out)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WriteReport {
    /// The copy of `KoboReader.sqlite` from before the write.
    pub backup: PathBuf,
    pub inserted: u32,
    pub updated: u32,
    pub deleted: u32,
    /// Books whose reading values changed.
    pub books: u32,
    /// Rows of `WordList` added, changed, and deleted.
    pub words_inserted: u32,
    pub words_updated: u32,
    pub words_deleted: u32,
    /// Books put in and taken out of collections.
    pub collections_added: u32,
    pub collections_removed: u32,
    /// The parts that the write left out, because their tables take no write
    /// ([`DeviceWrite::writable`]).
    pub left_out: Vec<Part>,
}

/// `2026-10-03T20:19:47.911`: UTC, milliseconds, no zone, as `DateCreated`.
pub fn created_text(at: Timestamp) -> String {
    let d = at.to_datetime();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}",
        d.year(),
        d.month() as u8,
        d.day(),
        d.hour(),
        d.minute(),
        d.second(),
        d.millisecond()
    )
}

fn kind(note: &Option<String>) -> &'static str {
    if note.is_some() { "note" } else { "highlight" }
}

/// A `Hidden` value that the device reads as true ([`crate::device_flag`]).
fn hidden_sql() -> String {
    // Not UI text: a part of a statement of SQL.
    crate::device_flag_sql("Hidden")
}

/// The columns of the `Bookmark` table that some database versions lack: `UserID` and
/// `SyncTime` from 98 (a Kobo that ran firmware 3.4.1 has no `SyncTime`), `Published` from
/// 100, `ContextString` from 161 (firmware 4.24.15672), `Type` from 164 (firmware
/// 4.29.18730), and `Color` from 175 (firmware 4.39.22801). The writer writes only the
/// columns that the table has, as the reader reads only those.
#[derive(Debug, Clone, Copy)]
struct Columns {
    user: bool,
    sync_time: bool,
    published: bool,
    context: bool,
    kind: bool,
    color: bool,
}

impl Columns {
    fn of(layout: &Layout) -> Columns {
        // Not UI text: the names of a table and its columns of the device database.
        let has = |column| layout.has("Bookmark", column);
        Columns {
            // Not UI text: the name of a column of the device database.
            user: has("UserID"),
            // Not UI text: the name of a column of the device database.
            sync_time: has("SyncTime"),
            // Not UI text: the name of a column of the device database.
            published: has("Published"),
            // Not UI text: the name of a column of the device database.
            context: has("ContextString"),
            // Not UI text: the name of a column of the device database.
            kind: has("Type"),
            // Not UI text: the name of a column of the device database.
            color: has("Color"),
        }
    }

    /// The columns of a new row beyond the base layout, each with its value.
    fn new_row<'a>(
        self,
        user: &'a Option<String>,
        kind: &'a &'static str,
        color: &'a i64,
    ) -> Vec<(&'static str, &'a dyn ToSql)> {
        const NULL: &Option<String> = &None;
        let mut out: Vec<(&'static str, &'a dyn ToSql)> = Vec::new();
        if self.user {
            // Not UI text: a part of a statement of SQL.
            out.push(("UserID", user));
        }
        if self.sync_time {
            // Not UI text: a part of a statement of SQL.
            out.push(("SyncTime", NULL));
        }
        if self.published {
            // Not UI text: a part of a statement of SQL.
            out.push(("Published", &"false"));
        }
        if self.context {
            // Not UI text: a part of a statement of SQL.
            out.push(("ContextString", NULL));
        }
        out.extend(self.kind_and_color(kind, color));
        out
    }

    /// `Type` and `Color` with their values, if the table has them.
    fn kind_and_color<'a>(
        self,
        kind: &'a &'static str,
        color: &'a i64,
    ) -> Vec<(&'static str, &'a dyn ToSql)> {
        let mut out: Vec<(&'static str, &'a dyn ToSql)> = Vec::new();
        if self.kind {
            // Not UI text: a part of a statement of SQL.
            out.push(("Type", kind));
        }
        if self.color {
            // Not UI text: a part of a statement of SQL.
            out.push(("Color", color));
        }
        out
    }
}

/// The row of a bookmark that the checks compare. `Type` and `Color` are `None` if the
/// table has no such column.
type CheckedRow = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<i64>,
    String,
    i64,
    bool,
);

fn read_row(conn: &Connection, columns: Columns, id: &str) -> rusqlite::Result<Option<CheckedRow>> {
    let kind = if columns.kind {
        "COALESCE(Type, '')"
    } else {
        "NULL"
    };
    let color = if columns.color {
        // Not UI text: a part of a statement of SQL.
        "COALESCE(CAST(Color AS INTEGER), 0)"
    } else {
        "NULL"
    };
    let hidden = hidden_sql();
    conn.query_row(
        &format!(
            "SELECT ContentID, Text, Annotation, {kind}, {color}, StartContainerPath,
                    StartOffset, NOT {hidden} FROM Bookmark WHERE BookmarkID = ?1"
        ),
        [id],
        |r| {
            Ok((
                r.get(0)?,
                r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
            ))
        },
    )
    .optional()
}

/// Sets the reading values of one book in the `content` row of the book (`ContentType` 6)
/// and in the `ratings` table, in the transaction of the `Bookmark` rows. The checks
/// before and after the commit read them back ([`check`]), `ChapterIDBookmarked` too.
///
/// - Status: `ReadStatus` 0 unread, 1 reading, 2 finished. `FirstTimeReading` is the text
///   `true` for unread, else `false`.
/// - Progress: `___PercentRead` in whole percent (seen on firmware 4.38.23852; the form of
///   the other versions is not confirmed), and `DateLastRead` in UTC with
///   milliseconds and no zone ([`created_text`]). The place ([`Place`]) moves with it.
/// - Time spent: `TimeSpentReading` in seconds. A database without `TimeSpentReading` (a
///   Kobo that ran firmware 3.19, at every version up to 176) gets no time spent: the
///   sync does not offer it ([`KoboDevice::unavailable`]).
/// - Rating: `ratings.Rating` in stars 1 to 5, and `ratings.DateModified`, the write time
///   in UTC with `Z` (`modified`).
fn write_book_values(
    tx: &rusqlite::Transaction,
    layout: &Layout,
    book: &BookChange,
    place: Option<&Place>,
    modified: &str,
) -> Result<(), KoboError> {
    // Not UI text: an error for developers: it names the key of the book on the device.
    let missing = || KoboError::Invalid(format!("{} is not on the Kobo", book.content_id));
    let set = |sql: &str, value: &dyn rusqlite::ToSql| -> Result<(), KoboError> {
        let sql = format!("UPDATE content SET {sql} WHERE ContentID = ?1 AND ContentType = 6");
        match tx.execute(&sql, params![book.content_id, value])? {
            1 => Ok(()),
            _ => Err(missing()),
        }
    };
    if let Some(status) = book.read_status {
        // Not UI text: a part of a statement of SQL.
        set("ReadStatus = ?2", &status)?;
        // The Kobo marks a book that was never opened as a first-time read.
        set(
            // Not UI text: a part of a statement of SQL.
            "FirstTimeReading = ?2",
            &if status == 0 { "true" } else { "false" },
        )?;
    }
    if let Some((percent, last_read)) = book.progress {
        set("___PercentRead = ?2", &i64::from(percent))?;
        if let Some(at) = last_read {
            // Not UI text: a part of a statement of SQL.
            set("DateLastRead = ?2", &created_text(at))?;
        }
        // The Kobo opens the book at `ChapterIDBookmarked`: without the place, the Kobo
        // opens at the old place and writes its own progress again at the next page.
        if let Some(place) = place {
            // Not UI text: the names of a table and a column of the device database.
            if layout.has("content", "ChapterIDBookmarked") {
                // Not UI text: a part of a statement of SQL.
                set("ChapterIDBookmarked = ?2", &place.chapter)?;
            }
            // Not UI text: the names of a table and a column of the device database.
            if layout.has("content", "CurrentChapterProgress") {
                // Not UI text: a part of a statement of SQL.
                set("CurrentChapterProgress = ?2", &place.share)?;
            }
        }
    }
    if let Some(seconds) = book.time_spent_seconds
        // Not UI text: the names of a table and a column of the device database.
        && layout.has("content", "TimeSpentReading")
    {
        // Not UI text: a part of a statement of SQL.
        set("TimeSpentReading = ?2", &(seconds as i64))?;
    }
    if let Some(stars) = book.rating {
        let exists: i64 = tx.query_row(
            "SELECT COUNT(*) FROM content WHERE ContentID = ?1 AND ContentType = 6",
            [&book.content_id],
            |r| r.get(0),
        )?;
        if exists != 1 {
            return Err(missing());
        }
        // An upsert keeps the other columns of the row, for example a review.
        tx.execute(
            "INSERT INTO ratings (ContentID, Rating, DateModified) VALUES (?1, ?2, ?3)
             ON CONFLICT (ContentID) DO UPDATE SET Rating = excluded.Rating,
                DateModified = excluded.DateModified",
            params![book.content_id, i64::from(stars), modified],
        )?;
    }
    Ok(())
}

/// The reading values of a book that the checks compare: status, percent, last read,
/// time spent, rating.
type CheckedBook = (i64, i64, Option<String>, i64, Option<i64>);

/// The reading values of a book that the checks compare. The `ratings` table is read only
/// if `rated`: the write set a rating, so the table takes a write. A `ratings` table that
/// is a view stays unread. A database without `TimeSpentReading` (a Kobo that ran firmware
/// 3.19) gives no time spent.
fn read_book(
    conn: &Connection,
    layout: &Layout,
    content_id: &str,
    rated: bool,
) -> rusqlite::Result<Option<CheckedBook>> {
    // Not UI text: the names of a table and a column of the device database.
    let spent = if layout.has("content", "TimeSpentReading") {
        // Not UI text: a part of a statement of SQL.
        "CAST(c.TimeSpentReading AS INTEGER)"
    } else {
        "NULL"
    };
    let (rating, join) = if rated {
        (
            // Not UI text: a part of a statement of SQL.
            "CAST(r.Rating AS INTEGER)",
            // Not UI text: a part of a statement of SQL.
            "LEFT JOIN ratings r ON r.ContentID = c.ContentID",
        )
    } else {
        ("NULL", "")
    };
    conn.query_row(
        &format!(
            "SELECT CAST(c.ReadStatus AS INTEGER), CAST(c.___PercentRead AS INTEGER),
                    c.DateLastRead, {spent}, {rating}
             FROM content c {join}
             WHERE c.ContentID = ?1 AND c.ContentType = 6"
        ),
        [content_id],
        |r| {
            Ok((
                r.get::<_, Option<i64>>(0)?.unwrap_or(0),
                r.get::<_, Option<i64>>(1)?.unwrap_or(0),
                crate::schema::lossy(r.get_ref(2)?),
                r.get::<_, Option<i64>>(3)?.unwrap_or(0),
                r.get(4)?,
            ))
        },
    )
    .optional()
}

/// The book and the date of a `WordList` row. A table without `DateCreated` (database
/// versions 133 to 137) gives an empty date.
fn read_word(
    conn: &Connection,
    layout: &Layout,
    text: &str,
) -> rusqlite::Result<Option<(String, String)>> {
    // Not UI text: the names of a table and a column of the device database.
    let date = if layout.has("WordList", "DateCreated") {
        // Not UI text: the name of a column of the device database.
        "DateCreated"
    } else {
        "NULL"
    };
    conn.query_row(
        &format!("SELECT VolumeId, {date} FROM WordList WHERE Text = ?1"),
        [text],
        |r| {
            Ok((
                r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                r.get::<_, Option<String>>(1)?.unwrap_or_default(),
            ))
        },
    )
    .optional()
}

fn check(conn: &Connection, write: &DeviceWrite, places: &Places) -> Result<(), KoboError> {
    let layout = Layout::read(conn)?;
    let columns = Columns::of(&layout);
    let fail = |what: String| {
        Err(KoboError::Invalid(format!(
            // Not UI text: an error of the read-back check, for developers.
            "the read-back check failed: {what}"
        )))
    };
    for new in &write.inserts {
        let expected = (
            new.content_id.clone(),
            new.text.clone(),
            new.note.clone(),
            columns.kind.then(|| kind(&new.note).to_owned()),
            columns.color.then(|| color::to_kobo(new.color)),
            new.start.0.clone(),
            i64::from(new.start.1),
            true,
        );
        if read_row(conn, columns, &new.id)? != Some(expected) {
            // Not UI text: an error of the read-back check, for developers.
            return fail(format!("highlight {} is not as written", new.id));
        }
    }
    for change in &write.updates {
        match read_row(conn, columns, &change.id)? {
            Some((_, _, note, kind_, color_, _, _, _))
                if match &change.note {
                    NoteChange::Keep => true,
                    NoteChange::Set(set) => {
                        note == *set && kind_ == columns.kind.then(|| kind(set).to_owned())
                    }
                } && color_ == columns.color.then(|| color::to_kobo(change.color)) => {}
            // Not UI text: an error of the read-back check, for developers.
            _ => return fail(format!("highlight {} is not as changed", change.id)),
        }
    }
    for id in &write.deletes {
        if read_row(conn, columns, id)?.is_some() {
            // Not UI text: an error of the read-back check, for developers.
            return fail(format!("highlight {id} is still there"));
        }
    }
    for book in &write.books {
        let found = read_book(conn, &layout, &book.content_id, book.rating.is_some())?;
        let Some((status, percent, last_read, spent, rating)) = found else {
            // Not UI text: an error for developers: it names the key of the book on the device.
            return fail(format!("{} is not on the Kobo", book.content_id));
        };
        let as_written = book.read_status.is_none_or(|s| s == status)
            && book.progress.is_none_or(|(p, at)| {
                i64::from(p) == percent && at.is_none_or(|at| last_read == Some(created_text(at)))
            })
            && book.time_spent_seconds.is_none_or(|s| {
                // Not UI text: the names of a table and a column of the device database.
                s as i64 == spent || !layout.has("content", "TimeSpentReading")
            })
            && book.rating.is_none_or(|r| rating == Some(i64::from(r)));
        if !as_written {
            return fail(format!(
                // Not UI text: an error of the read-back check, for developers.
                "the reading values of {} are not as written",
                book.content_id
            ));
        }
    }
    // Not UI text: the names of a table and a column of the device database.
    if layout.has("content", "ChapterIDBookmarked") {
        for book in write.books.iter().filter(|b| b.progress.is_some()) {
            let Some(place) = places.get(&book.content_id) else {
                continue;
            };
            let chapter: Option<String> = conn
                .query_row(
                    "SELECT ChapterIDBookmarked FROM content
                     WHERE ContentID = ?1 AND ContentType = 6",
                    [&book.content_id],
                    |r| Ok(crate::schema::lossy(r.get_ref(0)?)),
                )
                .optional()?
                .flatten();
            if chapter.as_deref() != Some(place.chapter.as_str()) {
                return fail(format!(
                    // Not UI text: an error of the read-back check, for developers.
                    "the place of {} is not as written",
                    book.content_id
                ));
            }
        }
    }
    for change in &write.details {
        if !crate::send::details_as_written(conn, &layout, change)? {
            return fail(format!(
                // Not UI text: an error of the read-back check, for developers.
                "the details of {} are not as written",
                change.content_id
            ));
        }
    }
    let words = write
        .word_inserts
        .iter()
        .map(|w| (&w.text, &w.volume_id, w.created))
        .chain(
            write
                .word_updates
                .iter()
                .map(|w| (&w.text, &w.volume_id, w.created)),
        );
    // Not UI text: the names of a table and a column of the device database.
    let dated = layout.has("WordList", "DateCreated");
    for (text, volume_id, created) in words {
        let date = if dated {
            modified_text(created)
        } else {
            String::new()
        };
        if read_word(conn, &layout, text)? != Some((volume_id.clone(), date)) {
            // Not UI text: an error of the read-back check, for developers.
            return fail(format!("the word “{text}” is not as written"));
        }
    }
    for text in &write.word_deletes {
        if read_word(conn, &layout, text)?.is_some() {
            // Not UI text: an error of the read-back check, for developers.
            return fail(format!("the word “{text}” is still there"));
        }
    }
    if !write.collection_adds.is_empty() || !write.collection_removes.is_empty() {
        // `read_memberships` gives the rows sorted: a binary search keeps the check of many
        // collections linear in their count, times its logarithm.
        let members = collections::read_memberships(conn)?;
        for add in &write.collection_adds {
            if members.binary_search(add).is_err() {
                // Not UI text: an error of the read-back check, for developers.
                return fail(format!("the collection “{}” lacks a book", add.collection));
            }
        }
        for remove in &write.collection_removes {
            if members.binary_search(remove).is_ok() {
                return fail(format!(
                    // Not UI text: an error of the read-back check, for developers.
                    "the collection “{}” still holds a book",
                    remove.collection
                ));
            }
        }
    }
    Ok(())
}

/// Puts a book in a collection, and makes the collection if the device has none of that
/// name. A deleted collection or row of that name is used again. `states` holds the state
/// of each collection of the write (`collections::collection_states`): a collection that
/// this write made or used again counts as there.
///
/// A new collection has the values of the collections that the device makes itself: its
/// name as `Id`, `InternalName`, and `Name`, an empty `Type`, `_IsSynced` false (the cloud
/// does not know it, so the next cloud sync keeps it), and `LastAccessed` if the table has
/// it. `ShelfContent` names the collection by its `InternalName`. A name that the device
/// keeps for a collection of its own ([`collections::is_system_collection`]) is refused.
/// `taken` holds the names of the write that a row has as its `Id` or `InternalName`
/// (`collections::taken_keys`): a new collection of such a name gets a new UUID as these
/// keys.
fn add_to_collection(
    tx: &rusqlite::Transaction,
    layout: &Layout,
    member: &Membership,
    modified: &str,
    states: &mut HashMap<String, collections::CollectionState>,
    taken: &mut HashSet<String>,
) -> Result<(), KoboError> {
    if collections::is_system_collection(&member.collection) {
        return Err(KoboError::Invalid(collections::system_collection_reason(
            &member.collection,
        )));
    }
    let live = states.get(&member.collection).map(|state| state.live);
    if live != Some(true) {
        // Only a collection with a deleted row is looked for by its name.
        let revived = if live == Some(false) {
            tx.execute(
                "UPDATE Shelf SET _IsDeleted = 'false', _IsVisible = 'true', LastModified = ?2
                 WHERE Name = ?1",
                params![member.collection, modified],
            )?
        } else {
            0
        };
        // A new collection takes its name as its `Id` and `InternalName`, as the
        // collections that the device makes from the tags of books. If another collection
        // has that `Id` or `InternalName` (a collection that the user renamed on the Kobo
        // keeps both), the new one gets a new UUID: the books of the other collection stay
        // in it, and the key of the table is not taken twice.
        let internal = if revived > 0 {
            member.collection.clone()
        } else if taken.contains(&member.collection) {
            uuid::Uuid::new_v4().to_string()
        } else {
            member.collection.clone()
        };
        if revived == 0 {
            taken.insert(internal.clone());
        }
        let state = states.entry(member.collection.clone()).or_default();
        if revived > 0 {
            state.revive();
        } else {
            state.make(&internal);
        }
        if revived == 0 {
            // Not UI text: the names of a table and a column of the device database.
            let (accessed, accessed_value) = if layout.has("Shelf", "LastAccessed") {
                // Not UI text: a part of a statement of SQL.
                (", LastAccessed", ", ?1")
            } else {
                ("", "")
            };
            tx.execute(
                &format!(
                    "INSERT INTO Shelf (CreationDate, Id, InternalName, LastModified, Name, Type,
                        _IsDeleted, _IsVisible, _IsSynced{accessed})
                     VALUES (?1, ?2, ?2, ?1, ?3, '', 'false', 'true', 'false'{accessed_value})"
                ),
                params![modified, internal, member.collection],
            )?;
        }
    }
    let shelf = shelf_name(states, member);
    tx.execute(
        "INSERT INTO ShelfContent (ShelfName, ContentId, DateModified, _IsDeleted, _IsSynced)
         VALUES (?1, ?2, ?3, 'false', 'false')
         ON CONFLICT (ShelfName, ContentId) DO UPDATE SET _IsDeleted = 'false',
            _IsSynced = 'false', DateModified = excluded.DateModified",
        params![shelf, member.content_id, modified],
    )?;
    Ok(())
}

/// The `ShelfName` of the `ShelfContent` rows of the collection of `member`: the
/// `InternalName` of the collection ([`collections::CollectionState::internal_name`]), or
/// its name on the screen if the device has none.
fn shelf_name(
    states: &HashMap<String, collections::CollectionState>,
    member: &Membership,
) -> String {
    states
        .get(&member.collection)
        .and_then(|state| state.internal_name())
        .map_or_else(|| member.collection.clone(), str::to_owned)
}

impl KoboDevice {
    /// True while the device has book files that are not in its database: the Kobo has
    /// not added them yet.
    pub fn adding_books(&self) -> Result<bool, KoboError> {
        Ok(!self.books_being_added()?.is_empty())
    }

    /// The device keys of the book files that are not in the database of the device, in
    /// the order of their keys: the books that the Kobo has not added yet.
    pub fn books_being_added(&self) -> Result<Vec<String>, KoboError> {
        let mut keys: Vec<String> = self
            .list_books()?
            .iter()
            .filter(|b| !b.in_database)
            .map(ryn_device::DeviceBook::key)
            .collect();
        keys.sort();
        Ok(keys)
    }

    /// The `ContentID` of the chapter of a book whose file inside the book is `entry`
    /// (for example `OEBPS/text/chapter1.xhtml`), from the `content` table.
    pub fn chapter_content_id(
        &self,
        volume_id: &str,
        entry: &str,
    ) -> Result<Option<String>, KoboError> {
        let (conn, _) = self.open_checked()?;
        let mut stmt = conn.prepare(
            "SELECT ContentID FROM content
             WHERE ContentType = 9 AND BookID = ?1 AND octet_length(ContentID) <= ?2",
        )?;
        // A `ContentID` that is not UTF-8 names no chapter that the write can use.
        let ids: Vec<String> = stmt
            .query_map(rusqlite::params![volume_id, crate::MAX_TEXT_BYTES], |r| {
                Ok(crate::schema::exact(r.get_ref(0)?))
            })?
            .filter_map(Result::transpose)
            .collect::<Result<_, _>>()?;
        let entry = ryn_device::nfc(entry);
        Ok(ids.into_iter().find(|id| {
            let id = ryn_device::nfc(id.split('#').next().unwrap_or(id));
            id.ends_with(&format!("!{entry}"))
                || id.ends_with(&format!(")/{entry}"))
                || id.ends_with(&format!("){entry}"))
                || crate::kepub::chapter_entry(volume_id.trim_start_matches("file://"), &id)
                    .is_some_and(|e| ryn_device::nfc(&e) == entry)
        }))
    }

    /// The IDs of the visible `Bookmark` rows that [`KoboDevice::read_annotations`] leaves
    /// out because a value is longer than [`crate::MAX_TEXT_BYTES`], each with the
    /// `ContentID` of its book (`VolumeID`; empty if that value does not read). Such a
    /// highlight is on the device: a sync does not take it as deleted there, and an insert
    /// of its ID fails.
    pub fn highlights_over_limit(&self) -> Result<Vec<(String, String)>, KoboError> {
        let (conn, schema) = self.open_checked()?;
        if !schema.bookmark.readable {
            return Ok(Vec::new());
        }
        let mut columns: Vec<&str> = crate::BOOKMARK_CHECKED.split_whitespace().collect();
        // Not UI text: the names of a table and a column of the device database.
        if Layout::read(&conn)?.has("Bookmark", "Type") {
            // Not UI text: the name of a column of the device database.
            columns.push("Type");
        }
        // SQLite gets the length from the record without loading the value.
        let long: Vec<String> = columns
            .iter()
            .map(|column| format!("octet_length({column}) > ?1"))
            .collect();
        let mut stmt = conn.prepare(&format!(
            "SELECT BookmarkID, {} FROM Bookmark
             WHERE octet_length(BookmarkID) <= ?1 AND ({}) AND NOT {}",
            // Not UI text: a column of the device database.
            crate::bounded("VolumeID"),
            long.join(" OR "),
            hidden_sql()
        ))?;
        stmt.query_map([crate::MAX_TEXT_BYTES], |r| {
            let book = crate::schema::exact(r.get_ref(1)?).unwrap_or_default();
            Ok(crate::schema::exact(r.get_ref(0)?).map(|id| (id, book)))
        })?
        .filter_map(Result::transpose)
        .collect::<Result<_, _>>()
        .map_err(KoboError::from)
    }

    #[cfg(test)]
    fn read_only(&self) -> Result<crate::DeviceConnection, KoboError> {
        self.open_for_reading()
    }

    /// The tables of the device database for a guarded write, after `PRAGMA quick_check`:
    /// a database whose pages do not check (for example two tables that share one
    /// B-tree, so that a write into one changes the other) is refused with
    /// `kobo-damaged-write`, and nothing is written.
    fn checked_for_writing(&self) -> Result<Schema, KoboError> {
        let (conn, schema) = self.open_checked()?;
        pages_check(conn.query_row("PRAGMA quick_check(1)", [], |r| {
            Ok(crate::schema::lossy(r.get_ref(0)?))
        }))?;
        Ok(schema)
    }

    /// Makes a copy of the database (and its `-wal` and `-journal` files, if they are not
    /// empty: [`crate::files::DATABASE_CHANGES`]) in a new folder under `backup_root`, then
    /// removes the oldest Kobo backups beyond [`ryn_device::backups::KEEP_BACKUPS`]. A file of
    /// these that is not a regular file or that is larger than [`MAX_BACKUP_FILE`] is
    /// refused, and nothing is written. The files go into a staging folder, which takes its
    /// time name in one rename when they are durable
    /// (`ryn_device::backups::publish_backup`). If a copy fails (a file that grew past the
    /// limit during the copy) or the rename fails, the staging folder goes ([`copy_backup`]).
    fn backup(&self, backup_root: &Path, at: Timestamp) -> Result<PathBuf, KoboError> {
        let database = self.checked_database()?;
        check_backup_file(&database)?;
        let mut changes = Vec::new();
        for (path, name) in crate::files::DATABASE_CHANGES {
            let path = self.mount.join(path);
            let Ok(metadata) = fs::symlink_metadata(&path) else {
                continue;
            };
            check_backup_file(&path)?;
            // An empty `-wal` file holds no change (a stopped open of the database can leave
            // one): the backup leaves it out.
            if metadata.len() > 0 {
                changes.push((path, name));
            }
        }
        // The backup is durable before the first write to the e-reader: a power loss after
        // the write keeps it whole. The folders are new names in `backup_root` and in the app
        // folder: both folders sync.
        // A folder above the app folder that is gone is never made again. The backup is on
        // the Mac: an error of its files gives the fault of the Mac, never of the e-reader
        // (`ryn_device::mac_error`).
        // The files go into a staging folder, and one rename gives it its time name: a stop
        // never leaves a database without its `-wal` file under a time name
        // (`ryn_device::backups::publish_backup`).
        let staging =
            ryn_device::backups::new_staging_folder(backup_root).map_err(mac_error(backup_root))?;
        let mut files = vec![(database.clone(), staging.join(crate::files::DATABASE_NAME))];
        files.extend(
            changes
                .into_iter()
                .map(|(path, name)| (path, staging.join(name))),
        );
        copy_backup(&staging, &files)?;
        let suffix = self.backup_suffix();
        let folder = match ryn_device::backups::publish_backup(backup_root, &staging, at, &suffix) {
            Ok(folder) => folder,
            Err(error) => {
                let _ = ryn_api::fs_temp::remove_folder(&staging);
                return Err(mac_error(backup_root)(error));
            }
        };
        // `kobo-backups` can be a new name in the app folder.
        let app = backup_root.parent().unwrap_or(backup_root);
        ryn_api::fs_temp::sync_folder_checked(app).map_err(mac_error(app))?;
        // A failed sync of the prune stops the sync before its first write to the Kobo.
        prune_backups(backup_root, &suffix, &folder).map_err(mac_error(backup_root))?;
        Ok(folder.join(crate::files::DATABASE_NAME))
    }

    /// Writes highlights to the device in one transaction, after a backup, and checks the
    /// rows. `now` is the modification time of the changed rows.
    ///
    /// First the layout of the database must be one that Readwyn knows
    /// ([`KoboDevice::check_layout`]): else the write makes no backup, changes nothing, and
    /// fails with [`KoboError::UnknownLayout`], whose text names the reason.
    pub fn write_annotations(
        &self,
        write: &DeviceWrite,
        backup_root: &Path,
        now: Timestamp,
    ) -> Result<WriteReport, KoboError> {
        self.check_layout()?;
        let adding = self.books_being_added()?;
        if !adding.is_empty() {
            return Err(still_adding(&adding, true));
        }
        self.write_after_checks(write, backup_root, now)
    }

    /// The write of [`KoboDevice::write_annotations`] after its checks of the layout and of
    /// the books that the Kobo is still adding ("Safe writes", rules 0 and 4). The caller
    /// makes both checks.
    pub(crate) fn write_after_checks(
        &self,
        write: &DeviceWrite,
        backup_root: &Path,
        now: Timestamp,
    ) -> Result<WriteReport, KoboError> {
        // The database is checked before the backup: a damaged database is refused, so
        // the write makes it no worse and no copy of it lands in the backups. The changes
        // of each table that takes no write are left out.
        let schema = self.checked_for_writing()?;
        let (write, left_out) = write.writable(&schema);
        let write = &write;
        let places = self.places(write);
        let _write = ryn_device::facts::begin_write(&self.mount);
        let backup = self.backup(backup_root, now)?;
        stops::reached(Step::BackedUp)?;
        let result = self.write_checked(write, &places, now);
        if let Err(error) = result {
            // A failed check after the commit puts the backup back.
            if matches!(&error, KoboError::AfterCommit(_)) {
                self.restore(&backup)?;
            }
            return Err(error);
        }
        Ok(WriteReport {
            backup,
            inserted: write.inserts.len() as u32,
            updated: write.updates.len() as u32,
            deleted: write.deletes.len() as u32,
            books: write.books.len() as u32,
            words_inserted: write.word_inserts.len() as u32,
            words_updated: write.word_updates.len() as u32,
            words_deleted: write.word_deletes.len() as u32,
            collections_added: write.collection_adds.len() as u32,
            collections_removed: write.collection_removes.len() as u32,
            left_out,
        })
    }

    fn write_checked(
        &self,
        write: &DeviceWrite,
        places: &Places,
        now: Timestamp,
    ) -> Result<(), KoboError> {
        let database = self.checked_database()?;
        ryn_device::database::check_journal(&database, damaged)?;
        let mut conn = Connection::open(database)?;
        // A trigger or a view of the device database runs inside the statements of the
        // write. The deadline interrupts them, and the transaction rolls back.
        let deadline = Deadline::start(&conn, WRITE_TIME_LIMIT);
        let schema = Schema::read(&conn)?;
        let layout = Layout::read(&conn)?;
        // The `UserID` of the `user` row, or none on a device without a user: the rows of
        // the table can be of an account that left the device. Only a table that reads is
        // read, and only a value of UTF-8 of at most `MAX_TEXT_BYTES` bytes counts.
        // Not UI text: the name of a table of the device database.
        let user: Option<String> = if layout.has_table("user") && schema.user.readable {
            conn.query_row(
                "SELECT UserID FROM user WHERE octet_length(UserID) <= ?1 LIMIT 1",
                [crate::MAX_TEXT_BYTES],
                |r| Ok(crate::schema::exact(r.get_ref(0)?)),
            )
            .optional()?
            .flatten()
        } else {
            None
        };
        let modified = modified_text(now);
        let columns = Columns::of(&layout);
        let hidden = hidden_sql();
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        for new in &write.inserts {
            let (created, new_modified) = (created_text(new.created), modified_text(new.modified));
            let (kind_, color_) = (kind(&new.note), color::to_kobo(new.color));
            let base: Vec<&dyn ToSql> = vec![
                &new.id,
                &new.volume_id,
                &new.content_id,
                &new.start.0,
                &new.start.1,
                &new.end.0,
                &new.end.1,
                &new.text,
                &new.note,
                &created,
                &new.chapter_progress,
                &new_modified,
            ];
            let numbers = (base.len() + 1..).map(|n| format!("?{n}"));
            // A hidden row reads as deleted, so the library adds its highlight again: the
            // row takes the library's values and is shown again, with no second row. Its
            // `UUID`, `Version`, `Creator`, `SyncTime`, `Published`, and `ContextString`
            // stay. A visible row of the same `BookmarkID` fails the `INSERT` below.
            let mut again: Vec<(&str, &dyn ToSql)> = Vec::new();
            if columns.user {
                // Not UI text: a part of a statement of SQL.
                again.push(("UserID", &user));
            }
            again.extend(columns.kind_and_color(&kind_, &color_));
            let set: String = again
                .iter()
                .zip(numbers.clone())
                .map(|((name, _), n)| {
                    if *name == "UserID" {
                        // Not UI text: a part of a statement of SQL.
                        format!(", UserID = COALESCE({n}, UserID)")
                    } else {
                        format!(", {name} = {n}")
                    }
                })
                .collect();
            let mut values = base.clone();
            values.extend(again.iter().map(|(_, value)| *value));
            let shown_again = tx.execute(
                &format!(
                    "UPDATE Bookmark SET VolumeID = ?2, ContentID = ?3, StartContainerPath = ?4,
                        StartContainerChildIndex = -99, StartOffset = ?5, EndContainerPath = ?6,
                        EndContainerChildIndex = -99, EndOffset = ?7, Text = ?8, Annotation = ?9,
                        ExtraAnnotationData = NULL, DateCreated = ?10, ChapterProgress = ?11,
                        Hidden = 'false', DateModified = ?12{set}
                     WHERE BookmarkID = ?1 AND {hidden}"
                ),
                values.as_slice(),
            )?;
            if shown_again > 0 {
                continue;
            }
            let more = columns.new_row(&user, &kind_, &color_);
            let names: String = more.iter().map(|(name, _)| format!(", {name}")).collect();
            let placeholders: String = numbers.take(more.len()).map(|n| format!(", {n}")).collect();
            let mut values = base;
            values.extend(more.iter().map(|(_, value)| *value));
            tx.execute(
                &format!(
                    "INSERT INTO Bookmark (BookmarkID, VolumeID, ContentID, StartContainerPath,
                        StartContainerChildIndex, StartOffset, EndContainerPath,
                        EndContainerChildIndex, EndOffset, Text, Annotation, ExtraAnnotationData,
                        DateCreated, ChapterProgress, Hidden, Version, DateModified, Creator,
                        UUID{names})
                     VALUES (?1, ?2, ?3, ?4, -99, ?5, ?6, -99, ?7, ?8, ?9, NULL, ?10, ?11, 'false',
                        NULL, ?12, NULL, NULL{placeholders})"
                ),
                values.as_slice(),
            )?;
        }
        for change in &write.updates {
            let change_modified = change
                .modified
                .map_or_else(|| modified.clone(), modified_text);
            let set_note = match &change.note {
                NoteChange::Keep => None,
                NoteChange::Set(note) => Some(note),
            };
            let (kind_, color_) = (set_note.map_or("", kind), color::to_kobo(change.color));
            let mut optional = columns.kind_and_color(&kind_, &color_);
            match set_note {
                // Not UI text: a column of the device database.
                Some(note) => optional.push(("Annotation", note)),
                // Not UI text: a column of the device database.
                None => optional.retain(|(name, _)| *name != "Type"),
            }
            let set: String = optional
                .iter()
                .zip(3..)
                .map(|((name, _), n)| format!(", {name} = ?{n}"))
                .collect();
            let mut values: Vec<&dyn ToSql> = vec![&change.id, &change_modified];
            values.extend(optional.iter().map(|(_, value)| *value));
            let rows = tx.execute(
                &format!(
                    "UPDATE Bookmark SET DateModified = ?2{set}
                     WHERE BookmarkID = ?1"
                ),
                values.as_slice(),
            )?;
            if rows != 1 {
                return Err(KoboError::Invalid(format!(
                    // Not UI text: an error of the read-back check, for developers.
                    "highlight {} is not on the Kobo",
                    change.id
                )));
            }
        }
        for id in &write.deletes {
            tx.execute("DELETE FROM Bookmark WHERE BookmarkID = ?1", [id])?;
        }
        for book in &write.books {
            let place = places.get(&book.content_id);
            write_book_values(&tx, &layout, book, place, &modified)?;
        }
        for change in &write.details {
            crate::send::write_details(&tx, &layout, change)?;
        }
        // `WordList.DateCreated` exists from database version 138.
        // Not UI text: the names of a table and a column of the device database.
        let dated = layout.has("WordList", "DateCreated");
        for word in &write.word_inserts {
            if dated {
                tx.execute(
                    "INSERT INTO WordList (Text, VolumeId, DictSuffix, DateCreated)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![
                        word.text,
                        word.volume_id,
                        word.dict_suffix,
                        modified_text(word.created)
                    ],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO WordList (Text, VolumeId, DictSuffix) VALUES (?1, ?2, ?3)",
                    params![word.text, word.volume_id, word.dict_suffix],
                )?;
            }
        }
        for word in &write.word_updates {
            let rows = if dated {
                tx.execute(
                    "UPDATE WordList SET VolumeId = ?2, DateCreated = ?3 WHERE Text = ?1",
                    params![word.text, word.volume_id, modified_text(word.created)],
                )?
            } else {
                tx.execute(
                    "UPDATE WordList SET VolumeId = ?2 WHERE Text = ?1",
                    params![word.text, word.volume_id],
                )?
            };
            if rows != 1 {
                return Err(KoboError::Invalid(format!(
                    // Not UI text: an error of the read-back check, for developers.
                    "the word “{}” is not on the Kobo",
                    word.text
                )));
            }
        }
        for text in &write.word_deletes {
            tx.execute("DELETE FROM WordList WHERE Text = ?1", [text])?;
        }
        // The layout check of `write_annotations` makes sure that the collection tables
        // exist: every database version from 51 on has them. The check below stays as a
        // second guard.
        if (!write.collection_adds.is_empty() || !write.collection_removes.is_empty())
            && !schema.collections().exists
        {
            return Err(KoboError::Invalid(
                text!("kobo-lacks-collections").to_owned(),
            ));
        }
        // One scan of `Shelf` gives the state and the `InternalName` of each collection of
        // the write ([`collections::collection_states`]).
        let names: HashSet<&str> = write
            .collection_adds
            .iter()
            .chain(&write.collection_removes)
            .map(|member| member.collection.as_str())
            .collect();
        let mut states = collections::collection_states(&tx, &names)?;
        let mut taken = collections::taken_keys(&tx, &names)?;
        for member in &write.collection_adds {
            add_to_collection(&tx, &layout, member, &modified, &mut states, &mut taken)?;
        }
        for member in &write.collection_removes {
            let shelf = shelf_name(&states, member);
            // The row stays as deleted, as the Kobo marks its own deletions.
            tx.execute(
                "UPDATE ShelfContent SET _IsDeleted = 'true', _IsSynced = 'false',
                    DateModified = ?3
                 WHERE ShelfName = ?1 AND ContentId = ?2",
                params![shelf, member.content_id, modified],
            )?;
        }
        check(&tx, write, places)?;
        stops::reached(Step::Written)?;
        tx.commit()?;
        stops::reached(Step::Committed)?;
        // Fold the WAL into the database file, so the Kobo finds no `-wal` file.
        let _: rusqlite::Result<(i64, i64, i64)> =
            conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            });
        // The deadline ends before the connection closes: the close folds the WAL into
        // the database file, and an interrupt must not stop it.
        drop(deadline);
        drop(conn);
        stops::reached(Step::CheckedOut)?;
        // The second check reads the database file as the Kobo will. A read-write
        // connection closes last: SQLite then removes the WAL files (a read-only
        // connection cannot).
        // A `-journal` file that names a super-journal fails the check after the commit:
        // the backup goes back, and its restore removes the journal.
        let database = self.checked_database()?;
        ryn_device::database::check_journal(&database, || {
            KoboError::AfterCommit(Box::new(damaged()))
        })?;
        let reread = Connection::open(database)?;
        let reread_deadline = Deadline::start(&reread, WRITE_TIME_LIMIT);
        let checked = stops::reached(Step::CheckAfterCommit)
            .and_then(|()| check(&reread, write, places))
            .map_err(|e| KoboError::AfterCommit(Box::new(e)));
        drop(reread_deadline);
        drop(reread);
        // The commit removed the journal of SQLite, and the close removed the WAL files.
        // SQLite does not sync the folder after a removal: a power loss could bring the
        // journal back, and the next open would roll the sync back. The folder syncs before
        // the sync counts as done.
        let folder = self.mount.join(crate::files::FOLDER);
        ryn_api::fs_temp::sync_folder_checked(&folder).map_err(crate::io_error(&folder))?;
        checked
    }
}

/// The most book files that a message of the books that the Kobo is still adding names.
const NAMED_FILES: usize = 5;

/// The book files `files` of the device that the Kobo has not added yet, as a message
/// names them: the first [`NAMED_FILES`] keys, then `…` if there are more.
pub fn adding_list(files: &[String]) -> String {
    let mut list = files
        .iter()
        .take(NAMED_FILES)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if files.len() > NAMED_FILES {
        list.push_str(", …");
    }
    list
}

/// The error of a write that waits for the Kobo to add the books `files`. The message
/// names the files, so the user can find a file that the Kobo never adds.
pub(crate) fn still_adding(files: &[String], highlights: bool) -> KoboError {
    let list = adding_list(files);
    let count = files.len();
    KoboError::Invalid(if highlights {
        text!(
            "kobo-still-adding-highlights-files",
            files = list.as_str(),
            count = count
        )
    } else {
        text!(
            "kobo-still-adding-files",
            files = list.as_str(),
            count = count
        )
    })
}

/// The place where the Kobo opens a book: the `ContentID` of a chapter row, and the share
/// of the chapter before the place (0 to 1).
///
/// The Kobo writes the place (`ChapterIDBookmarked`) and the progress together when the
/// reader turns a page. If a write changed only `___PercentRead`, the Kobo would open the
/// book at its old place and write the progress of that place again at the next page. So
/// progress to a Kobo also moves the place. `ChapterIDBookmarked` gets the `ContentID` of
/// the chapter row, with no position in the chapter, so the Kobo opens the chapter at its
/// start; `CurrentChapterProgress` (from database version 77) gets the share. For an
/// Adobe-rendered EPUB, `ChapterIDBookmarked` holds an Adobe location (firmware 4.17 and
/// later), which Readwyn does not make. The form follows the private note `kobo-rows.md`;
/// no device confirmed it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Place {
    chapter: String,
    share: f64,
}

/// The place of each book of a write whose progress changes, by the `ContentID` of the book.
pub(crate) type Places = HashMap<String, Place>;

impl KoboDevice {
    /// The places of the books of `write` whose progress changes ([`KoboDevice::place_at`]).
    fn places(&self, write: &DeviceWrite) -> Places {
        write
            .books
            .iter()
            .filter_map(|book| {
                let (percent, _) = book.progress?;
                let place = self.place_at(&book.content_id, percent)?;
                Some((book.content_id.clone(), place))
            })
            .collect()
    }

    /// The place at `percent` of the book `content_id` on the device: the chapter at that
    /// share of the text of the KEPUB on the device, and the share of the chapter, as
    /// Readwyn counts the progress (`ryn_api::reading_place::place_at_share`). `None` for a
    /// book that is not a KEPUB, a file that is not there or does not read, or a chapter
    /// without a row: the write then sets the progress and keeps the place.
    fn place_at(&self, content_id: &str, percent: u8) -> Option<Place> {
        let (path, on_card) = crate::raw_place(content_id)?;
        if !path.to_ascii_lowercase().ends_with(".kepub.epub")
            || !ryn_device::files::stays_inside(path)
        {
            return None;
        }
        let root = if on_card {
            self.card.as_deref()?
        } else {
            self.mount.as_path()
        };
        // The finder never goes through a symbolic link.
        let file = ryn_device::files::FileFinder::new().find(root, path)?;
        if !fs::symlink_metadata(&file).is_ok_and(|m| m.is_file()) {
            return None;
        }
        let text = ryn_formats::BookText::open(&file).ok()?;
        let lengths: Vec<u32> = text
            .spine()
            .iter()
            .map(|entry| text.chapter(entry).map_or(0, |c| c.len() as u32))
            .collect();
        let share = f32::from(percent.min(100)) / 100.0;
        let (index, offset) = ryn_api::reading_place::place_at_share(share, &lengths);
        let entry = text.spine().get(index as usize)?;
        let chapter = self.chapter_content_id(content_id, entry).ok().flatten()?;
        let length = lengths[index as usize];
        Some(Place {
            chapter,
            share: if length == 0 {
                0.0
            } else {
                f64::from(offset) / f64::from(length)
            },
        })
    }

    /// Puts the backup `backup` of a guarded write (a `KoboReader.sqlite` of
    /// `kobo-backups/`) back in the place of the device database: the state before the
    /// write. The backup goes to a temporary file beside the database. Then the changes in
    /// the `-wal` or `-journal` file of the device database go into that database, and the
    /// `-wal`, `-shm`, and `-journal` files go ([`KoboDevice::fold_and_remove_journals`]):
    /// SQLite would put their pages over the database of the backup. Then the temporary
    /// file syncs, and one rename puts it in place (`ryn_device::files::commit`). A stop
    /// before the rename keeps the database of the write, and a stop after it the database
    /// of the backup. A backup with a `-wal` or `-journal` file is folded into one file on
    /// the Mac first ([`fold_backup`]), so the committed changes of the Kobo come back too.
    pub(crate) fn restore(&self, backup: &Path) -> Result<(), KoboError> {
        let database = self.checked_database()?;
        let folded = fold_backup(backup)?;
        let source = folded.as_ref().map_or_else(
            || backup.to_owned(),
            |dir| dir.path().join(crate::files::DATABASE_NAME),
        );
        let temp = ryn_device::files::temp_file_of(&database);
        let copied = (|| -> Result<(), KoboError> {
            let input = fs::File::open(&source).map_err(mac_error(&source))?;
            let mut source_read = Watched {
                inner: input,
                failed: false,
            };
            let mut out = ryn_device::files::new_temp_file(&temp)?;
            match std::io::copy(&mut source_read, &mut out) {
                Ok(_) => {}
                Err(error) if source_read.failed => return Err(mac_error(&source)(error)),
                Err(error) => return Err(io_error(&temp)(error)),
            }
            drop(out);
            stops::reached(Step::RestoreCopied)?;
            self.fold_and_remove_journals(&database)?;
            stops::reached(Step::RestoreFolded)?;
            ryn_device::files::commit(&temp, &database)?;
            Ok(())
        })();
        if let Err(error) = copied {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        stops::reached(Step::RestoreRenamed)
    }

    /// [`KoboDevice::fold_and_remove_journals`] for a caller that puts another database in
    /// place of the device database, after its backup: the write-back of a sync through
    /// another Mac (`ryn_client::device`). The device then holds its committed state in the
    /// database file until the new database comes.
    pub fn fold_journals(&self) -> Result<(), KoboError> {
        let database = self.checked_database()?;
        self.fold_and_remove_journals(&database)
    }

    /// Puts the changes in the `-wal` or `-journal` file of the device database `database`
    /// into it, removes its `-wal`, `-shm`, and `-journal` files, and syncs the folder: the
    /// removal is on the disk before the caller renames another database into place.
    ///
    /// A database that is too damaged to take the changes only loses the files: the backup
    /// of the caller holds the database with these files. After each other error (a
    /// disk error, another program that holds the database), the files stay.
    fn fold_and_remove_journals(&self, database: &Path) -> Result<(), KoboError> {
        let beside = |suffix: &str| {
            let mut name = database.as_os_str().to_owned();
            name.push(suffix);
            PathBuf::from(name)
        };
        let has_changes = ["-wal", "-journal"]
            .iter()
            .any(|suffix| fs::symlink_metadata(beside(suffix)).is_ok_and(|m| m.len() > 0));
        if has_changes {
            match fold_in_place(database) {
                // The error of a damaged database.
                Ok(()) | Err(KoboError::Invalid(_)) => {}
                Err(error) => return Err(error),
            }
        }
        for suffix in ["-wal", "-shm", "-journal"] {
            let path = beside(suffix);
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(io_error(&path)(error)),
            }
        }
        let folder = self.mount.join(crate::files::FOLDER);
        ryn_api::fs_temp::sync_folder_checked(&folder).map_err(io_error(&folder))
    }
}

impl KoboDevice {
    /// The suffix of the names of the backups of this Kobo: the start of its ID
    /// (`ryn_device::backups::device_suffix`). The backups of each Kobo stay apart. A Kobo
    /// without an ID gets no suffix.
    pub fn backup_suffix(&self) -> String {
        ryn_device::backups::device_suffix("", self.device_id().as_deref())
    }

    /// Puts the database of the backup folder `backup` back on the Kobo.
    /// A Kobo backup holds `KoboReader.sqlite`, and its `-wal` or `-journal` file if the
    /// file was not empty. The caller checks that the backup is of this Kobo. The steps:
    ///
    /// 1. The files of the backup go to a temporary folder of the Mac, and the changes of
    ///    the `-wal` or `-journal` file go into the copy ([`copy_of_backup`]). A backup
    ///    database that is damaged or that is not a Kobo database is refused with
    ///    `kobo-damaged-backup`, and nothing is written.
    /// 2. The database of the Kobo goes to a new backup ([`KoboDevice::backup`]): a restore
    ///    of that backup undoes the restore. The database of the Kobo needs no check: a
    ///    restore can replace a damaged database.
    /// 3. The journal files of SQLite go, and the copy replaces the database of the Kobo
    ///    through a temporary file, a sync, and a rename ([`KoboDevice::restore`]).
    ///
    /// The answer is the folder of the new backup.
    pub fn restore_backup(
        &self,
        backup: &Path,
        backup_root: &Path,
        at: Timestamp,
    ) -> Result<PathBuf, KoboError> {
        let damaged = || KoboError::Invalid(text!("kobo-damaged-backup").to_owned());
        // The copy comes first: the prune of the new backup can remove the folder of
        // `backup`.
        let copy =
            copy_of_backup(&backup.join(crate::files::DATABASE_NAME)).map_err(
                |error| match error {
                    KoboError::Database(_) => damaged(),
                    error => error,
                },
            )?;
        let source = copy.path().join(crate::files::DATABASE_NAME);
        {
            let conn = Connection::open_with_flags(
                ryn_device::database::immutable_uri(&source),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY
                    | rusqlite::OpenFlags::SQLITE_OPEN_URI
                    | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )
            .map_err(|_| damaged())?;
            let first = conn
                .query_row("PRAGMA quick_check(1)", [], |r| {
                    Ok(crate::schema::lossy(r.get_ref(0)?))
                })
                .map_err(|_| damaged())?;
            if first.as_deref() != Some("ok") {
                return Err(damaged());
            }
            let schema = Schema::read(&conn).map_err(|_| damaged())?;
            schema.require_content().map_err(|_| damaged())?;
        }
        let _write = ryn_device::facts::begin_write(&self.mount);
        let undo = self.backup(backup_root, at)?;
        self.restore(&source)?;
        Ok(undo
            .parent()
            .map_or_else(|| undo.clone(), Path::to_path_buf))
    }
}

/// The backup `backup` with the changes of its `-wal` or `-journal` file in one database file
/// ([`copy_of_backup`]). `None` if the backup has no such file: the database file of the
/// backup holds each change.
fn fold_backup(backup: &Path) -> Result<Option<tempfile::TempDir>, KoboError> {
    let has_changes = crate::files::DATABASE_CHANGES
        .iter()
        .any(|(_, name)| fs::symlink_metadata(backup.with_file_name(name)).is_ok());
    if !has_changes {
        return Ok(None);
    }
    copy_of_backup(backup).map(Some)
}

/// A copy of the backup database `backup`, and of its `-wal` and `-journal` files if it has
/// them, in a new temporary folder of the Mac. SQLite puts the changes of the `-wal` file into
/// the copy of the database, `KoboReader.sqlite` in the folder, or rolls the copy back with
/// the `-journal` file. A `-journal` file that names a super-journal is refused: after the
/// rollback, SQLite would delete the file of that name. A file that is not a regular file or
/// that is larger than [`MAX_BACKUP_FILE`] is refused. An error of a file of the Mac is a
/// fault of the Mac.
fn copy_of_backup(backup: &Path) -> Result<tempfile::TempDir, KoboError> {
    let temp = std::env::temp_dir();
    let folder = tempfile::tempdir().map_err(mac_error(&temp))?;
    let copy = folder.path().join(crate::files::DATABASE_NAME);
    let mut has_changes = false;
    let changes = crate::files::DATABASE_CHANGES
        .map(|(_, name)| (backup.with_file_name(name), folder.path().join(name), false));
    for (from, to, needed) in
        std::iter::once((backup.to_owned(), copy.clone(), true)).chain(changes)
    {
        match fs::symlink_metadata(&from) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && !needed => continue,
            Err(error) => return Err(mac_error(&from)(error)),
            Ok(meta) if !meta.is_file() => return Err(not_a_file(&from)),
            Ok(meta) if meta.len() > MAX_BACKUP_FILE => {
                return Err(too_large(&from, MAX_BACKUP_FILE));
            }
            Ok(_) => {}
        }
        fs::copy(&from, &to).map_err(mac_error(&from))?;
        has_changes |= !needed;
    }
    if has_changes {
        ryn_device::database::check_journal(&copy, || {
            KoboError::Invalid(text!("kobo-damaged-backup").to_owned())
        })?;
        let conn = Connection::open(&copy)?;
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
            r.get::<_, i64>(0)
        })?;
        // The close of the last connection removes the `-wal` file of the copy.
        drop(conn);
    }
    Ok(folder)
}

/// Puts the changes in the `-wal` file of the device database `database` into the database
/// file with a checkpoint, or rolls the database back with its `-journal` file, as the next
/// open by the Kobo does. The error of a damaged database is [`damaged`].
fn fold_in_place(database: &Path) -> Result<(), KoboError> {
    ryn_device::database::check_journal(database, damaged)?;
    let folded = Connection::open(database).and_then(|conn| {
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
            r.get::<_, i64>(0)
        })
    });
    match folded {
        Ok(0) => Ok(()),
        // Another program holds the database: the `-wal` file keeps its changes.
        Ok(_) => Err(KoboError::Database(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
            None,
        ))),
        // The general error of SQLite: the statement is right, so the schema is not.
        Err(rusqlite::Error::SqliteFailure(e, _)) if e.code == rusqlite::ErrorCode::Unknown => {
            Err(damaged())
        }
        Err(error) => Err(damage_or(error)),
    }
}

/// The error of a device database that a write refuses: `kobo-damaged-write`. A
/// `-journal` file that names a super-journal is such a database: after a rollback of the
/// journal, SQLite would delete the file of that name (`ryn_device::database`).
fn damaged() -> KoboError {
    KoboError::Invalid(text!("kobo-damaged-write").to_owned())
}

/// The result of `PRAGMA quick_check(1)` of the device database before a write: its first
/// row, or the error of the check.
pub(crate) fn pages_check(first: rusqlite::Result<Option<String>>) -> Result<(), KoboError> {
    if first.map_err(damage_or)?.as_deref() != Some("ok") {
        return Err(damaged());
    }
    Ok(())
}

/// The error `error` of SQLite on the device database: [`damaged`] only for an error that
/// tells of damage. A disk error keeps its fault, and a check that ran past its time limit
/// is a database that does not read.
fn damage_or(error: rusqlite::Error) -> KoboError {
    match &error {
        rusqlite::Error::SqliteFailure(e, _)
            if matches!(
                e.code,
                rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase
            ) =>
        {
            damaged()
        }
        _ => KoboError::Database(error),
    }
}

/// The longest time that one connection of a guarded write may run its statements: 5
/// seconds. A real write changes some hundred rows by their keys and takes well under a
/// second, also over USB. A trigger or a view of a prepared device database can run
/// without end inside the write; the deadline interrupts it, the transaction rolls back,
/// and the write ends with an error, so the device is no longer marked as written to and
/// eject works.
const WRITE_TIME_LIMIT: Duration = Duration::from_secs(5);

/// The largest device database, and the largest `-wal` file, that a guarded write copies
/// to the Mac before it writes: 1 GiB. The database of a real Kobo is a few MB (6 MB on a
/// Kobo with highlights in colour). The limit bounds the disk space of one backup.
pub const MAX_BACKUP_FILE: u64 = 1 << 30;

/// The error of a file or a folder of the Mac in a step of the Kobo (a backup in
/// `kobo-backups`): the message of the fault of the Mac (`ryn_device::mac_error`), never a
/// fault of the e-reader.
pub(crate) fn mac_error(path: &Path) -> impl FnOnce(std::io::Error) -> KoboError + '_ {
    move |error| KoboError::from(ryn_device::mac_error(path)(error))
}

/// A reader that remembers whether a read failed: a copy tells a read error of its source
/// from a write error of its target.
struct Watched<R> {
    inner: R,
    failed: bool,
}

impl<R: std::io::Read> std::io::Read for Watched<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buf);
        if read.is_err() {
            self.failed = true;
        }
        read
    }
}

/// Copies `from` (a file of the Kobo) to `to` (a file of the Mac) through a temporary file
/// beside `to`, then syncs the file and its folder (`ryn_device::files::write_through`): a
/// stopped copy leaves no partial backup. A read error of `from` is an error of the Kobo. An
/// error of the temporary file, of `to`, or of their folder is a fault of the Mac.
pub(crate) fn copy_durably(from: &Path, to: &Path) -> Result<(), KoboError> {
    // The open does not follow a link or wait for a pipe
    // (`ryn_device::files::open_device_file`). If another entry than a regular file took the
    // place of the file after its check, the error is the message of that check.
    let file = ryn_device::files::open_device_file(from).map_err(|error| {
        if fs::symlink_metadata(from).is_ok_and(|m| !m.is_file()) {
            not_a_file(from)
        } else {
            io_error(from)(error)
        }
    })?;
    // The file can grow after its check: the size of the open file is checked again, and
    // the copy reads at most the limit.
    if file.metadata().map_err(io_error(from))?.len() > MAX_BACKUP_FILE {
        return Err(too_large(from, MAX_BACKUP_FILE));
    }
    copy_durably_from(file, from, to, MAX_BACKUP_FILE)
}

/// [`copy_durably`] from the open file `file` of `from`, which must hold at most `limit`
/// bytes. If more bytes come, the copy fails with the message of a file that is too large,
/// and no backup stays.
fn copy_durably_from(
    file: impl std::io::Read,
    from: &Path,
    to: &Path,
    limit: u64,
) -> Result<(), KoboError> {
    let mut source = Watched {
        inner: file.take(limit + 1),
        failed: false,
    };
    let mut larger = false;
    let temp = ryn_device::files::temp_file_of(to);
    let written = ryn_device::files::write_through(&temp, to, |file| {
        if std::io::copy(&mut source, file)? > limit {
            larger = true;
            return Err(std::io::Error::other(
                // Not UI text: an error for developers: the caller gives the message.
                "the file is larger than the limit",
            ));
        }
        Ok(())
    });
    if larger {
        return Err(too_large(from, limit));
    }
    match written {
        Ok(()) => Ok(()),
        Err(ryn_device::DeviceError::Io { source: error, .. }) if source.failed => {
            Err(io_error(from)(error))
        }
        Err(ryn_device::DeviceError::Io {
            path,
            source: error,
        }) => Err(mac_error(&path)(error)),
        Err(error) => Err(KoboError::from(error)),
    }
}

/// Refuses a file to back up that is not a regular file or that is larger than
/// [`MAX_BACKUP_FILE`]. The check does not follow a symbolic link: a link is refused, so
/// a link to a device file such as `/dev/zero` cannot make the copy endless, and a link
/// to a file of the Mac is neither copied nor written over by a restore.
pub(crate) fn check_backup_file(path: &Path) -> Result<(), KoboError> {
    let meta = fs::symlink_metadata(path).map_err(io_error(path))?;
    if !meta.is_file() {
        return Err(not_a_file(path));
    }
    if meta.len() > MAX_BACKUP_FILE {
        return Err(too_large(path, MAX_BACKUP_FILE));
    }
    Ok(())
}

/// The error of a file to back up that is not a regular file.
fn not_a_file(path: &Path) -> KoboError {
    KoboError::Invalid(text!(
        "kobo-not-a-file-write",
        path = path.display().to_string()
    ))
}

/// The error of a file to back up that is larger than `limit` bytes.
fn too_large(path: &Path, limit: u64) -> KoboError {
    KoboError::Invalid(text!(
        "kobo-too-large-write",
        path = path.display().to_string(),
        size = limit >> 20
    ))
}

/// Interrupts every statement of a connection after a time limit, until it drops. The
/// guarded write ([`WRITE_TIME_LIMIT`]) and each connection for reading
/// ([`crate::READ_TIME_LIMIT`]) use it.
pub(crate) struct Deadline {
    stop: Arc<(Mutex<bool>, Condvar)>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Deadline {
    pub(crate) fn start(conn: &Connection, limit: Duration) -> Deadline {
        #[cfg(test)]
        let limit = TEST_TIME_LIMIT.get().unwrap_or(limit);
        let handle = conn.get_interrupt_handle();
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let shared = Arc::clone(&stop);
        let thread = std::thread::Builder::new()
            .name("kobo-deadline".to_owned())
            .spawn(move || {
                let (lock, changed) = &*shared;
                let end = Instant::now() + limit;
                let mut stopped = lock.lock();
                while !*stopped {
                    let now = Instant::now();
                    let wait = if now >= end {
                        // Again and again: SQLite drops an interrupt that comes between
                        // two statements.
                        handle.interrupt();
                        Duration::from_millis(50)
                    } else {
                        end - now
                    };
                    changed.wait_for(&mut stopped, wait);
                }
            })
            .ok();
        Deadline { stop, thread }
    }
}

#[cfg(test)]
thread_local! {
    /// A test sets it on its own thread: each [`Deadline`] that starts on that thread has
    /// this limit in place of [`WRITE_TIME_LIMIT`] or [`crate::READ_TIME_LIMIT`]. A test of a
    /// large read or write measures the CPU time of the work (`ryn_test_rules::cpu`), and
    /// the limit on the clock must not stop the work on a busy server.
    pub(crate) static TEST_TIME_LIMIT: std::cell::Cell<Option<Duration>> =
        const { std::cell::Cell::new(None) };
}

impl Drop for Deadline {
    fn drop(&mut self) {
        let (lock, changed) = &*self.stop;
        *lock.lock() = true;
        changed.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
#[path = "write_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "write_read_back_check_tests.rs"]
mod write_read_back_check_tests;

#[cfg(test)]
#[path = "write_backup_faults_of_the_mac_tests.rs"]
mod backup_faults_of_the_mac_tests;

#[cfg(test)]
#[path = "write_backup_of_another_entry_tests.rs"]
mod backup_of_another_entry_tests;

#[cfg(test)]
#[path = "write_stops_tests.rs"]
mod stops_tests;

#[cfg(test)]
#[path = "write_refusals_tests.rs"]
mod refusals_tests;

#[cfg(test)]
#[path = "write_place_tests.rs"]
mod place_tests;

#[cfg(test)]
#[path = "write_highlights_over_limit_tests.rs"]
mod highlights_over_limit_tests;

#[cfg(test)]
#[path = "write_restore_backup_tests.rs"]
mod restore_backup_tests;

#[cfg(test)]
#[path = "write_backup_holds_the_journal_tests.rs"]
mod backup_holds_the_journal_tests;

/// Copies each file `(from, to)` of one backup into its staging folder `folder`
/// ([`copy_durably`]). If a copy fails, the folder goes before the error returns: a backup
/// without all its files (a database without its `-wal` file) does not match the device.
fn copy_backup(folder: &Path, files: &[(PathBuf, PathBuf)]) -> Result<(), KoboError> {
    for (from, to) in files {
        if let Err(error) = copy_durably(from, to) {
            let _ = ryn_api::fs_temp::remove_folder(folder);
            return Err(error);
        }
    }
    Ok(())
}
