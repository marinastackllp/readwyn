use super::*;

#[test]
fn a_database_that_another_connection_locks_is_a_file_in_use() {
    for code in [5, 6, 5 | (1 << 8), 6 | (1 << 8)] {
        assert_eq!(
            Fault::of_sqlite(code),
            Some(Fault::FileInUse),
            "code {code}"
        );
    }
}
