use ryn_api::{BookId, Format, Genre, Timestamp};

use super::{Cache, MAX_SAMPLE_AMOUNT, MAX_SECONDS, book_id, clamp_u32, clamp_u64};
use crate::StoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsSession {
    pub book: BookId,
    pub started: Timestamp,
    pub seconds: u64,
    pub sample_words: u64,
    pub sample_seconds: u64,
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
    pub comic: bool,
    pub time_spent: u64,
}

const WITH_DATA: &str = "SELECT id FROM books WHERE removed = 0 AND (
        id IN (SELECT book FROM reading_time)
        OR id IN (SELECT book FROM reads WHERE outcome = 'finished' AND finished IS NOT NULL)
        OR id IN (SELECT book FROM annotations WHERE created IS NOT NULL)
        OR COALESCE(time_spent, 0) > 0)";

impl Cache {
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
