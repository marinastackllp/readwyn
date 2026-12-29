//! A job of `jobs-to-continue.json` can come from an older version, so these bytes stay the same.

use super::*;

#[test]
fn a_stored_job_reads_and_writes_the_same_bytes() {
    let import = r#"{"kind":"import","source":"calibre","at":5,"plan":{"offset":3,"skip":[1,2]}}"#;
    for stored in [import, r#"{"kind":"compact"}"#] {
        let work: Work = serde_json::from_str(stored).unwrap();
        match &work {
            Work::Import { source, at, plan } => {
                assert_eq!(source, &PathBuf::from("calibre"));
                assert_eq!(*at, Timestamp(5));
                assert_eq!(plan.offset, 3);
                assert_eq!(plan.skip, [BookId(1), BookId(2)]);
            }
            other => assert!(matches!(other, Work::Compact), "{stored}: {other:?}"),
        }
        assert_eq!(serde_json::to_string(&work).unwrap(), stored);
    }
}

#[test]
fn a_stored_import_without_a_plan_starts_at_its_first_book() {
    let stored = r#"{"kind":"import","source":"calibre","at":5}"#;
    let work: Work = serde_json::from_str(stored).unwrap();
    assert_eq!(
        serde_json::to_string(&work).unwrap(),
        r#"{"kind":"import","source":"calibre","at":5,"plan":{"offset":0,"skip":[]}}"#
    );
}
