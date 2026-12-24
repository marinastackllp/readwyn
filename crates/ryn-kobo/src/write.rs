//! The rows look like the rows that the Kobo writes itself for a KEPUB book (the private note
//! `kobo-rows.md`).
//! `StartOffset` and `EndOffset` count UTF-16 units of the text of the span as an XML parser reads
//! it: a CR LF of the file is one unit.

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
use crate::schema::{Part, Schema, integer, lossy};
pub use crate::send::DetailsChange;
use crate::stops::{self, Step};
use crate::{KoboDevice, KoboError, color, read_error, write_error};

#[derive(Debug, Clone, PartialEq)]
pub struct NewBookmark {
    pub id: String,
    pub volume_id: String,
    pub content_id: String,
    pub start: (String, u32),
    pub end: (String, u32),
    pub text: String,
    pub note: Option<String>,
    pub chapter_progress: f64,
    pub created: Timestamp,
    /// The Kobo shows this date in its list of annotations, so it is the time of the highlight, not
    /// of the sync.
    pub modified: Timestamp,
    pub color: HighlightColor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteChange {
    Keep,
    Set(Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkChange {
    pub id: String,
    pub note: NoteChange,
    pub color: HighlightColor,
    /// `None` writes the time of the write.
    pub modified: Option<Timestamp>,
}

/// `None` leaves the value on the Kobo as it is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BookChange {
    pub content_id: String,
    /// 0 unread, 1 reading, 2 finished.
    pub read_status: Option<i64>,
    pub progress: Option<(u8, Option<Timestamp>)>,
    /// Whole stars, 1 to 5.
    pub rating: Option<u8>,
    pub time_spent_seconds: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewWord {
    pub text: String,
    pub volume_id: String,
    pub dict_suffix: String,
    pub created: Timestamp,
}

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
    pub word_deletes: Vec<String>,
    pub collection_adds: Vec<Membership>,
    pub collection_removes: Vec<Membership>,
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

    /// A table that does not exist stays in the write, which then fails.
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
    pub backup: PathBuf,
    pub inserted: u32,
    pub updated: u32,
    pub deleted: u32,
    pub books: u32,
    pub words_inserted: u32,
    pub words_updated: u32,
    pub words_deleted: u32,
    pub collections_added: u32,
    pub collections_removed: u32,
    pub left_out: Vec<Part>,
}

/// UTC, milliseconds, no zone, as `DateCreated`.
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

fn hidden_sql() -> String {
    // Not UI text: a part of a statement of SQL.
    crate::device_flag_sql("Hidden")
}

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

type CheckedRow = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<i64>,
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
                lossy(r.get_ref(0)?),
                lossy(r.get_ref(1)?),
                lossy(r.get_ref(2)?),
                lossy(r.get_ref(3)?),
                integer(r.get_ref(4)?),
                lossy(r.get_ref(5)?),
                integer(r.get_ref(6)?),
                r.get(7)?,
            ))
        },
    )
    .optional()
}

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
        // The Kobo opens the book at `ChapterIDBookmarked`: without the place, it opens at the old
        // place and writes its own progress again at the next page.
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

type CheckedBook = (i64, i64, Option<String>, i64, Option<i64>);

/// `rated`: the write set a rating, so the table takes a write. A `ratings` table that is a view
/// stays unread.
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
            Some(new.content_id.clone()),
            Some(new.text.clone()),
            new.note.clone(),
            columns.kind.then(|| kind(&new.note).to_owned()),
            columns.color.then(|| color::to_kobo(new.color)),
            Some(new.start.0.clone()),
            Some(i64::from(new.start.1)),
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

/// `_IsSynced` is false for a new collection: the cloud does not know it, so the next cloud sync
/// keeps it.
fn add_to_collection(
    tx: &rusqlite::Transaction,
    layout: &Layout,
    (member, maker): (&Membership, &str),
    modified: &str,
    states: &mut HashMap<String, collections::CollectionState>,
    taken: &mut HashSet<String>,
) -> Result<(), KoboError> {
    if collections::is_system_collection(&member.collection) {
        return Err(KoboError::Invalid(collections::system_collection_reason(
            maker,
            &member.collection,
        )));
    }
    let state = states.entry(member.collection.clone()).or_default();
    let shelf = if let Some(live) = state.live.first() {
        live.clone()
    } else {
        let internal = if let Some(deleted) = state.deleted.take() {
            tx.execute(
                "UPDATE Shelf SET _IsDeleted = 'false', _IsVisible = 'true', LastModified = ?2
                 WHERE Name = ?1 AND InternalName = ?3",
                params![member.collection, modified, deleted],
            )?;
            deleted
        } else {
            // A collection that the user renamed on the Kobo keeps its old `InternalName`: with that
            // name, a new collection would take its books.
            let internal = if taken.contains(&member.collection) {
                uuid::Uuid::new_v4().to_string()
            } else {
                member.collection.clone()
            };
            taken.insert(internal.clone());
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
            internal
        };
        state.live.push(internal.clone());
        internal
    };
    tx.execute(
        "INSERT INTO ShelfContent (ShelfName, ContentId, DateModified, _IsDeleted, _IsSynced)
         VALUES (?1, ?2, ?3, 'false', 'false')
         ON CONFLICT (ShelfName, ContentId) DO UPDATE SET _IsDeleted = 'false',
            _IsSynced = 'false', DateModified = excluded.DateModified",
        params![shelf, member.content_id, modified],
    )?;
    Ok(())
}

