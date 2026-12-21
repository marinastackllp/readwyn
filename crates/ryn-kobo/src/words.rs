//! The Kobo's My Words list: the table `WordList` of the device database (see
//! `docs/devices/kobo.md`).
//!
//! - The columns are `Text`, `VolumeId`, `DictSuffix`, and `DateCreated`. The key is
//!   `PRIMARY KEY(Text)`, which compares with case: the table can hold "Perfunctory" and
//!   "perfunctory" as two rows. Readwyn matches words without regard to case.
//! - `Text` is the selected text with its case. One row can hold a phrase.
//! - `VolumeId` is the book's `ContentID`. The table has no foreign key and no trigger.
//! - `DictSuffix` names the dictionary of the lookup: `-en` for the English dictionary
//!   (`.kobo/dict/dicthtml.zip`), `-<lang>-en` for a translation dictionary
//!   (`.kobo/dict/dicthtml-<lang>-en.zip`).
//! - `DateCreated` is UTC with `Z` and without milliseconds: `2026-01-09T20:47:22Z`.
//!   An old row can have the SQLite form ([`crate::parse_kobo_date`]).
//!
//! The table has no sentence and no position in the book. The Kobo adds a row only when
//! the user saves the word, not for each lookup. `WordList` exists from database version
//! 133 (firmware 4.3.8842), and `DateCreated` from version 138 (firmware 4.4.9298). A
//! device without the table has no My Words: the Sync screen lists "My Words" as not
//! available ([`KoboDevice::unavailable`]), and the sync carries no words. At versions 133
//! to 137, Readwyn writes and reads the rows without a date.
//!
//! [`crate::write`] writes the rows in the guarded write of the device database, in the
//! transaction of the other changes: a new row, a new book and date of a row, or a
//! deletion. The checks before and after the commit read the rows back.

use ryn_device::words::{DeviceWord, MAX_FIELD_BYTES, MAX_WORD_BYTES, MAX_WORDS};

use crate::{KoboDevice, KoboError, schema};

impl KoboDevice {
    /// The rows of the `WordList` table, in the order of `DateCreated`. `None` if the
    /// device database has no `WordList` table (a firmware without My Words).
    ///
    /// A row whose `Text` has more than [`MAX_WORD_BYTES`] bytes is left out: no word of
    /// the library is that long, so no plan depends on it. A `VolumeId`, `DictSuffix`, or
    /// `DateCreated` of more than [`MAX_FIELD_BYTES`] bytes is read as NULL. More than
    /// [`MAX_WORDS`] rows is [`KoboError::Invalid`].
    pub fn read_words(&self) -> Result<Option<Vec<DeviceWord>>, KoboError> {
        let (conn, schema) = self.open_checked()?;
        // A `WordList` that does not read (a view, a table that computes its values or
        // lacks columns) gives no words: the sync leaves them out with a note
        // ([`KoboDevice::left_out`]).
        if !schema.words.readable {
            return Ok(None);
        }
        // `DateCreated` exists from database version 138 (firmware 4.4.9298); a table
        // without it gives no dates.
        let layout = crate::layout::Layout::read(&conn)?;
        // Not UI text: the names of a table and a column of the device database.
        let date = if layout.has("WordList", "DateCreated") {
            // Not UI text: the name of a column of the device database.
            "DateCreated"
        } else {
            "NULL"
        };
        // The lengths come before `TRIM`: SQLite gets the length of a column value from
        // the record without loading a huge value. `octet_length` of NULL is NULL, and a
        // `CASE` without a match gives NULL.
        let mut stmt = conn.prepare(&format!(
            "SELECT Text,
                    CASE WHEN octet_length(VolumeId) <= ?2 THEN VolumeId END,
                    CASE WHEN octet_length(DictSuffix) <= ?2 THEN DictSuffix END,
                    CASE WHEN octet_length({date}) <= ?2 THEN {date} END
             FROM WordList
             WHERE Text IS NOT NULL
               AND octet_length(Text) <= ?1
               AND TRIM(Text) <> ''
             ORDER BY {date}, Text
             LIMIT ?3"
        ))?;
        // One row more than the limit shows that the table is too large.
        let (word_bytes, field_bytes, rows_to_read) = (
            MAX_WORD_BYTES as i64,
            MAX_FIELD_BYTES as i64,
            MAX_WORDS as i64 + 1,
        );
        let mut rows = stmt.query(rusqlite::params![word_bytes, field_bytes, rows_to_read])?;
        let mut words: Vec<DeviceWord> = Vec::new();
        while let Some(r) = rows.next()? {
            // The word is the key of its row in a write: a word that is not UTF-8 is left
            // out. The other values get replacement characters (`docs/security.md`).
            let Some(text) = schema::exact(r.get_ref(0)?) else {
                continue;
            };
            words.push(DeviceWord {
                text,
                volume_id: schema::lossy(r.get_ref(1)?).unwrap_or_default(),
                dict_suffix: schema::lossy(r.get_ref(2)?),
                created: schema::lossy(r.get_ref(3)?)
                    .as_deref()
                    .and_then(crate::parse_kobo_date),
            });
        }
        if words.len() > MAX_WORDS {
            return Err(KoboError::Invalid(format!(
                // Not UI text: an error for developers: a limit of the device file.
                "the My Words list of the device has more than {MAX_WORDS} words"
            )));
        }
        Ok(Some(words))
    }

