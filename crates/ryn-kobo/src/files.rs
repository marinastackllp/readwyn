pub const FOLDER: &str = ".kobo";

pub const DATABASE_NAME: &str = "KoboReader.sqlite";

pub const DATABASE_WAL_NAME: &str = "KoboReader.sqlite-wal";

pub const DATABASE_JOURNAL_NAME: &str = "KoboReader.sqlite-journal";

pub const DATABASE: &str = ".kobo/KoboReader.sqlite";

pub const DATABASE_WAL: &str = ".kobo/KoboReader.sqlite-wal";

/// After a write that stopped, this file holds the committed pages, and the database file holds
/// pages that were not committed (firmware 3.19).
pub const DATABASE_JOURNAL: &str = ".kobo/KoboReader.sqlite-journal";

pub const DATABASE_JOURNALS: [&str; 3] = [
    DATABASE_WAL,
    ".kobo/KoboReader.sqlite-shm",
    DATABASE_JOURNAL,
];

pub const DATABASE_CHANGES: [(&str, &str); 2] = [
    (DATABASE_WAL, DATABASE_WAL_NAME),
    (DATABASE_JOURNAL, DATABASE_JOURNAL_NAME),
];

pub const VERSION: &str = ".kobo/version";

pub const DICTIONARIES: &str = ".kobo/dict";

pub const SYNC_FILES: [&str; 5] = [
    DATABASE,
    DATABASE_WAL,
    DATABASE_JOURNALS[1],
    DATABASE_JOURNAL,
    VERSION,
];

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