impl KoboDevice {
    pub fn adding_books(&self) -> Result<bool, KoboError> {
        Ok(!self.books_being_added()?.is_empty())
    }

    pub fn books_being_added(&self) -> Result<Vec<String>, KoboError> {
        let mut keys: Vec<String> = self
            .list_books_checked()?
            .iter()
            .filter(|b| !b.in_database)
            .map(ryn_device::DeviceBook::key)
            .collect();
        keys.sort();
        Ok(keys)
    }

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
        let ids: Vec<String> = stmt
            .query_map(rusqlite::params![volume_id, crate::MAX_TEXT_BYTES], |r| {
                Ok(crate::schema::exact(r.get_ref(0)?))
            })?
            .filter_map(Result::transpose)
            .collect::<Result<_, _>>()?;
        let entry = ryn_device::nfc(entry);
        let volume_id = ryn_device::nfc(volume_id);
        Ok(ids.into_iter().find(|id| {
            let id = ryn_device::nfc(id);
            let id = crate::kepub::without_anchor(&volume_id, &id);
            id.ends_with(&format!("!{entry}"))
                || id.ends_with(&format!(")/{entry}"))
                || id.ends_with(&format!("){entry}"))
                || crate::kepub::chapter_entry(volume_id.trim_start_matches("file://"), id)
                    .is_some_and(|e| ryn_device::nfc(&e) == entry)
        }))
    }

    /// Such a highlight is on the device: a sync does not take it as deleted there, and an insert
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

    /// In a database whose pages do not check, two tables can share one B-tree: a write into one
    /// then changes the other.
    fn checked_for_writing(&self) -> Result<Schema, KoboError> {
        let (conn, schema) = self.open_checked()?;
        pages_check(conn.query_row("PRAGMA quick_check(1)", [], |r| {
            Ok(crate::schema::lossy(r.get_ref(0)?))
        }))?;
        Ok(schema)
    }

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
            if metadata.len() > 0 {
                changes.push((path, name));
            }
        }
        // The backup is durable before the first write to the e-reader: a power loss after the
        // write keeps it whole.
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
        prune_backups(backup_root, &suffix, &folder).map_err(mac_error(backup_root))?;
        Ok(folder.join(crate::files::DATABASE_NAME))
    }

    pub fn write_annotations(
        &self,
        write: &DeviceWrite,
        backup_root: &Path,
        now: Timestamp,
    ) -> Result<WriteReport, KoboError> {
        self.check_layout()?;
        let adding = self.books_being_added()?;
        if !adding.is_empty() {
            return Err(still_adding(self.maker(), &adding, true));
        }
        self.write_after_checks(write, backup_root, now)
    }

    /// The caller first checks the layout and the books that the Kobo is still adding, as
    /// [`KoboDevice::write_annotations`] does.
    pub(crate) fn write_after_checks(
        &self,
        write: &DeviceWrite,
        backup_root: &Path,
        now: Timestamp,
    ) -> Result<WriteReport, KoboError> {
        // The check comes before the backup: no copy of a damaged database lands in the backups.
        let schema = self.checked_for_writing()?;
        let (write, left_out) = write.writable(&schema);
        let write = &write;
        let places = self.places(write);
        let _write = ryn_device::facts::begin_write(&self.mount);
        let backup = self.backup(backup_root, now)?;
        stops::reached(Step::BackedUp)?;
        let result = self.write_checked(write, &places, now);
        if let Err(error) = result {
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
        let deadline = Deadline::start(&conn, WRITE_TIME_LIMIT);
        let schema = Schema::read(&conn)?;
        let layout = Layout::read(&conn)?;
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
            // A hidden row reads as deleted, so the library adds its highlight again: the row is
            // shown again, with no second row.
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
        if (!write.collection_adds.is_empty() || !write.collection_removes.is_empty())
            && !schema.collections().exists
        {
            return Err(KoboError::Invalid(text!(
                "kobo-lacks-collections",
                maker = self.maker()
            )));
        }
        let names: HashSet<&str> = write
            .collection_adds
            .iter()
            .chain(&write.collection_removes)
            .map(|member| member.collection.as_str())
            .collect();
        let mut states = collections::collection_states(&tx, &names)?;
        let mut taken = collections::taken_keys(&tx, &names)?;
        let maker = self.maker();
        for member in &write.collection_adds {
            add_to_collection(
                &tx,
                &layout,
                (member, maker),
                &modified,
                &mut states,
                &mut taken,
            )?;
        }
        for member in &write.collection_removes {
            let shelves = states.get(&member.collection).map(|state| &state.live);
            for shelf in shelves.into_iter().flatten() {
                // The row stays as deleted, as the Kobo marks its own deletions.
                tx.execute(
                    "UPDATE ShelfContent SET _IsDeleted = 'true', _IsSynced = 'false',
                        DateModified = ?3
                     WHERE ShelfName = ?1 AND ContentId = ?2",
                    params![shelf, member.content_id, modified],
                )?;
            }
        }
        check(&tx, write, places)?;
        stops::reached(Step::Written)?;
        tx.commit()?;
        stops::reached(Step::Committed)?;
        let _: rusqlite::Result<(i64, i64, i64)> =
            conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            });
        // The deadline ends before the connection closes: the close folds the WAL into the database
        // file, and an interrupt must not stop it.
        drop(deadline);
        drop(conn);
        stops::reached(Step::CheckedOut)?;
        // A read-write connection closes last: SQLite then removes the WAL files (a read-only
        // connection cannot).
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
        // SQLite does not sync the folder after it removes the journal: a power loss could bring
        // the journal back, and the next open would roll the sync back.
        let folder = self.mount.join(crate::files::FOLDER);
        ryn_api::fs_temp::sync_folder_checked(&folder).map_err(crate::write_error(&folder))?;
        checked
    }
}

