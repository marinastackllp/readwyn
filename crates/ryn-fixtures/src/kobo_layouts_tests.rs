use super::*;

fn columns_in(conn: &Connection, table: &str) -> Vec<String> {
    conn.prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn every_version_makes_a_database() {
    for version in 1..=END {
        let conn = Connection::open_in_memory().unwrap();
        KoboLayout::new(version).create_tables(&conn);
        let stored: u32 = conn
            .query_row("SELECT version FROM DbVersion", [], |r| r.get(0))
            .unwrap();
        assert_eq!(stored, version);
        for (table, _, _) in TABLES {
            let layout = KoboLayout::new(version);
            assert_eq!(
                columns_in(&conn, table),
                layout.columns(table),
                "{table} at {version}"
            );
        }
    }
}

/// The `Bookmark` columns that the owner's Kobo Libra Colour (database version 176) has.
#[test]
fn version_176_has_the_bookmark_columns_of_the_owners_device() {
    let layout = KoboLayout::owners_libra_colour();
    assert_eq!(
        layout.columns("Bookmark"),
        [
            "BookmarkID",
            "VolumeID",
            "ContentID",
            "StartContainerPath",
            "StartContainerChildIndex",
            "StartOffset",
            "EndContainerPath",
            "EndContainerChildIndex",
            "EndOffset",
            "Text",
            "Annotation",
            "ExtraAnnotationData",
            "DateCreated",
            "ChapterProgress",
            "Hidden",
            "Version",
            "DateModified",
            "Creator",
            "UUID",
            "UserID",
            "SyncTime",
            "Published",
            "ContextString",
            "Type",
            "Color",
        ]
    );
    assert_eq!(
        layout.columns("WordList"),
        ["Text", "VolumeId", "DictSuffix", "DateCreated"]
    );
}

#[test]
fn the_path_variants_leave_out_their_columns() {
    let mut layout = KoboLayout::new(160);
    layout.upgraded_from_3_19 = true;
    layout.upgraded_by_3_4_1 = true;
    assert!(!layout.has_column("content", "TimeSpentReading"));
    assert!(!layout.has_column("user", "IsLibraryMigrated"));
    assert!(!layout.has_column("Bookmark", "SyncTime"));
    assert!(layout.has_column("content", "ApplicableSubscriptions"));
    let coded = KoboLayout::new(220);
    assert!(coded.has_column("content", "_67f0b77817466bce_Status"));
    assert!(!coded.has_column("content", "CloudSyncStatus"));
    assert!(KoboLayout::new(222).has_column("user", "StackSubscription"));
}
