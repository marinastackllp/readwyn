use serde_json::json;

use super::*;

fn recorded_home(root: &Path, build: &str) -> (PathBuf, Saved) {
    let app = root.join("source/share/readwyn");
    std::fs::create_dir_all(app.join("Libraries/My library")).unwrap();
    std::fs::write(app.join("Libraries/My library/books.json"), "[1]").unwrap();
    std::fs::write(
        app.join("settings.json"),
        r#"{"reader": {"font_size": 20}}"#,
    )
    .unwrap();
    let saved = Saved {
        build: build.to_owned(),
        system: std::env::consts::OS.to_owned(),
        date: "2026-12-19".to_owned(),
        values: BTreeMap::from([("title".to_owned(), "The Quiet Harbour".to_owned())]),
        facts: BTreeMap::from([(
            "book show 1".to_owned(),
            json!({"title": "The Quiet Harbour", "progress": 12.5}),
        )]),
    };
    let run = root.join("record/home");
    save(&app, &saved, &run).unwrap();
    (run, saved)
}

fn saved_home(root: &Path, build: &str) -> (PathBuf, Saved) {
    let (run, saved) = recorded_home(root, build);
    let to = keep(&run, &root.join("list")).unwrap();
    (to, saved)
}

#[test]
fn an_empty_list_has_no_home() {
    let root = tempfile::tempdir().unwrap();
    assert_eq!(listed(&root.path().join("homes"), "linux").unwrap(), []);
    std::fs::create_dir_all(root.path().join("homes/linux")).unwrap();
    assert_eq!(listed(&root.path().join("homes"), "linux").unwrap(), []);
}

#[test]
fn one_saved_home_is_listed_and_loads_into_an_empty_app_folder() {
    let root = tempfile::tempdir().unwrap();
    let (folder, saved) = saved_home(root.path(), "0.9.0");
    let system = std::env::consts::OS;
    assert_eq!(folder, root.path().join("list").join(system).join("0.9.0"));
    let list = listed(&root.path().join("list"), system).unwrap();
    assert_eq!(
        list,
        [Listed {
            build: "0.9.0".into(),
            folder: folder.clone()
        }]
    );
    let app = root.path().join("vm/share/readwyn");
    let loaded = load(&folder, &app, system).unwrap();
    assert_eq!(loaded, saved);
    assert_eq!(
        std::fs::read_to_string(app.join("Libraries/My library/books.json")).unwrap(),
        "[1]"
    );
    assert_eq!(missing(&loaded, &["title".into()]), None);
    assert_eq!(missing(&loaded, &["page".into()]), Some("page"));
    let again = keep(&root.path().join("record/home"), &root.path().join("list"));
    assert!(again.unwrap_err().contains("stays as it is"));
}

#[test]
fn a_home_that_was_not_copied_whole_can_be_kept_again() {
    let root = tempfile::tempdir().unwrap();
    let (run, _) = recorded_home(root.path(), "0.9.0");
    let list = root.path().join("list");
    let system = std::env::consts::OS;
    let aside = root.path().join("aside");
    std::fs::rename(run.join(ARCHIVE), &aside).unwrap();
    assert!(keep(&run, &list).unwrap_err().contains(ARCHIVE));
    assert_eq!(listed(&list, system).unwrap(), []);

    std::fs::rename(&aside, run.join(ARCHIVE)).unwrap();
    let to = keep(&run, &list).unwrap();
    assert_eq!(to, list.join(system).join("0.9.0"));
    load(&to, &root.path().join("vm/share/readwyn"), system).unwrap();
    let left = std::fs::read_dir(&list).unwrap().count();
    assert_eq!(left, 1, "only the folder of the system");
}

