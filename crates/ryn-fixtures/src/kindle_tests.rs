use super::*;

/// The connections of one process share one page cache (`SQLITE_ENABLE_MEMORY_MANAGEMENT`), and
/// SQLite removes pages only above the sum of their limits. `other` raises that sum.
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
