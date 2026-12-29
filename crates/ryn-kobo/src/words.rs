use ryn_device::words::{DeviceWord, MAX_FIELD_BYTES, MAX_WORD_BYTES, MAX_WORDS};

use crate::{KoboDevice, KoboError, schema};

impl KoboDevice {
    pub fn read_words(&self) -> Result<Option<Vec<DeviceWord>>, KoboError> {
        self.read_words_up_to(MAX_WORDS)
    }

    fn read_words_up_to(&self, limit: usize) -> Result<Option<Vec<DeviceWord>>, KoboError> {
        let (conn, schema) = self.open_checked()?;
        // Not an empty list: the sync leaves the words out with a note ([`KoboDevice::left_out`]).
        if !schema.words.readable {
            return Ok(None);
        }
        let layout = crate::layout::Layout::read(&conn)?;
        // Not UI text: the names of a table and a column of the device database.
        let date = if layout.has("WordList", "DateCreated") {
            // Not UI text: the name of a column of the device database.
            "DateCreated"
        } else {
            "NULL"
        };
        // The lengths come before `TRIM`: SQLite gets the length of a value from the record without
        // loading a huge value.
        let mut stmt = conn.prepare(&format!(
            "SELECT Text,
                    CASE WHEN octet_length(VolumeId) <= ?2 THEN VolumeId END,
                    CASE WHEN octet_length(DictSuffix) <= ?2 THEN DictSuffix END,
                    CASE WHEN octet_length({date}) <= ?2 THEN {date} END,
                    book.Title
             FROM WordList
             LEFT JOIN (
                 SELECT ContentID, CASE WHEN octet_length(Title) <= ?2 THEN Title END AS Title
                 FROM content
                 WHERE ContentType = 6 AND BookID IS NULL AND octet_length(ContentID) <= ?2
                 GROUP BY ContentID
             ) book ON book.ContentID = VolumeId
             WHERE Text IS NOT NULL
               AND octet_length(Text) <= ?1
               AND TRIM(Text) <> ''
             ORDER BY {date}, Text
             LIMIT ?3"
        ))?;
        let (word_bytes, field_bytes, rows_to_read) = (
            MAX_WORD_BYTES as i64,
            MAX_FIELD_BYTES as i64,
            limit as i64 + 1,
        );
        let mut rows = stmt.query(rusqlite::params![word_bytes, field_bytes, rows_to_read])?;
        let mut words: Vec<DeviceWord> = Vec::new();
        while let Some(r) = rows.next()? {
            let Some(text) = schema::exact(r.get_ref(0)?) else {
                continue;
            };
            words.push(DeviceWord {
                text,
                volume_id: schema::lossy(r.get_ref(1)?).unwrap_or_default(),
                book_title: schema::lossy(r.get_ref(4)?),
                dict_suffix: schema::lossy(r.get_ref(2)?),
                created: schema::lossy(r.get_ref(3)?)
                    .as_deref()
                    .and_then(crate::parse_kobo_date),
            });
        }
        if words.len() > limit {
            return Err(KoboError::Invalid(format!(
                // Not UI text: an error for developers: a limit of the device file.
                "the My Words list of the device has more than {limit} words"
            )));
        }
        Ok(Some(words))
    }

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

/// A Kobo holds some dozen dictionaries, but the folder of a crafted device can hold hundreds of
/// thousands of names.
pub const MAX_DICT_ENTRIES: usize = 1_000;

fn dictionary_language(name: &str) -> Option<String> {
    let lang = name.strip_prefix("dicthtml-")?.strip_suffix("-en.zip")?;
    ryn_formats::is_language_code(lang).then(|| lang.to_lowercase())
}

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
