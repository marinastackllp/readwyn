use super::*;
use serde_json::json;

fn folder(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("ryn-stranger-record-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn each_action_has_its_number_its_screenshot_and_a_line_of_the_log() {
    let dir = folder("actions");
    let mut record = Record::open(&dir).unwrap();
    let shot = record
        .action("click", &json!({"x": 1, "y": 2}), b"png")
        .unwrap();
    assert_eq!(shot, "shots/0001.png");
    assert_eq!(record.actions(), 1);
    assert_eq!(std::fs::read(dir.join("shots/0001.png")).unwrap(), b"png");
    let log = std::fs::read_to_string(dir.join("actions.jsonl")).unwrap();
    let line: Value = serde_json::from_str(log.lines().next().unwrap()).unwrap();
    assert_eq!(line["n"], 1);
    assert_eq!(line["tool"], "click");
    assert_eq!(line["args"]["y"], 2);
    assert_eq!(line["shot"], "shots/0001.png");
}

#[test]
fn a_record_opened_again_counts_on() {
    let dir = folder("again");
    let mut record = Record::open(&dir).unwrap();
    record.action("look", &json!({}), b"a").unwrap();
    record.action("look", &json!({}), b"b").unwrap();
    drop(record);
    let mut record = Record::open(&dir).unwrap();
    assert_eq!(record.actions(), 2);
    assert_eq!(
        record.action("look", &json!({}), b"c").unwrap(),
        "shots/0003.png"
    );
}

#[test]
fn a_confusion_names_the_last_action_and_its_screenshot() {
    let dir = folder("confusion");
    let mut record = Record::open(&dir).unwrap();
    record
        .action("click", &json!({"x": 1, "y": 2}), b"png")
        .unwrap();
    record
        .confusion(&Confusion {
            did: "I clicked the gear".into(),
            expected: "Settings".into(),
            happened: "Nothing".into(),
            thought: String::new(),
        })
        .unwrap();
    let log = std::fs::read_to_string(dir.join("confusion.jsonl")).unwrap();
    let line: Value = serde_json::from_str(log.trim()).unwrap();
    assert_eq!(line["after_action"], 1);
    assert_eq!(line["shot"], "shots/0001.png");
    assert_eq!(line["expected"], "Settings");
    let text = std::fs::read_to_string(dir.join("confusion.md")).unwrap();
    assert!(text.contains("## 1. After action 1"));
    assert!(text.contains("![](shots/0001.png)"));
}

#[test]
fn a_new_chapter_keeps_the_last_one() {
    let dir = folder("chapter");
    let mut record = Record::open(&dir).unwrap();
    record.chapter("# One").unwrap();
    record.chapter("# Two").unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join("chapter.md")).unwrap(),
        "# Two\n"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("chapter-1.md")).unwrap(),
        "# One\n"
    );
}

#[test]
fn finish_writes_the_summary_and_stays_after_a_new_open() {
    let dir = folder("finish");
    let mut record = Record::open(&dir).unwrap();
    assert!(!record.finished());
    record.finish("I explained it.").unwrap();
    assert!(record.finished());
    assert!(Record::open(&dir).unwrap().finished());
    assert_eq!(
        std::fs::read_to_string(dir.join("summary.md")).unwrap(),
        "I explained it.\n"
    );
}
