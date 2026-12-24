use super::*;

fn database(sql: &str) -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(sql).unwrap();
    conn
}

#[test]
fn the_version_reads_as_the_firmware_reads_it() {
    let cases = [
        ("", None),
        (
            "CREATE TABLE DbVersion (version INTEGER NOT NULL PRIMARY KEY);",
            None,
        ),
        (
            "CREATE TABLE DbVersion (version INTEGER NOT NULL PRIMARY KEY);
             INSERT INTO DbVersion VALUES (176);",
            Some(176),
        ),
        (
            "CREATE TABLE DbVersion (version TEXT);
             INSERT INTO DbVersion VALUES (' 220 ');",
            Some(220),
        ),
        (
            "CREATE TABLE DbVersion (version TEXT);
             INSERT INTO DbVersion VALUES ('new');",
            None,
        ),
    ];
    for (sql, version) in cases {
        let layout = Layout::read(&database(sql)).unwrap();
        assert_eq!(layout.version, version, "{sql}");
    }
}

#[test]
fn the_reasons_name_the_version_and_the_table() {
    assert!(
        LayoutProblem::NoVersion
            .reason("Kobo")
            .contains("no database version")
    );
    let old = LayoutProblem::TooOld(99).reason("Kobo");
    assert!(
        old.contains("older than 3.19") && old.contains("99"),
        "{old}"
    );
    let new = LayoutProblem::TooNew(230).reason("Kobo");
    assert!(new.contains("230"), "{new}");
    let table = LayoutProblem::Table {
        version: 176,
        table: "Bookmark",
    }
    .reason("Kobo");
    assert!(
        table.contains("Bookmark") && table.contains("176"),
        "{table}"
    );
}

#[test]
fn a_column_name_compares_without_case() {
    let layout = Layout::read(&database(
        "CREATE TABLE Bookmark (bookmarkid TEXT, COLOR INTEGER);",
    ))
    .unwrap();
    assert!(layout.has("bookmark", "Color"));
    assert!(layout.has_table("BOOKMARK"));
    assert!(!layout.has("Bookmark", "Type"));
    assert!(!layout.has_table("WordList"));
}

#[test]
fn every_column_range_lies_in_the_known_versions() {
    for (table, first, columns) in TABLES {
        for (name, from, to) in columns {
            assert!(*from >= first, "{table}.{name}");
            assert!(from <= to && *to <= NEWEST_VERSION, "{table}.{name}");
        }
    }
}
