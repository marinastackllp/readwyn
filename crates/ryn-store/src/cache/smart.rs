//! The smart shelves of the cache, and the evaluator of their rules
//! (`docs/library/view.md`, "Smart shelves"). The evaluator is SQL over the cached tables:
//! the count of the sheet, the count of the Filter menu, and the list of the library all
//! use [`smart_sql`], so the number and the shelf cannot disagree.
//!
//! A rule is untrusted input (`docs/security.md`, "Local storage"). Its field and its
//! condition choose a fixed piece of SQL, and every value of a rule is a bound argument.

use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, Transaction, params, params_from_iter};
use ryn_api::smart::{MAX_SMART_RULES, SMART_COVERS};
use ryn_api::{
    BookId, BookRow, RuleState, SmartCondition, SmartField, SmartMatch, SmartRule, SmartRules,
    SmartShelf, Timestamp,
};

use super::{BOOK_COLUMNS, Cache, book_row, clamp_u32, id_list, search_fold};
use crate::StoreError;
use crate::blob::BlobStore;

/// The shelves of one pass of [`Cache::smart_counts`]. A hostile log can hold many shelves:
/// this keeps a statement far under the limits of SQLite (columns and arguments).
const COUNTS_AT_ONCE: usize = 32;
/// The name of the SQL function of [`search_fold`].
const FOLD: &str = "ryn_fold";
/// One day in the unit of a [`Timestamp`].
const DAY: i64 = 86_400_000;

/// The SQL condition of the rules of a shelf on the books table `b`, with its bound
/// arguments in the order of their marks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmartSql {
    pub sql: String,
    pub args: Vec<String>,
}

impl SmartSql {
    /// The condition that no book meets.
    fn nothing() -> SmartSql {
        SmartSql {
            sql: "0".to_owned(),
            args: Vec::new(),
        }
    }

    /// A book matches if it meets any of `shelves`. Without a shelf, no book matches.
    pub fn any_of(shelves: Vec<SmartSql>) -> SmartSql {
        if shelves.is_empty() {
            return SmartSql::nothing();
        }
        let parts: Vec<&str> = shelves.iter().map(|s| s.sql.as_str()).collect();
        SmartSql {
            sql: format!("({})", parts.join(" OR ")),
            args: shelves.iter().flat_map(|s| s.args.clone()).collect(),
        }
    }
}

/// What a query of the core adds to a [`ryn_api::Filter`]: what the fields of the filter
/// cannot say by themselves.
#[derive(Debug, Clone, Default)]
pub struct BookScope {
    /// A list of [`id_list`]: the query looks only at these books. The core gives the
    /// books of a genre this way, because the genres are not in the cache.
    pub(super) among: Option<String>,
    pub(super) smart: Option<SmartSql>,
}

impl BookScope {
    pub fn new(among: Option<&[BookId]>, smart: Option<SmartSql>) -> BookScope {
        BookScope {
            among: among.map(id_list),
            smart,
        }
    }

    /// True if the scope adds nothing to the filter of the query.
    pub fn is_empty(&self) -> bool {
        self.among.is_none() && self.smart.is_none()
    }
}

/// Gives SQL the fold of the library search, for a rule with words: SQLite `lower()` folds
/// only ASCII letters.
pub(super) fn add_fold_function(conn: &Connection) -> rusqlite::Result<()> {
    conn.create_scalar_function(
        FOLD,
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |context| {
            Ok(context
                .get::<Option<String>>(0)?
                .map(|text| search_fold(&text)))
        },
    )
}

pub(super) fn apply_set(
    tx: &Transaction,
    id: &str,
    name: &str,
    rules: &SmartRules,
) -> rusqlite::Result<()> {
    let rules = serde_json::to_string(rules).expect("rules are enums and text");
    tx.execute(
        "INSERT OR REPLACE INTO smart_shelves (id, name, rules) VALUES (?1, ?2, ?3)",
        params![id, name, rules],
    )?;
    Ok(())
}