const NAMED_FILES: usize = 5;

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

pub(crate) fn still_adding(maker: &str, files: &[String], highlights: bool) -> KoboError {
    let list = adding_list(files);
    let count = files.len();
    KoboError::Invalid(if highlights {
        text!(
            "kobo-still-adding-highlights-files",
            maker = maker,
            files = list.as_str(),
            count = count
        )
    } else {
        text!(
            "kobo-still-adding-files",
            maker = maker,
            files = list.as_str(),
            count = count
        )
    })
}

/// Only for a KEPUB: for an Adobe-rendered EPUB, `ChapterIDBookmarked` holds an Adobe location
/// (firmware 4.17 and later), which Readwyn does not make.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Place {
    chapter: String,
    share: f64,
}

pub(crate) type Places = HashMap<String, Place>;

impl KoboDevice {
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

    /// The `-wal`, `-shm`, and `-journal` files go before the rename: SQLite would put their pages
    /// over the database of the backup.
    pub(crate) fn restore(&self, backup: &Path) -> Result<(), KoboError> {
        let database = self.checked_database()?;
        let folded = fold_backup(backup, self.maker())?;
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
                Err(error) => return Err(write_error(&temp)(error)),
            }
            drop(out);
            stops::reached(Step::RestoreCopied)?;
            self.fold_and_remove_journals(&database)?;
            stops::reached(Step::RestoreFolded)?;
            ryn_device::files::commit(&temp, &database)?;
            Ok(())
        })();
        if let Err(error) = copied {
            let _ = ryn_api::fs_retry::remove_file(&temp);
            return Err(error);
        }
        stops::reached(Step::RestoreRenamed)
    }

    /// Only for a caller that has a backup and puts another database in place of the device
    /// database.
    pub fn fold_journals(&self) -> Result<(), KoboError> {
        let database = self.checked_database()?;
        self.fold_and_remove_journals(&database)
    }

    /// The folder syncs last: the removal is on the disk before the caller renames another database
    /// into place.
    /// A database that is too damaged to take the changes only loses the files: the backup of the
    /// caller holds them.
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
                Ok(()) | Err(KoboError::Invalid(_)) => {}
                Err(error) => return Err(error),
            }
        }
        for suffix in ["-wal", "-shm", "-journal"] {
            let path = beside(suffix);
            match ryn_api::fs_retry::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(write_error(&path)(error)),
            }
        }
        let folder = self.mount.join(crate::files::FOLDER);
        ryn_api::fs_temp::sync_folder_checked(&folder).map_err(write_error(&folder))
    }
}

impl KoboDevice {
    pub fn backup_suffix(&self) -> String {
        ryn_device::backups::device_suffix("", self.device_id().as_deref())
    }

