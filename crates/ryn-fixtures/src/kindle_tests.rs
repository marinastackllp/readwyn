use super::*;

/// The connections of one process share one page cache in the bundled SQLite of rusqlite
/// (`SQLITE_ENABLE_MEMORY_MANAGEMENT`). `PRAGMA cache_size` removes pages from a cache only
/// when the shared cache holds more pages than the sum of the limits of its connections.
/// Another open connection raises that sum, as a test that runs at the same time does. The
/// hot journal of [`write_vocab`] must still put pages of the transaction into the database
/// file: `write_vocab` asserts it.
#[test]
fn a_hot_journal_is_made_also_while_another_connection_holds_a_cache() {
    let other_folder = tempfile::tempdir().unwrap();
    let other = rusqlite::Connection::open(other_folder.path().join("other.db")).unwrap();
    other.execute_batch("CREATE TABLE t (x)").unwrap();
    let mount = tempfile::tempdir().unwrap();
    write_vocab(mount.path(), VocabFiles::HotJournal);
    let journal = mount.path().join("system/vocabulary/vocab.db-journal");
    assert!(fs::metadata(journal).unwrap().len() > 0);
    drop(other);
}