/// The condition of `rules` at the time `now`. `genre_books` gives the books of a genre
/// as a list of `id_list`: the primary genre is not in the cache.
///
/// "all" needs every rule, and "any" needs one rule. A rule that a newer app made, or a
/// rule that is not complete, is the condition `0` (`rule_sql`): with "all", the shelf is
/// then empty, and with "any", the other rules still count. No such rule can match every
/// book. A shelf without a rule, with more than [`MAX_SMART_RULES`] rules, or with an
/// unknown "all/any" matches no book.
pub fn smart_sql(
    rules: &SmartRules,
    now: Timestamp,
    genre_books: &dyn Fn(&str) -> Vec<BookId>,
) -> SmartSql {
    let joiner = match rules.matching {
        SmartMatch::All => " AND ",
        SmartMatch::Any => " OR ",
        SmartMatch::Other(_) => return SmartSql::nothing(),
    };
    if rules.rules.is_empty() || rules.rules.len() > MAX_SMART_RULES {
        return SmartSql::nothing();
    }
    let mut parts = Vec::with_capacity(rules.rules.len());
    let mut args = Vec::new();
    for rule in &rules.rules {
        match rule_sql(rule, now, genre_books) {
            Some(mut one) => {
                parts.push(one.sql);
                args.append(&mut one.args);
            }
            None => parts.push("0".to_owned()),
        }
    }
    SmartSql {
        sql: format!("({})", parts.join(joiner)),
        args,
    }
}

fn one(sql: &str, value: impl Into<String>) -> Option<SmartSql> {
    Some(SmartSql {
        sql: sql.to_owned(),
        args: vec![value.into()],
    })
}

fn fixed(sql: &str) -> Option<SmartSql> {
    Some(SmartSql {
        sql: sql.to_owned(),
        args: Vec::new(),
    })
}

/// The book has a value of the list `select` that is `value` (`is`), or none (`is not`).
/// A book without a value of the list is not on it, so it meets "is not".
fn in_list(select: &str, condition: &SmartCondition, value: String) -> Option<SmartSql> {
    match condition {
        // Not UI text: a part of a statement of SQL.
        SmartCondition::Is => one(&format!("b.id IN ({select})"), value),
        // Not UI text: a part of a statement of SQL.
        SmartCondition::IsNot => one(&format!("b.id NOT IN ({select})"), value),
        _ => None,
    }
}

/// The condition of a rule with words on the list `column` of `table`.
fn words_in_list(
    table: &str,
    column: &str,
    condition: &SmartCondition,
    value: String,
) -> Option<SmartSql> {
    let equal = format!("SELECT book FROM {table} WHERE {FOLD}({column}) = ?");
    match condition {
        SmartCondition::Contains => one(
            // Not UI text: a part of a statement of SQL.
            &format!("b.id IN (SELECT book FROM {table} WHERE instr({FOLD}({column}), ?) > 0)"),
            value,
        ),
        _ => in_list(&equal, condition, value),
    }
}

/// The time `days` before `now`, in the unit of the cache.
fn days_before(now: Timestamp, days: i64) -> String {
    now.0.saturating_sub(days.saturating_mul(DAY)).to_string()
}

/// The condition of a rule on a date column: `in the last` and `not in the last`. A book
/// without a date meets neither.
fn date_sql(column: &str, rule: &SmartRule, now: Timestamp) -> Option<SmartSql> {
    if rule.condition == SmartCondition::Never {
        // Not UI text: a part of a statement of SQL.
        return fixed(&format!("{column} IS NULL"));
    }
    let since = days_before(now, rule.number()?);
    match rule.condition {
        // Not UI text: a part of a statement of SQL.
        SmartCondition::InLastDays => one(&format!("{column} >= CAST(? AS INTEGER)"), since),
        // Not UI text: a part of a statement of SQL.
        SmartCondition::NotInLastDays => one(&format!("{column} < CAST(? AS INTEGER)"), since),
        _ => None,
    }
}