    /// The caller checks that the backup is of this Kobo. The database of the Kobo needs no check:
    /// a restore can replace a damaged database.
    pub fn restore_backup(
        &self,
        backup: &Path,
        backup_root: &Path,
        at: Timestamp,
    ) -> Result<PathBuf, KoboError> {
        let maker = self.maker();
        let damaged = || KoboError::Invalid(text!("kobo-damaged-backup", maker = maker));
        // The copy comes first: the prune of the new backup can remove the folder of `backup`.
        let copy =
            copy_of_backup(&backup.join(crate::files::DATABASE_NAME), maker).map_err(|error| {
                match error {
                    KoboError::Database(_) => damaged(),
                    error => error,
                }
            })?;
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

fn fold_backup(backup: &Path, maker: &str) -> Result<Option<tempfile::TempDir>, KoboError> {
    let has_changes = crate::files::DATABASE_CHANGES
        .iter()
        .any(|(_, name)| fs::symlink_metadata(backup.with_file_name(name)).is_ok());
    if !has_changes {
        return Ok(None);
    }
    copy_of_backup(backup, maker).map(Some)
}

fn copy_of_backup(backup: &Path, maker: &str) -> Result<tempfile::TempDir, KoboError> {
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
            KoboError::Invalid(text!("kobo-damaged-backup", maker = maker))
        })?;
        let conn = Connection::open(&copy)?;
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
            r.get::<_, i64>(0)
        })?;
        drop(conn);
    }
    Ok(folder)
}

fn fold_in_place(database: &Path) -> Result<(), KoboError> {
    ryn_device::database::check_journal(database, damaged)?;
    let folded = Connection::open(database).and_then(|conn| {
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| {
            r.get::<_, i64>(0)
        })
    });
    match folded {
        Ok(0) => Ok(()),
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

fn damaged() -> KoboError {
    KoboError::Invalid(text!("kobo-damaged-write").to_owned())
}

pub(crate) fn pages_check(first: rusqlite::Result<Option<String>>) -> Result<(), KoboError> {
    if first.map_err(damage_or)?.as_deref() != Some("ok") {
        return Err(damaged());
    }
    Ok(())
}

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

/// A real write takes well under a second, also over USB. A trigger or a view of a prepared device
/// database can run without end.
const WRITE_TIME_LIMIT: Duration = Duration::from_secs(5);

/// It bounds the disk space of one backup. The database of a real Kobo has a few MB.
pub const MAX_BACKUP_FILE: u64 = 1 << 30;

pub(crate) fn mac_error(path: &Path) -> impl FnOnce(std::io::Error) -> KoboError + '_ {
    move |error| KoboError::from(ryn_device::mac_error(path)(error))
}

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

pub(crate) fn copy_durably(from: &Path, to: &Path) -> Result<(), KoboError> {
    let file = ryn_device::files::open_device_file(from).map_err(|error| {
        if fs::symlink_metadata(from).is_ok_and(|m| !m.is_file()) {
            not_a_file(from)
        } else {
            read_error(from)(error)
        }
    })?;
    if file.metadata().map_err(read_error(from))?.len() > MAX_BACKUP_FILE {
        return Err(too_large(from, MAX_BACKUP_FILE));
    }
    copy_durably_from(file, from, to, MAX_BACKUP_FILE)
}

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
            Err(read_error(from)(error))
        }
        Err(ryn_device::DeviceError::Io {
            path,
            source: error,
            ..
        }) => Err(mac_error(&path)(error)),
        Err(error) => Err(KoboError::from(error)),
    }
}

pub(crate) fn check_backup_file(path: &Path) -> Result<(), KoboError> {
    let meta = fs::symlink_metadata(path).map_err(read_error(path))?;
    if !meta.is_file() {
        return Err(not_a_file(path));
    }
    if meta.len() > MAX_BACKUP_FILE {
        return Err(too_large(path, MAX_BACKUP_FILE));
    }
    Ok(())
}

fn not_a_file(path: &Path) -> KoboError {
    KoboError::Invalid(text!(
        "kobo-not-a-file-write",
        path = path.display().to_string()
    ))
}

fn too_large(path: &Path, limit: u64) -> KoboError {
    KoboError::Invalid(text!(
        "kobo-too-large-write",
        path = path.display().to_string(),
        size = limit >> 20
    ))
}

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
                        // Again and again: SQLite drops an interrupt that comes between two
                        // statements.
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

fn copy_backup(folder: &Path, files: &[(PathBuf, PathBuf)]) -> Result<(), KoboError> {
    for (from, to) in files {
        if let Err(error) = copy_durably(from, to) {
            let _ = ryn_api::fs_temp::remove_folder(folder);
            return Err(error);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "write_folder_read_faults_tests.rs"]
mod folder_read_faults_tests;
