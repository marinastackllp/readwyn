//! The files of a Kobo that Readwyn reads and writes, as paths relative to the root of its
//! storage: the one home of these paths (`docs/architecture.md`, "One home for each
//! helper"). The sync of this computer ([`crate::KoboDevice`]) and the copy of a Kobo for
//! the server of another Mac (`ryn_client::device`) read the same files.

/// The folder of the firmware at the root of the internal storage. A card has none.
pub const FOLDER: &str = ".kobo";

/// The name of the file of the database, in [`FOLDER`] and in a backup folder.
pub const DATABASE_NAME: &str = "KoboReader.sqlite";

/// The name of the `-wal` file of the database, in [`FOLDER`] and in a backup folder.
pub const DATABASE_WAL_NAME: &str = "KoboReader.sqlite-wal";

/// The name of the `-journal` file of the database, in [`FOLDER`] and in a backup folder.
pub const DATABASE_JOURNAL_NAME: &str = "KoboReader.sqlite-journal";

/// The database of the Kobo.
pub const DATABASE: &str = ".kobo/KoboReader.sqlite";

/// The `-wal` file of the database.
pub const DATABASE_WAL: &str = ".kobo/KoboReader.sqlite-wal";

/// The `-journal` file of the database (rollback-journal mode, firmware 3.19). After a write
/// that stopped, it holds the committed pages, and the database file holds pages that were
/// not committed: a copy of the database without this file is not the database of the Kobo.
pub const DATABASE_JOURNAL: &str = ".kobo/KoboReader.sqlite-journal";

/// The `-wal`, `-shm`, and `-journal` files of the database. SQLite makes and removes them.
pub const DATABASE_JOURNALS: [&str; 3] = [
    DATABASE_WAL,
    ".kobo/KoboReader.sqlite-shm",
    DATABASE_JOURNAL,
];

/// The files beside the database that can hold changes of it, each with its name in a backup
/// folder. A backup holds each of them that is not empty.
pub const DATABASE_CHANGES: [(&str, &str); 2] = [
    (DATABASE_WAL, DATABASE_WAL_NAME),
    (DATABASE_JOURNAL, DATABASE_JOURNAL_NAME),
];

/// The version file: the serial number, the firmware, and the product ID.
pub const VERSION: &str = ".kobo/version";

/// The folder of the dictionaries.
pub const DICTIONARIES: &str = ".kobo/dict";

/// The files that the sync reads in full: the database, its journal files, and the
/// version file.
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
