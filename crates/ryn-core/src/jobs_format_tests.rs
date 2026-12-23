//! An older version can have written a job of `jobs-to-continue.json`, so these bytes stay the
//! same.

use super::*;

fn json(work: &Work) -> String {
    serde_json::to_string(work).unwrap()
}

fn import(plan: ryn_add::import::ImportPlan) -> Work {
    Work::Import {
        source: PathBuf::from("calibre"),
        at: Timestamp(5),
        plan,
    }
}

#[test]
fn an_import_with_a_plan_keeps_the_offset_and_the_books_left_out() {
    let plan = ryn_add::import::ImportPlan {
        offset: 3,
        skip: vec![BookId(1), BookId(2)],
    };
    assert_eq!(
        json(&import(plan)),
        r#"{"kind":"import","source":"calibre","at":5,"plan":{"offset":3,"skip":[1,2]}}"#
    );
}

#[test]
fn an_import_with_an_empty_plan_writes_the_empty_plan() {
    assert_eq!(
        json(&import(Default::default())),
        r#"{"kind":"import","source":"calibre","at":5,"plan":{"offset":0,"skip":[]}}"#
    );
}

#[test]
fn a_compaction_is_only_its_kind() {
    assert_eq!(json(&Work::Compact), r#"{"kind":"compact"}"#);
}