    /// The languages of the translation dictionaries on the device: `de` for
    /// `.kobo/dict/dicthtml-de-en.zip`.
    pub fn dictionary_languages(&self) -> Vec<String> {
        let mut languages: Vec<String> = dictionary_files(&self.mount)
            .iter()
            .filter_map(|name| dictionary_language(name))
            .collect();
        languages.sort();
        languages.dedup();
        languages
    }
}

/// The most entries of `.kobo/dict` that the app reads. A Kobo holds some dozen
/// dictionaries, each one file. A folder of a crafted device can hold hundreds of thousands
/// of names; the app reads the first entries only, so each sync and each copy of the device
/// costs little (`docs/security.md`).
pub const MAX_DICT_ENTRIES: usize = 1_000;

/// The language of a translation dictionary of the file name `name`: `de` for
/// `dicthtml-de-en.zip`. The language part must be a language code
/// (`ryn_formats::is_language_code`), so a name of another form is no dictionary.
fn dictionary_language(name: &str) -> Option<String> {
    let lang = name.strip_prefix("dicthtml-")?.strip_suffix("-en.zip")?;
    ryn_formats::is_language_code(lang).then(|| lang.to_lowercase())
}

/// The names of the translation dictionaries in `.kobo/dict` of the Kobo at `mount`
/// ([`dictionary_language`]), among the first [`MAX_DICT_ENTRIES`] entries of the folder.
/// The sync reads the languages from these names, and a copy of the device copies only
/// these names.
pub fn dictionary_files(mount: &std::path::Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(mount.join(crate::files::DICTIONARIES)) else {
        return Vec::new();
    };
    entries
        .take(MAX_DICT_ENTRIES)
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .filter(|name| dictionary_language(name).is_some())
        .collect()
}

/// The `DictSuffix` of a word that Readwyn writes for a book in `language`: `-en` for an
/// English book or a book without a language (the rows of the owner's device, firmware
/// 4.45.23792, have `-en`); `-<lang>-en` for a book in another language if the device has
/// that dictionary (`available`, from [`KoboDevice::dictionary_languages`]); otherwise
/// `-en`.
pub fn dict_suffix(language: Option<&str>, available: &[String]) -> String {
    match language.and_then(ryn_api::language_code::two_letter_of) {
        Some(lang) if lang != "en" && available.contains(&lang) => format!("-{lang}-en"),
        _ => "-en".to_owned(),
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "words_dictionary_names_tests.rs"]
mod words_dictionary_names_tests;
