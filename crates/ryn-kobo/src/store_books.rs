use ryn_device::files::storage_path;

use crate::{KoboDevice, KoboError, MAX_TEXT_BYTES, bounded, layout, schema};

pub const FOLDER: &str = ".kobo/kepub";

const BOOK_TYPES: [&str; 4] = [
    "application/x-kobo-epub+zip",
    "application/epub+zip",
    "application/pdf",
    "application/x-pdf",
];

const OWNED: i64 = 1;

const PREVIEW: i64 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreFile {
    Here,
    Protected,
    Cloud,
    Gone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoreBook {
    pub path: String,
    pub title: String,
    pub attribution: Option<String>,
    pub percent_read: Option<f32>,
    pub file: StoreFile,
}

fn is_file_name(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && !id.contains(['/', '\\', ':'])
        && !id.chars().any(char::is_control)
}

fn is_false(value: rusqlite::types::ValueRef<'_>) -> bool {
    schema::integer(value) == Some(0)
        || schema::lossy(value).is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("false"))
}

fn key_statement(
    conn: &rusqlite::Connection,
) -> Result<Option<rusqlite::Statement<'_>>, KoboError> {
    if !schema::Table::read(conn, "content_keys", "volumeId", "")?.readable {
        return Ok(None);
    }
    Ok(Some(conn.prepare(
        "SELECT EXISTS (SELECT 1 FROM content_keys WHERE volumeId = ?1)",
    )?))
}

impl KoboDevice {
    pub fn store_books(&self) -> Result<Vec<StoreBook>, KoboError> {
        let (conn, _) = self.open_checked()?;
        let layout = layout::Layout::read(&conn)?;
        let column = |name: &'static str| {
            if layout.has("content", name) {
                // Not UI text: a part of a statement of SQL.
                bounded(&format!("c.{name}"))
            } else {
                // Not UI text: a part of a statement of SQL.
                "NULL".to_owned()
            }
        };
        let mut keys = key_statement(&conn)?;
        let mut stmt = conn.prepare(&format!(
            "SELECT c.ContentID, {}, {}, {}, {}, {}, {}, {}
             FROM content c
             WHERE c.ContentType = 6 AND c.BookID IS NULL
               AND octet_length(c.ContentID) <= ?1
               AND c.ContentID NOT LIKE 'file://%'
             ORDER BY c.ContentID",
            bounded("c.Title"),
            bounded("c.Attribution"),
            column("MimeType"),
            // Not UI text: a column of the database.
            column("Accessibility"),
            column("IsDownloaded"),
            column("ReadStatus"),
            column("___PercentRead"),
        ))?;
        let mut rows = stmt.query([MAX_TEXT_BYTES])?;
        let mut books = Vec::new();
        while let Some(row) = rows.next()? {
            let Some(id) = schema::exact(row.get_ref(0)?).filter(|id| is_file_name(id)) else {
                continue;
            };
            let kind = schema::lossy(row.get_ref(3)?);
            if kind.is_some_and(|k| !BOOK_TYPES.iter().any(|t| k.eq_ignore_ascii_case(t))) {
                continue;
            }
            // Not UI text: a path on the device.
            let path = format!("{FOLDER}/{id}");
            let here = storage_path(&self.mount, &path).is_ok_and(|file| file.is_file());
            let access = schema::integer(row.get_ref(4)?);
            let owned = access.is_none_or(|a| a == OWNED);
            if access == Some(PREVIEW) || (!here && !owned) {
                continue;
            }
            let protected = match &mut keys {
                Some(keys) => keys.query_row([&id], |r| r.get::<_, bool>(0))?,
                None => false,
            };
            let file = match (here, protected) {
                (true, true) => StoreFile::Protected,
                (true, false) => StoreFile::Here,
                (false, _) if is_false(row.get_ref(5)?) => StoreFile::Cloud,
                (false, _) => StoreFile::Gone,
            };
            let percent = schema::real(row.get_ref(7)?).map(|p| p.clamp(0.0, 100.0) as f32);
            books.push(StoreBook {
                title: schema::lossy(row.get_ref(1)?).unwrap_or_else(|| id.clone()),
                attribution: schema::lossy(row.get_ref(2)?).filter(|a| !a.is_empty()),
                percent_read: match schema::integer(row.get_ref(6)?) {
                    Some(2) => Some(100.0),
                    Some(1) => percent,
                    _ => None,
                },
                path,
                file,
            });
        }
        Ok(books)
    }
}

#[cfg(test)]
#[path = "store_books_tests.rs"]
mod tests;
