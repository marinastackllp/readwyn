//! The rows that reading stats and year in review count (`docs/reading/stats.md`): the
//! time read, the finished reads, the highlights, and the books that have one of them.
//! Each list is one query; no query for each book.

use ryn_api::{BookId, Format, Genre, Timestamp};

use super::{Cache, MAX_SAMPLE_AMOUNT, MAX_SECONDS, book_id, clamp_u32, clamp_u64};
use crate::StoreError;

/// One `reading_time_recorded` record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsSession {
    pub book: BookId,
    pub started: Timestamp,
    pub seconds: u64,
    pub sample_words: u64,
    pub sample_seconds: u64,
    /// The pages of a record of a comic (`reading_time.sample_pages`).
    pub sample_pages: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsRead {
    pub book: BookId,
    pub started: Option<Timestamp>,
    pub finished: Timestamp,
    /// In quarter stars.
    pub rating: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatsHighlight {
    pub book: BookId,
    pub created: Timestamp,
    pub text: String,
}

/// A book that has reading data: the values that the figures need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatsBook {
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<String>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub section_chosen: Option<Genre>,
    pub page_count: Option<u32>,
    pub word_count: Option<u64>,
    /// The book has a comic archive: it is a comic (`ryn_api::BookKind::of`).
    pub comic: bool,
    /// The time read of the book (`books.time_spent`), with a Kobo's time.
    pub time_spent: u64,
}

/// The books that are not removed and have reading data. The books with a dated highlight
/// come from the partial index `annotations_dated`, not from the rows of the highlights.
/// Reason: in the test library of 10,000 books, the rows of the highlights are 23 MB of the
/// 47 MB of `index.db`. The test `the_books_with_reading_data_read_no_row_of_the_highlights`
/// (`reading_stats_plan_tests.rs`) checks the plan of the statement.
const WITH_DATA: &str = "SELECT id FROM books WHERE removed = 0 AND (
        id IN (SELECT book FROM reading_time)
        OR id IN (SELECT book FROM reads WHERE outcome = 'finished' AND finished IS NOT NULL)
        OR id IN (SELECT book FROM annotations WHERE created IS NOT NULL)
        OR COALESCE(time_spent, 0) > 0)";

impl Cache {
    /// Every `reading_time_recorded` record of the books that are not removed. A value of a
    /// damaged row is capped as `apply` caps a record, so the figures can count on the caps.
    pub fn stats_sessions(&self) -> Result<Vec<StatsSession>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT t.book, t.started, t.seconds, t.sample_words, t.sample_seconds,
                    t.sample_pages
             FROM reading_time t JOIN books b ON b.id = t.book WHERE b.removed = 0
             ORDER BY t.started",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(StatsSession {
                book: book_id(r, 0)?,
                started: Timestamp(r.get(1)?),
                seconds: clamp_u64(r.get(2)?).min(MAX_SECONDS),
                sample_words: clamp_u64(r.get(3)?).min(MAX_SAMPLE_AMOUNT),
                sample_seconds: clamp_u64(r.get(4)?).min(MAX_SECONDS),
                sample_pages: clamp_u64(r.get(5)?).min(MAX_SAMPLE_AMOUNT),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The finished reads with a finish date, of the books that are not removed.
    pub fn stats_reads(&self) -> Result<Vec<StatsRead>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT r.book, r.started, r.finished, r.rating FROM reads r
             JOIN books b ON b.id = r.book
             WHERE b.removed = 0 AND r.outcome = 'finished' AND r.finished IS NOT NULL
             ORDER BY r.finished",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(StatsRead {
                book: book_id(r, 0)?,
                started: r.get::<_, Option<i64>>(1)?.map(Timestamp),
                finished: Timestamp(r.get(2)?),
                rating: r.get::<_, Option<u8>>(3)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The highlights with a date, of the books that are not removed.
    pub fn stats_highlights(&self) -> Result<Vec<StatsHighlight>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT a.book, a.created, a.text FROM annotations a JOIN books b ON b.id = a.book
             WHERE b.removed = 0 AND a.created IS NOT NULL ORDER BY a.created, a.id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(StatsHighlight {
                book: book_id(r, 0)?,
                created: Timestamp(r.get(1)?),
                text: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The books that are not removed and have time read, a finished read, or a
    /// highlight, in the order of the book IDs. The IDs of these books go into a temporary
    /// table once; the books, their authors, genres, and tags join it.
    pub fn stats_books(&self) -> Result<Vec<StatsBook>, StoreError> {
        self.conn.execute_batch(&format!(
            "CREATE TEMP TABLE IF NOT EXISTS stats_ids (id INTEGER PRIMARY KEY);
             DELETE FROM temp.stats_ids;
             INSERT INTO temp.stats_ids {WITH_DATA};"
        ))?;
        let books = self.stats_books_of_ids();
        self.conn.execute_batch("DELETE FROM temp.stats_ids;")?;
        books
    }

    fn stats_books_of_ids(&self) -> Result<Vec<StatsBook>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT b.id, b.title, b.series, b.section_chosen, b.page_count, b.word_count,
                    COALESCE(b.time_spent, 0)
             FROM temp.stats_ids s JOIN books b ON b.id = s.id ORDER BY b.id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(StatsBook {
                id: book_id(r, 0)?,
                title: r.get(1)?,
                series: r.get(2)?,
                section_chosen: r
                    .get::<_, Option<String>>(3)?
                    .as_deref()
                    .and_then(Genre::from_id),
                page_count: r.get::<_, Option<i64>>(4)?.map(clamp_u32),
                word_count: r.get::<_, Option<i64>>(5)?.map(clamp_u64),
                comic: false,
                time_spent: clamp_u64(r.get(6)?).min(MAX_SECONDS),
                authors: Vec::new(),
                genres: Vec::new(),
                tags: Vec::new(),
            })
        })?;
        let mut books: Vec<StatsBook> = rows.collect::<Result<_, _>>()?;
        let mut each = |table: &str,
                        column: &str,
                        f: &mut dyn FnMut(&mut StatsBook, String)|
         -> Result<(), StoreError> {
            let mut stmt = self.conn.prepare(&format!(
                "SELECT t.book, t.{column} FROM temp.stats_ids s JOIN {table} t ON t.book = s.id
                 ORDER BY t.book, t.pos"
            ))?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let book = book_id(row, 0)?;
                if let Ok(i) = books.binary_search_by_key(&book, |b| b.id) {
                    f(&mut books[i], row.get(1)?);
                }
            }
            Ok(())
        };
        each("authors", "name", &mut |b, v| b.authors.push(v))?;
        each("genres", "genre", &mut |b, v| b.genres.push(v))?;
        each("tags", "tag", &mut |b, v| b.tags.push(v))?;
        let mut stmt = self.conn.prepare(
            "SELECT f.book, f.format FROM temp.stats_ids s JOIN formats f ON f.book = s.id",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let book = book_id(row, 0)?;
            let comic =
                Format::from_extension(&row.get::<_, String>(1)?).is_some_and(Format::is_comic);
            if comic && let Ok(i) = books.binary_search_by_key(&book, |b| b.id) {
                books[i].comic = true;
            }
        }
        Ok(books)
    }
}

#[cfg(test)]
#[path = "reading_stats_panic_tests.rs"]
mod panic_tests;

#[cfg(test)]
#[path = "reading_stats_plan_tests.rs"]
mod plan_tests;
