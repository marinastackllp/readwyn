use std::collections::{BTreeSet, HashMap, HashSet};

use rusqlite::{Transaction, params};
use ryn_api::conversion::{ConversionFailure, ConversionNote};
use ryn_api::health::DetailField;
use ryn_api::{BookId, Format, SeriesRef, Timestamp};

use super::{Cache, book_id, book_key, clamp_u32, clamp_u64};
use crate::StoreError;
use crate::blob::BlobRef;

#[derive(Debug, Clone, PartialEq)]
pub struct HealthRow {
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<SeriesRef>,
    pub pubdate: Option<String>,
    pub languages: Vec<String>,
    pub identifiers: HashMap<String, String>,
    pub cover: Option<String>,
    pub description: bool,
    pub publisher: bool,
    pub genre: bool,
    pub page_count: Option<u32>,
    pub formats: Vec<Format>,
    pub size: u64,
    pub volume: Option<String>,
    pub print: Option<String>,
    pub cover_height: Option<u32>,
    pub cover_chosen: bool,
    pub cover_settled: bool,
    pub added_at: Timestamp,
}

impl HealthRow {
    pub fn is_missing(&self, field: DetailField) -> bool {
        match field {
            DetailField::Cover => self.cover.is_none(),
            DetailField::Description => !self.description,
            DetailField::Isbn => !self.identifiers.contains_key("isbn"),
            DetailField::Publisher => !self.publisher,
            DetailField::Published => self.pubdate.is_none(),
            DetailField::Language => self.languages.is_empty(),
            DetailField::Genre => !self.genre,
            DetailField::Pages => self.page_count.is_none(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UncheckedFile {
    Text {
        book: BookId,
        blob: BlobRef,
        format: Format,
    },
    Epub {
        blob: BlobRef,
    },
    Cover {
        blob: BlobRef,
    },
}

/// One row for each book, not for each pair: a hostile mark of 20,000 books has 200 million pairs.
pub(super) fn apply_not_duplicates(tx: &Transaction, books: &[BookId]) -> rusqlite::Result<()> {
    if books.len() < 2 {
        return Ok(());
    }
    let mark: i64 = tx.query_row(
        "SELECT COALESCE(MAX(mark), 0) + 1 FROM not_duplicates",
        [],
        |r| r.get(0),
    )?;
    let mut insert =
        tx.prepare_cached("INSERT OR IGNORE INTO not_duplicates (mark, book) VALUES (?1, ?2)")?;
    for book in books {
        insert.execute(params![mark, book.0 as i64])?;
    }
    Ok(())
}

pub(super) fn apply_not_duplicates_undone(
    tx: &Transaction,
    books: &[BookId],
) -> rusqlite::Result<()> {
    let wanted: BTreeSet<i64> = books.iter().map(|b| b.0 as i64).collect();
    let Some(first) = wanted.first().copied() else {
        return Ok(());
    };
    let marks: Vec<i64> = {
        let mut stmt = tx.prepare_cached("SELECT mark FROM not_duplicates WHERE book = ?1")?;
        stmt.query_map([first], |r| r.get(0))?
            .collect::<Result<Vec<i64>, _>>()?
    };
    let mut books_of = tx.prepare_cached("SELECT book FROM not_duplicates WHERE mark = ?1")?;
    let mut remove = tx.prepare_cached("DELETE FROM not_duplicates WHERE mark = ?1")?;
    for mark in marks {
        let named: BTreeSet<i64> = books_of
            .query_map([mark], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        if named == wanted {
            remove.execute([mark])?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotDuplicateMarks {
    /// In ascending order: `contains` walks two lists at once.
    marks: HashMap<u64, Vec<u64>>,
}

impl NotDuplicateMarks {
    pub fn from_marks(marks: &[&[u64]]) -> NotDuplicateMarks {
        let mut out = NotDuplicateMarks::default();
        for (number, books) in marks.iter().enumerate() {
            for &book in *books {
                out.add(book, number as u64);
            }
        }
        out
    }

    fn add(&mut self, book: u64, mark: u64) {
        let marks = self.marks.entry(book).or_default();
        if marks.last() != Some(&mark) {
            marks.push(mark);
        }
    }

    pub fn contains(&self, a: u64, b: u64) -> bool {
        let (Some(of_a), Some(of_b)) = (self.marks.get(&a), self.marks.get(&b)) else {
            return false;
        };
        let (mut i, mut j) = (0, 0);
        while let (Some(x), Some(y)) = (of_a.get(i), of_b.get(j)) {
            match x.cmp(y) {
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Greater => j += 1,
                std::cmp::Ordering::Equal => return true,
            }
        }
        false
    }
}

pub(super) fn apply_merge(
    tx: &Transaction,
    kept: i64,
    removed: &[BookId],
    reads: Option<Format>,
    ts: Timestamp,
) -> rusqlite::Result<()> {
    for book in removed {
        tx.execute(
            "INSERT OR REPLACE INTO merges (removed, kept, at) VALUES (?1, ?2, ?3)",
            params![book.0 as i64, kept, ts.0],
        )?;
    }
    // The original that joined first is the one that the book reads, so this original joins before
    // the others.
    if let Some(format) = reads {
        tx.execute(
            "UPDATE formats SET added_at = (SELECT MIN(added_at) - 1 FROM formats
                 WHERE book = ?1 AND format != ?2)
             WHERE book = ?1 AND format = ?2 AND added_at >= (SELECT MIN(added_at)
                 FROM formats WHERE book = ?1 AND format != ?2)",
            params![kept, format.extension()],
        )?;
    }
    Ok(())
}

pub(super) fn apply_ignored(
    tx: &Transaction,
    book: i64,
    check: &str,
    ignored: bool,
) -> rusqlite::Result<()> {
    if ignored {
        tx.execute(
            "INSERT OR IGNORE INTO ignored_findings (book, check_id) VALUES (?1, ?2)",
            params![book, check],
        )?;
    } else {
        tx.execute(
            "DELETE FROM ignored_findings WHERE book = ?1 AND check_id = ?2",
            params![book, check],
        )?;
    }
    Ok(())
}

pub(super) fn apply_settled(
    tx: &Transaction,
    book: i64,
    cover: &BlobRef,
    sources: &[String],
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT OR REPLACE INTO settled_covers (book, cover, sources) VALUES (?1, ?2, ?3)",
        params![book, cover.file_name(), sources.join(",")],
    )?;
    Ok(())
}

const TEXT_FORMATS: [Format; 4] = [Format::Epub, Format::Mobi, Format::Pdf, Format::Oeb];

impl Cache {
    pub fn health_rows(&self) -> Result<Vec<HealthRow>, StoreError> {
        let conn = &self.conn;
        let mut rows = Vec::new();
        let mut index: HashMap<u64, usize> = HashMap::new();
        {
            let mut stmt = conn.prepare(
                "SELECT id, title, series, series_index, pubdate, cover,
                    COALESCE(description, '') != '', COALESCE(publisher, '') != '',
                    page_count, added_at
                 FROM books WHERE removed = 0 ORDER BY id",
            )?;
            let mut query = stmt.query([])?;
            while let Some(r) = query.next()? {
                let id = book_id(r, 0)?.0;
                let series = match (r.get::<_, Option<String>>(2)?, r.get::<_, Option<f64>>(3)?) {
                    (Some(name), index) => Some(SeriesRef {
                        name,
                        index: index.unwrap_or(0.0),
                    }),
                    _ => None,
                };
                index.insert(id, rows.len());
                rows.push(HealthRow {
                    id: BookId(id),
                    title: r.get(1)?,
                    series,
                    pubdate: r.get(4)?,
                    cover: r.get(5)?,
                    description: r.get(6)?,
                    publisher: r.get(7)?,
                    page_count: r.get::<_, Option<i64>>(8)?.map(clamp_u32),
                    added_at: Timestamp(r.get(9)?),
                    authors: Vec::new(),
                    languages: Vec::new(),
                    identifiers: HashMap::new(),
                    genre: false,
                    formats: Vec::new(),
                    size: 0,
                    volume: None,
                    print: None,
                    cover_height: None,
                    cover_chosen: false,
                    cover_settled: false,
                });
            }
        }
        let mut each =
            |sql: &str,
             f: &mut dyn FnMut(&mut HealthRow, &rusqlite::Row) -> rusqlite::Result<()>|
             -> Result<(), StoreError> {
                let mut stmt = conn.prepare(sql)?;
                let mut query = stmt.query([])?;
                while let Some(r) = query.next()? {
                    let id = book_id(r, 0)?.0;
                    if let Some(&i) = index.get(&id) {
                        f(&mut rows[i], r)?;
                    }
                }
                Ok(())
            };
        each(
            "SELECT book, name FROM authors ORDER BY book, pos",
            &mut |row, r| {
                row.authors.push(r.get(1)?);
                Ok(())
            },
        )?;
        each(
            "SELECT book, lang FROM languages ORDER BY book, pos",
            &mut |row, r| {
                row.languages.push(r.get(1)?);
                Ok(())
            },
        )?;
        each(
            "SELECT book, scheme, value FROM identifiers",
            &mut |row, r| {
                row.identifiers.insert(r.get(1)?, r.get(2)?);
                Ok(())
            },
        )?;
        each("SELECT DISTINCT book FROM genres", &mut |row, _| {
            row.genre = true;
            Ok(())
        })?;
        each(
            "SELECT id FROM books WHERE cover IS NOT NULL AND cover_origin = 'chosen'",
            &mut |row, _| {
                row.cover_chosen = true;
                Ok(())
            },
        )?;
        each(
            "SELECT s.book FROM settled_covers s JOIN books b ON b.id = s.book
             WHERE b.cover = s.cover",
            &mut |row, _| {
                row.cover_settled = true;
                Ok(())
            },
        )?;
        each(
            "SELECT book, value FROM extra WHERE key = 'volume'",
            &mut |row, r| {
                row.volume = Some(r.get(1)?);
                Ok(())
            },
        )?;
        each(
            "SELECT book, format, size FROM formats ORDER BY book, format",
            &mut |row, r| {
                if let Some(format) = Format::from_extension(&r.get::<_, String>(1)?) {
                    row.formats.push(format);
                }
                row.size = row.size.saturating_add(clamp_u64(r.get(2)?));
                Ok(())
            },
        )?;
        for row in &mut rows {
            row.formats.sort();
        }
        let prints = self.prints_by_book()?;
        let heights = self.cover_heights()?;
        for row in &mut rows {
            row.print = prints.get(&row.id.0).cloned();
            row.cover_height = row.cover.as_ref().and_then(|c| heights.get(c).copied());
        }
        Ok(rows)
    }

    fn text_blobs(&self) -> Result<HashMap<u64, (String, Format)>, StoreError> {
        let mut blobs: HashMap<u64, (String, Format)> = HashMap::new();
        let mut stmt = self.conn.prepare(
            "SELECT f.book, f.format, f.blob FROM formats f JOIN books b ON b.id = f.book
             WHERE b.removed = 0",
        )?;
        let mut query = stmt.query([])?;
        while let Some(r) = query.next()? {
            let Some(format) = Format::from_extension(&r.get::<_, String>(1)?) else {
                continue;
            };
            let Some(rank) = TEXT_FORMATS.iter().position(|f| *f == format) else {
                continue;
            };
            let book = book_id(r, 0)?.0;
            let better = blobs.get(&book).is_none_or(|(_, have)| {
                TEXT_FORMATS
                    .iter()
                    .position(|f| f == have)
                    .unwrap_or(usize::MAX)
                    > rank
            });
            if better {
                blobs.insert(book, (r.get(2)?, format));
            }
        }
        drop(query);
        let mut stmt = self.conn.prepare(
            "SELECT c.book, c.blob FROM conversions c JOIN books b ON b.id = c.book
             WHERE b.removed = 0 AND c.blob IS NOT NULL",
        )?;
        let mut query = stmt.query([])?;
        while let Some(r) = query.next()? {
            blobs.insert(book_id(r, 0)?.0, (r.get(1)?, Format::Epub));
        }
        Ok(blobs)
    }

    fn prints_by_book(&self) -> Result<HashMap<u64, String>, StoreError> {
        let mut prints: HashMap<String, String> = HashMap::new();
        let mut stmt = self
            .conn
            .prepare("SELECT blob, print FROM text_prints WHERE print IS NOT NULL")?;
        let mut query = stmt.query([])?;
        while let Some(r) = query.next()? {
            prints.insert(r.get(0)?, r.get(1)?);
        }
        Ok(self
            .text_blobs()?
            .into_iter()
            .filter_map(|(book, (blob, _))| prints.get(&blob).map(|p| (book, p.clone())))
            .collect())
    }

    fn cover_heights(&self) -> Result<HashMap<String, u32>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT cover, height FROM cover_sizes WHERE height IS NOT NULL")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get::<_, u32>(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn not_duplicates(&self) -> Result<NotDuplicateMarks, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT book, mark FROM not_duplicates ORDER BY mark")?;
        let rows = stmt.query_map([], |r| Ok((book_id(r, 0)?.0, r.get::<_, i64>(1)? as u64)))?;
        let mut out = NotDuplicateMarks::default();
        for row in rows {
            let (book, mark) = row?;
            out.add(book, mark);
        }
        Ok(out)
    }

    pub fn merged_into(&self, book: BookId) -> Result<Option<BookId>, StoreError> {
        use rusqlite::OptionalExtension;
        Ok(self
            .conn
            .query_row(
                "SELECT kept FROM merges WHERE removed = ?1",
                [book_key(book)],
                |r| book_id(r, 0),
            )
            .optional()?)
    }

    /// The end can be a book that the library does not have.
    pub fn end_of_merges(&self, book: BookId) -> Result<BookId, StoreError> {
        /// The most merges that the walk follows: the limit ends a loop of a damaged cache.
        const MAX_MERGES: usize = 64;
        let mut current = book;
        for _ in 0..MAX_MERGES {
            if self.book_exists(current)? {
                break;
            }
            match self.merged_into(current)? {
                Some(kept) => current = kept,
                None => break,
            }
        }
        Ok(current)
    }

    pub fn ignored_findings(&self) -> Result<HashSet<(u64, String)>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT book, check_id FROM ignored_findings")?;
        let rows = stmt.query_map([], |r| Ok((book_id(r, 0)?.0, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn conversion_failures(&self) -> Result<Vec<(BookId, ConversionFailure)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT c.book, c.failure FROM conversions c JOIN books b ON b.id = c.book
             WHERE b.removed = 0 AND c.failure IS NOT NULL ORDER BY c.book",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((book_id(r, 0)?, failure(&r.get::<_, String>(1)?)))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn partial_conversions(&self) -> Result<Vec<(BookId, Vec<ConversionNote>)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT c.book, c.notes FROM conversions c JOIN books b ON b.id = c.book
             WHERE b.removed = 0 AND c.blob IS NOT NULL AND c.notes IS NOT NULL
             ORDER BY c.book",
        )?;
        let rows = stmt.query_map([], |r| Ok((book_id(r, 0)?, notes(r.get(1)?))))?;
        Ok(rows
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|(_, notes)| !notes.is_empty())
            .collect())
    }

    pub fn file_check_results(
        &self,
        rules: u32,
    ) -> Result<Vec<(BookId, Option<String>, bool)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT f.book, c.broken, c.drm FROM formats f
             JOIN books b ON b.id = f.book
             JOIN file_checks c ON c.blob = f.blob
             WHERE b.removed = 0 AND f.format = 'epub' AND c.rules = ?1
                AND (c.broken IS NOT NULL OR c.drm != 0)
             ORDER BY f.book",
        )?;
        let rows = stmt.query_map([rules as i64], |r| {
            Ok((book_id(r, 0)?, r.get(1)?, r.get::<_, i64>(2)? != 0))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn unchecked_count(&self, print_rules: u32, check_rules: u32) -> Result<u32, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT blob FROM text_prints WHERE rules = ?1")?;
        let printed: HashSet<String> = stmt
            .query_map([print_rules as i64], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        let texts: HashSet<String> = self
            .text_blobs()?
            .into_values()
            .map(|(blob, _)| blob)
            .filter(|blob| !printed.contains(blob) && blob.parse::<BlobRef>().is_ok())
            .collect();
        let epubs: i64 = self.conn.query_row(
            "SELECT COUNT(DISTINCT f.blob) FROM formats f JOIN books b ON b.id = f.book
             WHERE b.removed = 0 AND f.format = 'epub'
               AND NOT EXISTS (SELECT 1 FROM file_checks c WHERE c.blob = f.blob AND c.rules = ?1)",
            [check_rules as i64],
            |r| r.get(0),
        )?;
        let covers: i64 = self.conn.query_row(
            "SELECT COUNT(DISTINCT b.cover) FROM books b
             WHERE b.removed = 0 AND b.cover IS NOT NULL
               AND NOT EXISTS (SELECT 1 FROM cover_sizes s WHERE s.cover = b.cover)",
            [],
            |r| r.get(0),
        )?;
        Ok(u32::try_from(texts.len())
            .unwrap_or(u32::MAX)
            .saturating_add(clamp_u32(epubs))
            .saturating_add(clamp_u32(covers)))
    }

    pub fn unchecked_files(
        &self,
        print_rules: u32,
        check_rules: u32,
    ) -> Result<Vec<UncheckedFile>, StoreError> {
        let done = |sql: &str, rules: Option<u32>| -> Result<HashSet<String>, StoreError> {
            let mut stmt = self.conn.prepare(sql)?;
            let rows = match rules {
                Some(rules) => stmt
                    .query_map([rules as i64], |r| r.get(0))?
                    .collect::<Result<_, _>>()?,
                None => stmt
                    .query_map([], |r| r.get(0))?
                    .collect::<Result<_, _>>()?,
            };
            Ok(rows)
        };
        let printed = done(
            "SELECT blob FROM text_prints WHERE rules = ?1",
            Some(print_rules),
        )?;
        let checked = done(
            "SELECT blob FROM file_checks WHERE rules = ?1",
            Some(check_rules),
        )?;
        let sized = done("SELECT cover FROM cover_sizes", None)?;
        let mut todo = Vec::new();
        let mut texts: Vec<(u64, (String, Format))> = self.text_blobs()?.into_iter().collect();
        texts.sort_by_key(|(book, _)| *book);
        let mut seen = HashSet::new();
        for (book, (blob, format)) in texts {
            if !printed.contains(&blob)
                && seen.insert(blob.clone())
                && let Ok(blob) = blob.parse()
            {
                todo.push(UncheckedFile::Text {
                    book: BookId(book),
                    blob,
                    format,
                });
            }
        }
        let epubs = done(
            "SELECT DISTINCT f.blob FROM formats f JOIN books b ON b.id = f.book
             WHERE b.removed = 0 AND f.format = 'epub' ORDER BY f.blob",
            None,
        )?;
        let mut epubs: Vec<String> = epubs.into_iter().filter(|b| !checked.contains(b)).collect();
        epubs.sort();
        todo.extend(
            epubs
                .into_iter()
                .filter_map(|b| b.parse().ok())
                .map(|blob| UncheckedFile::Epub { blob }),
        );
        let covers = done(
            "SELECT DISTINCT cover FROM books WHERE removed = 0 AND cover IS NOT NULL",
            None,
        )?;
        let mut covers: Vec<String> = covers.into_iter().filter(|c| !sized.contains(c)).collect();
        covers.sort();
        todo.extend(
            covers
                .into_iter()
                .filter_map(|b| b.parse().ok())
                .map(|blob| UncheckedFile::Cover { blob }),
        );
        Ok(todo)
    }

    /// `None` for a text that is too short to have one.
    pub fn set_text_prints(
        &self,
        rules: u32,
        prints: &[(BlobRef, Option<String>)],
    ) -> Result<(), StoreError> {
        let tx = self.conn.unchecked_transaction()?;
        for (blob, print) in prints {
            tx.execute(
                "INSERT OR REPLACE INTO text_prints (blob, rules, print) VALUES (?1, ?2, ?3)",
                params![blob.file_name(), rules as i64, print],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn set_file_checks(
        &self,
        rules: u32,
        checks: &[(BlobRef, Option<String>, bool)],
    ) -> Result<(), StoreError> {
        let tx = self.conn.unchecked_transaction()?;
        for (blob, broken, drm) in checks {
            tx.execute(
                "INSERT OR REPLACE INTO file_checks (blob, rules, broken, drm)
                 VALUES (?1, ?2, ?3, ?4)",
                params![blob.file_name(), rules as i64, broken, i64::from(*drm)],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// `None` for a cover that does not decode.
    pub fn set_cover_sizes(
        &self,
        sizes: &[(BlobRef, Option<(u32, u32)>)],
    ) -> Result<(), StoreError> {
        let tx = self.conn.unchecked_transaction()?;
        for (blob, size) in sizes {
            tx.execute(
                "INSERT OR REPLACE INTO cover_sizes (cover, width, height) VALUES (?1, ?2, ?3)",
                params![
                    blob.file_name(),
                    size.map(|s| s.0 as i64),
                    size.map(|s| s.1 as i64)
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFormat {
    pub format: Format,
    pub blob: BlobRef,
    pub size: u64,
    pub original_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredConversion {
    pub source: BlobRef,
    pub converted: Option<(BlobRef, u64)>,
    pub converter: u32,
    pub failure: Option<ConversionFailure>,
    pub notes: Vec<ConversionNote>,
}

impl Cache {
    pub fn formats_of(&self, book: BookId) -> Result<Vec<StoredFormat>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT format, blob, size, original_name FROM formats WHERE book = ?1 ORDER BY format",
        )?;
        let mut query = stmt.query([book_key(book)])?;
        let mut out = Vec::new();
        while let Some(r) = query.next()? {
            let (Some(format), Ok(blob)) = (
                Format::from_extension(&r.get::<_, String>(0)?),
                r.get::<_, String>(1)?.parse(),
            ) else {
                continue;
            };
            out.push(StoredFormat {
                format,
                blob,
                size: clamp_u64(r.get(2)?),
                original_name: r.get(3)?,
            });
        }
        Ok(out)
    }

    pub fn conversions_of(&self, book: BookId) -> Result<Vec<StoredConversion>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT source, blob, size, converter, failure, notes FROM conversions WHERE book = ?1",
        )?;
        let mut query = stmt.query([book_key(book)])?;
        let mut out = Vec::new();
        while let Some(r) = query.next()? {
            let Ok(source) = r.get::<_, String>(0)?.parse() else {
                continue;
            };
            let converted = match (r.get::<_, Option<String>>(1)?, r.get::<_, Option<i64>>(2)?) {
                (Some(blob), size) => blob.parse().ok().map(|b| (b, clamp_u64(size.unwrap_or(0)))),
                _ => None,
            };
            out.push(StoredConversion {
                source,
                converted,
                converter: r.get::<_, u32>(3)?,
                failure: r.get::<_, Option<String>>(4)?.as_deref().map(failure),
                notes: notes(r.get(5)?),
            });
        }
        Ok(out)
    }

    pub fn reading_time_of(&self, book: BookId) -> Result<Vec<super::StatsSession>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT started, seconds, sample_words, sample_seconds, sample_pages
             FROM reading_time WHERE book = ?1 ORDER BY started",
        )?;
        let rows = stmt.query_map([book_key(book)], |r| {
            Ok(super::StatsSession {
                book,
                started: Timestamp(r.get(0)?),
                seconds: r.get::<_, i64>(1)?.max(0) as u64,
                sample_words: r.get::<_, i64>(2)?.max(0) as u64,
                sample_seconds: r.get::<_, i64>(3)?.max(0) as u64,
                sample_pages: r.get::<_, i64>(4)?.max(0) as u64,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn cover_of(&self, book: BookId) -> Result<Option<BlobRef>, StoreError> {
        use rusqlite::OptionalExtension;
        let cover: Option<Option<String>> = self
            .conn
            .query_row(
                "SELECT cover FROM books WHERE id = ?1",
                [book_key(book)],
                |r| r.get(0),
            )
            .optional()?;
        Ok(cover.flatten().and_then(|c| c.parse().ok()))
    }
}

fn notes(column: Option<String>) -> Vec<ConversionNote> {
    column
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub(crate) fn failure(column: &str) -> ConversionFailure {
    serde_json::from_str(column).unwrap_or(ConversionFailure::Other)
}