/// The condition of one rule, or `None` for a rule that matches no book: a rule that is
/// not complete or that a newer app made.
///
/// | Field | Conditions | Value | A book without a value |
/// |---|---|---|---|
/// | Status | is, is not | A status, or "No status" | Has "No status": it fails "is To read" and meets "is not To read". |
/// | Pages | is under, is over | 0 to `MAX_RULE_PAGES` | Meets neither. |
/// | Language | is, is not | A language of the library | Fails "is", meets "is not". |
/// | Author | is, is not, contains | Words | The stored name "Unknown" is its author: it meets "is not", as each book without that author does. |
/// | Genre | is, is not | A genre of the list | Every book has a primary genre, at least Other. |
/// | Rating | is, is over, is under, is not rated | Half stars, ½ to 5 | Meets only "is not rated". |
/// | Last read | in the last N days, not in the last N days, never | 1 to `MAX_RULE_DAYS` days | Meets only "never". |
/// | Date added | in the last N days, not in the last N days | 1 to `MAX_RULE_DAYS` days | Every book has one. |
/// | Tag | is, is not, contains | Words | Fails "is" and "contains", meets "is not". |
/// | Shelf | is, is not | A shelf by hand | Fails "is", meets "is not". |
/// | Series | is, is not, contains | Words | Fails "is" and "contains", meets "is not". |
/// | Format | is, is not | EPUB, MOBI, PDF, OEB, CBZ, CB7, CBT | Meets "is" if it has an original file of that format; a converted EPUB does not count. |
///
/// - A rating rule stores quarter stars, 1 to 20; the menu offers the half stars, and a
///   quarter of the command line shows as "3¾ stars" (`ryn_api::smart::rating_words`). A
///   book of 3¾ stars is over 3½ stars and under 4 stars.
/// - "Last read not in the last N days" asks for a book that was read before that: a book
///   not read at all needs "never" with "any".
/// - Words: a match ignores case, in every script, and accents, and trims the spaces around
///   the value ([`search_fold`], the SQL function `ryn_fold`), as the search of the library
///   does: "Author contains bronte" finds Charlotte Brontë. "is" asks for the whole name,
///   and "contains" for a part of it.
/// - A shelf rule names a shelf by hand (the table `shelves`). A smart shelf cannot stand in
///   the rules of another, so rules never loop.
/// - A rule keeps a shelf or a language that the library no longer has, and it shows as it
///   is. "is" then matches no book.
fn rule_sql(
    rule: &SmartRule,
    now: Timestamp,
    genre_books: &dyn Fn(&str) -> Vec<BookId>,
) -> Option<SmartSql> {
    if rule.state() != RuleState::Complete {
        return None;
    }
    let condition = &rule.condition;
    let value = rule.value.clone();
    let words = || search_fold(rule.value.trim());
    match rule.field {
        SmartField::Status => match (condition, rule.status()?) {
            (SmartCondition::Is, Some(status)) => one("b.status = ?", status.as_str()),
            // Not UI text: a part of a statement of SQL.
            (SmartCondition::IsNot, Some(status)) => one("b.status IS NOT ?", status.as_str()),
            // Not UI text: a part of a statement of SQL.
            (SmartCondition::Is, None) => fixed("b.status IS NULL"),
            // Not UI text: a part of a statement of SQL.
            (SmartCondition::IsNot, None) => fixed("b.status IS NOT NULL"),
            _ => None,
        },
        SmartField::Pages => {
            let pages = rule.number()?.to_string();
            match condition {
                // Not UI text: a part of a statement of SQL.
                SmartCondition::IsUnder => one("b.page_count < CAST(? AS INTEGER)", pages),
                // Not UI text: a part of a statement of SQL.
                SmartCondition::IsOver => one("b.page_count > CAST(? AS INTEGER)", pages),
                _ => None,
            }
        }
        SmartField::Language => in_list(
            "SELECT book FROM languages WHERE lang = ?",
            condition,
            value,
        ),
        SmartField::Shelf => in_list("SELECT book FROM shelves WHERE shelf = ?", condition, value),
        SmartField::Format => in_list(
            "SELECT book FROM formats WHERE format = ?",
            condition,
            value,
        ),
        SmartField::Author => words_in_list("authors", "name", condition, words()),
        SmartField::Tag => words_in_list("tags", "tag", condition, words()),
        SmartField::Series => match condition {
            SmartCondition::Is => one(&format!("{FOLD}(b.series) = ?"), words()),
            // Not UI text: a part of a statement of SQL.
            SmartCondition::IsNot => one(&format!("{FOLD}(b.series) IS NOT ?"), words()),
            SmartCondition::Contains => one(&format!("instr({FOLD}(b.series), ?) > 0"), words()),
            _ => None,
        },
        SmartField::Genre => {
            let books = id_list(&genre_books(&rule.value));
            match condition {
                // Not UI text: a part of a statement of SQL.
                SmartCondition::Is => one("b.id IN (SELECT value FROM json_each(?))", books),
                // Not UI text: a part of a statement of SQL.
                SmartCondition::IsNot => one("b.id NOT IN (SELECT value FROM json_each(?))", books),
                _ => None,
            }
        }
        SmartField::Rating => {
            if *condition == SmartCondition::Never {
                // Not UI text: a part of a statement of SQL.
                return fixed("b.rating IS NULL");
            }
            // The rule and the cache count quarter stars (`ryn_api::rating`).
            let quarters = rule.number()?.to_string();
            match condition {
                // Not UI text: a part of a statement of SQL.
                SmartCondition::Is => one("b.rating = CAST(? AS INTEGER)", quarters),
                // Not UI text: a part of a statement of SQL.
                SmartCondition::IsOver => one("b.rating > CAST(? AS INTEGER)", quarters),
                // Not UI text: a part of a statement of SQL.
                SmartCondition::IsUnder => one("b.rating < CAST(? AS INTEGER)", quarters),
                _ => None,
            }
        }
        SmartField::LastRead => date_sql("b.last_read", rule, now),
        SmartField::DateAdded => date_sql("b.added_at", rule, now),
        SmartField::Other(_) => None,
    }
}

