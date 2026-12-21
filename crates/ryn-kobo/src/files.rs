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

/// The database of the Kobo.
pub const DATABASE: &str = ".kobo/KoboReader.sqlite";

/// The `-wal` file of the database.
pub const DATABASE_WAL: &str = ".kobo/KoboReader.sqlite-wal";

/// The `-wal` and the `-shm` files of the database. SQLite makes and removes them.
pub const DATABASE_JOURNALS: [&str; 2] = [DATABASE_WAL, ".kobo/KoboReader.sqlite-shm"];

/// The version file: the serial number, the firmware, and the product ID.
pub const VERSION: &str = ".kobo/version";

/// The folder of the dictionaries.
pub const DICTIONARIES: &str = ".kobo/dict";

/// The files that the sync reads in full: the database, its journal files, and the
/// version file.
pub const SYNC_FILES: [&str; 4] = [DATABASE, DATABASE_WAL, DATABASE_JOURNALS[1], VERSION];

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