#[test]
fn a_cut_archive_is_not_kept() {
    let root = tempfile::tempdir().unwrap();
    let (run, _) = recorded_home(root.path(), "0.9.0");
    let list = root.path().join("list");
    let archive = run.join(ARCHIVE);
    let mut bytes = std::fs::read(&archive).unwrap();
    bytes.truncate(bytes.len() / 2);
    std::fs::write(&archive, &bytes).unwrap();
    let refused = keep(&run, &list).unwrap_err();
    assert!(refused.contains(ARCHIVE), "{refused}");
    assert_eq!(listed(&list, std::env::consts::OS).unwrap(), []);
}

#[test]
fn a_damaged_archive_or_record_does_not_load() {
    let root = tempfile::tempdir().unwrap();
    let (folder, _) = saved_home(root.path(), "0.9.0");
    let system = std::env::consts::OS;
    let app = root.path().join("vm/share/readwyn");
    let archive = folder.join(ARCHIVE);
    let mut bytes = std::fs::read(&archive).unwrap();
    bytes.truncate(bytes.len() / 2);
    std::fs::write(&archive, &bytes).unwrap();
    let damaged = load(&folder, &app, system).unwrap_err();
    assert!(
        damaged.contains("the saved home") && damaged.contains("tar"),
        "{damaged}"
    );

    let (folder, _) = saved_home(&root.path().join("second"), "0.9.0");
    std::fs::write(folder.join(RECORD), "{").unwrap();
    let app = root.path().join("vm2/share/readwyn");
    assert!(load(&folder, &app, system).unwrap_err().contains(RECORD));
    assert!(!app.exists());

    let (folder, _) = saved_home(&root.path().join("third"), "0.9.0");
    let other = if system == "linux" { "macos" } else { "linux" };
    assert!(load(&folder, &app, other).unwrap_err().contains("not of"));
}

#[test]
fn the_facts_keep_their_keys_and_a_lost_fact_is_a_difference() {
    let answers = BTreeMap::from([
        (
            "books",
            json!([{"id": 1, "title": "A", "last_read": "x"}, {"id": 2, "title": "B"}]),
        ),
        (
            "highlights",
            json!([{"text": "The house", "note": "Halls"}]),
        ),
        ("shelves", json!([{"name": "Favourites", "count": 2}])),
        (
            "words",
            json!({"total": 1, "words": [{"term": "hall", "saved": "x"}]}),
        ),
        (
            "book show 1",
            json!({"progress": 12.5, "time_read_seconds": 40, "words": 6280}),
        ),
        ("book show 2", json!({"progress": 0, "stars": 4})),
    ]);
    let mut calls = Vec::new();
    let saved = facts(&mut |args| {
        calls.push(args.join(" "));
        Ok(answers[args.join(" ").as_str()].clone())
    })
    .unwrap();
    assert_eq!(
        calls,
        [
            "books",
            "highlights",
            "shelves",
            "words",
            "book show 1",
            "book show 2"
        ]
    );
    assert_eq!(
        saved["books"],
        json!([{"id": 1, "title": "A"}, {"id": 2, "title": "B"}])
    );
    assert_eq!(saved["book show 1"], json!({"progress": 12.5}));
    assert_eq!(
        saved["words"],
        json!({"total": 1, "words": [{"term": "hall"}]})
    );
    assert_eq!(differences(&saved, &saved), Vec::<String>::new());

    let mut now = saved.clone();
    now.insert(
        "book show 1".into(),
        json!({"progress": 12.5, "series": "new"}),
    );
    assert_eq!(differences(&saved, &now), Vec::<String>::new());
    now.insert("book show 1".into(), json!({"progress": null}));
    now.insert("highlights".into(), json!([{"text": "The house"}]));
    now.insert("words".into(), json!({"total": 0, "words": []}));
    now.remove("shelves");
    assert_eq!(
        differences(&saved, &now),
        [
            "book show 1 /progress: saved 12.5, now null",
            "highlights /0/note: saved \"Halls\", now gone",
            "shelves: saved, now no answer",
            "words /total: saved 1, now 0",
            "words /words: saved 1 items, now 0",
        ]
    );
}
