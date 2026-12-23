//! A rule is untrusted input: its field and its condition choose a fixed piece of SQL, and each
//! value is a bound argument.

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

/// A hostile log can hold many shelves: this keeps a statement far under the limits of SQLite for
/// columns and arguments.
const COUNTS_AT_ONCE: usize = 32;
const FOLD: &str = "ryn_fold";
const DAY: i64 = 86_400_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmartSql {
    pub sql: String,
    pub args: Vec<String>,
}

impl SmartSql {
    fn nothing() -> SmartSql {
        SmartSql {
            sql: "0".to_owned(),
            args: Vec::new(),
        }
    }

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

#[derive(Debug, Clone, Default)]
pub struct BookScope {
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

    pub fn is_empty(&self) -> bool {
        self.among.is_none() && self.smart.is_none()
    }
}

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

fn in_list(select: &str, condition: &SmartCondition, value: String) -> Option<SmartSql> {
    match condition {
        // Not UI text: a part of a statement of SQL.
        SmartCondition::Is => one(&format!("b.id IN ({select})"), value),
        // Not UI text: a part of a statement of SQL.
        SmartCondition::IsNot => one(&format!("b.id NOT IN ({select})"), value),
        _ => None,
    }
}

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

fn days_before(now: Timestamp, days: i64) -> String {
    now.0.saturating_sub(days.saturating_mul(DAY)).to_string()
}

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
    pub fn smart_shelves(&self) -> Result<Vec<SmartShelf>, StoreError> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT id, name, rules FROM smart_shelves ORDER BY name, id")?;
        let rows = stmt.query_map([], |r| {
            Ok(SmartShelf {
                id: r.get(0)?,
                name: r.get(1)?,
                rules: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default(),
                count: 0,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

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