impl Cache {
    /// The smart shelves of the library by name, without their counts.
    pub fn smart_shelves(&self) -> Result<Vec<SmartShelf>, StoreError> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT id, name, rules FROM smart_shelves ORDER BY name, id")?;
        let rows = stmt.query_map([], |r| {
            Ok(SmartShelf {
                id: r.get(0)?,
                name: r.get(1)?,
                // The cache holds what the log gave, and a change of the form rebuilds it.
                rules: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default(),
                count: 0,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The books that each of `shelves` matches, in one pass over the books for each
    /// group of [`COUNTS_AT_ONCE`] shelves.
    pub fn smart_counts(&self, shelves: &[SmartSql]) -> Result<Vec<u32>, StoreError> {
        let mut counts = Vec::with_capacity(shelves.len());
        for group in shelves.chunks(COUNTS_AT_ONCE) {
            let columns: Vec<String> = group
                .iter()
                // Not UI text: a part of a statement of SQL.
                .map(|s| format!("COALESCE(SUM(({}) IS TRUE), 0)", s.sql))
                .collect();
            let sql = format!(
                "SELECT {} FROM books b WHERE b.removed = 0",
                columns.join(", ")
            );
            let args = group.iter().flat_map(|s| s.args.iter());
            let mut stmt = self.conn.prepare(&sql)?;
            let row = stmt.query_row(params_from_iter(args), |r| {
                (0..group.len())
                    .map(|i| r.get::<_, i64>(i))
                    .collect::<Result<Vec<_>, _>>()
            })?;
            counts.extend(row.into_iter().map(clamp_u32));
        }
        Ok(counts)
    }

    /// The count of `shelf` and its first [`SMART_COVERS`] books: the books with a cover
    /// first, the newest first.
    pub fn smart_preview(
        &self,
        shelf: &SmartSql,
        blobs: &BlobStore,
    ) -> Result<(u32, Vec<BookRow>), StoreError> {
        let count = self.smart_counts(std::slice::from_ref(shelf))?[0];
        let sql = format!(
            "SELECT {BOOK_COLUMNS} FROM books b WHERE b.removed = 0 AND {} \
             ORDER BY b.cover IS NULL, b.added_at DESC, b.id DESC LIMIT {SMART_COVERS}",
            shelf.sql
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(shelf.args.iter()), |r| book_row(r, blobs))?;
        let mut books: Vec<BookRow> = rows.collect::<Result<_, _>>()?;
        self.fill_lists(&mut books)?;
        Ok((count, books))
    }
}
