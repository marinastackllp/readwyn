use super::*;

use ryn_api::{BookId, Timestamp};
use ryn_store::Event;
use ryn_store::log::encode_line;

fn line(seq: u64, title: &str) -> String {
    let event = Event::TitleSet {
        book: BookId(1),
        title: title.to_owned(),
    };
    encode_line(seq, Timestamp(1000), "owner-1", &event)
}

fn sample() -> (tempfile::TempDir, PathBuf) {
    let home = tempfile::tempdir().unwrap();
    let app = home.path().join("readwyn");
    let library = app.join("Libraries").join("My library");
    std::fs::create_dir_all(library.join("log")).unwrap();
    std::fs::create_dir_all(library.join("blobs")).unwrap();
    let libraries = serde_json::json!({
        "libraries": [{"id": "1", "name": "My library", "data_folder": library}]
    });
    std::fs::write(app.join("libraries.json"), libraries.to_string()).unwrap();
    std::fs::write(library.join("library.json"), r#"{"id": "1", "format": 1}"#).unwrap();
    std::fs::write(
        library.join("log").join("000001.jsonl"),
        format!("{}{}", line(1, "A"), line(2, "B")),
    )
    .unwrap();
    let book = b"the bytes of a book";
    let hash = ryn_hash::sha256_hex(book);
    std::fs::write(library.join("blobs").join(format!("{hash}.epub")), book).unwrap();
    (home, library)
}

fn app_of(library: &Path) -> PathBuf {
    library.parent().unwrap().parent().unwrap().to_path_buf()
}

#[test]
fn a_whole_library_has_no_fault() {
    let (_home, library) = sample();
    let report = check(&app_of(&library)).unwrap();
    assert_eq!(report.faults, Vec::<String>::new());
    assert_eq!(
        (
            report.libraries,
            report.segments,
            report.records,
            report.blobs
        ),
        (1, 1, 2, 1)
    );
}

#[test]
fn a_partial_last_line_is_a_fault() {
    let (_home, library) = sample();
    let segment = library.join("log").join("000001.jsonl");
    let mut text = std::fs::read_to_string(&segment).unwrap();
    let third = line(3, "C");
    text.push_str(&third[..third.len() / 2]);
    std::fs::write(&segment, text).unwrap();
    let report = check(&app_of(&library)).unwrap();
    assert_eq!(report.faults.len(), 1, "{:?}", report.faults);
    assert!(report.faults[0].contains("partial"), "{:?}", report.faults);
}

#[test]
fn a_changed_line_before_the_last_is_a_fault() {
    let (_home, library) = sample();
    let segment = library.join("log").join("000001.jsonl");
    let text = std::fs::read_to_string(&segment)
        .unwrap()
        .replacen("\"A\"", "\"Z\"", 1);
    std::fs::write(&segment, text).unwrap();
    let report = check(&app_of(&library)).unwrap();
    assert_eq!(report.faults.len(), 1, "{:?}", report.faults);
    assert!(
        report.faults[0].contains("000001.jsonl"),
        "{:?}",
        report.faults
    );
}

#[test]
fn a_blob_whose_content_changed_is_a_fault() {
    let (_home, library) = sample();
    let blob = std::fs::read_dir(library.join("blobs"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::write(&blob, b"other bytes").unwrap();
    let report = check(&app_of(&library)).unwrap();
    assert_eq!(report.faults.len(), 1, "{:?}", report.faults);
    assert!(report.faults[0].contains("hash"), "{:?}", report.faults);
}

#[test]
fn a_library_whose_folder_is_gone_is_a_fault() {
    let (_home, library) = sample();
    std::fs::remove_dir_all(&library).unwrap();
    let report = check(&app_of(&library)).unwrap();
    assert_eq!(report.faults.len(), 1, "{:?}", report.faults);
    let folder = library.display().to_string();
    assert!(report.faults[0].contains(&folder), "{:?}", report.faults);
}

#[test]
fn a_library_whose_folder_is_half_removed_is_a_fault() {
    let (_home, library) = sample();
    std::fs::remove_file(library.join("library.json")).unwrap();
    std::fs::remove_dir_all(library.join("log")).unwrap();
    let report = check(&app_of(&library)).unwrap();
    assert_eq!(report.faults.len(), 1, "{:?}", report.faults);
    assert!(
        report.faults[0].contains("library.json"),
        "{:?}",
        report.faults
    );
}

#[test]
fn a_folder_of_a_library_that_cannot_be_read_is_a_fault() {
    for name in ["log", "blobs"] {
        let (_home, library) = sample();
        let folder = library.join(name);
        std::fs::remove_dir_all(&folder).unwrap();
        std::fs::write(&folder, "a file").unwrap();
        let report = check(&app_of(&library)).unwrap();
        assert_eq!(report.faults.len(), 1, "{name}: {:?}", report.faults);
        let folder = folder.display().to_string();
        assert!(report.faults[0].contains(&folder), "{:?}", report.faults);
    }
}

#[test]
fn a_new_library_without_log_and_blobs_has_no_fault() {
    let (_home, library) = sample();
    std::fs::remove_dir_all(library.join("log")).unwrap();
    std::fs::remove_dir_all(library.join("blobs")).unwrap();
    let report = check(&app_of(&library)).unwrap();
    assert_eq!(report.faults, Vec::<String>::new());
}

#[test]
fn an_app_folder_without_libraries_json_is_an_error() {
    let home = tempfile::tempdir().unwrap();
    assert!(check(home.path()).is_err());
}

#[test]
fn a_file_that_comes_and_goes_is_a_change() {
    let (_home, library) = sample();
    let mut watch = Watch::start(&app_of(&library));
    assert_eq!(watch.changed(), None);
    let file = library.join("blobs").join(".tmp-1-0");
    std::fs::write(&file, b"part").unwrap();
    std::fs::remove_file(&file).unwrap();
    let changed = watch.changed().unwrap();
    assert!(changed.starts_with(library.join("blobs")), "{changed:?}");
}

#[test]
fn a_new_line_of_the_log_is_a_change() {
    let (_home, library) = sample();
    let mut watch = Watch::start(&app_of(&library));
    let segment = library.join("log").join("000001.jsonl");
    let mut text = std::fs::read_to_string(&segment).unwrap();
    text.push_str(&line(3, "C"));
    std::fs::write(&segment, text).unwrap();
    assert!(watch.changed().unwrap().starts_with(library.join("log")));
}

#[test]
fn a_new_file_is_the_change_not_its_folder() {
    let (_home, library) = sample();
    let mut watch = Watch::start(&app_of(&library));
    let segment = library.join("log").join("000002.jsonl");
    std::fs::write(&segment, "").unwrap();
    assert_eq!(watch.changed(), Some(segment));
}

#[test]
fn the_queues_count_their_lines() {
    let offline = tempfile::tempdir().unwrap();
    assert!(queues(&offline.path().join("missing")).unwrap().is_empty());
    let a = offline.path().join("a");
    let b = offline.path().join("b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    std::fs::create_dir_all(offline.path().join("no-queue")).unwrap();
    std::fs::write(a.join("queue.jsonl"), "{\"x\":1}\n{\"x\":2}\n\n").unwrap();
    std::fs::write(b.join("queue.jsonl"), "").unwrap();
    std::fs::write(offline.path().join("copies.lock"), "").unwrap();
    assert_eq!(
        queues(offline.path()).unwrap(),
        vec![(a.join("queue.jsonl"), 2), (b.join("queue.jsonl"), 0)]
    );
}

#[test]
fn a_queue_that_cannot_be_read_is_an_error() {
    let offline = tempfile::tempdir().unwrap();
    std::fs::write(offline.path().join("copies.lock"), "").unwrap();
    let queue = offline.path().join("server").join("queue.jsonl");
    std::fs::create_dir_all(&queue).unwrap();
    let error = queues(offline.path()).unwrap_err();
    assert!(error.contains(&queue.display().to_string()), "{error}");
}

#[test]
fn a_folder_of_queues_that_cannot_be_read_is_an_error() {
    let app = tempfile::tempdir().unwrap();
    // Root can read a folder of mode 000, so a file stands in its place.
    let offline = app.path().join("Offline");
    std::fs::write(&offline, "").unwrap();
    let error = queues(&offline).unwrap_err();
    assert!(error.contains(&offline.display().to_string()), "{error}");
}

#[test]
fn a_watch_of_one_folder_sees_a_new_file_in_it() {
    let folder = tempfile::tempdir().unwrap();
    let queue = folder.path().join("server");
    std::fs::create_dir_all(&queue).unwrap();
    let mut watch = Watch::folder(folder.path());
    assert_eq!(watch.changed(), None);
    std::fs::write(queue.join("sent"), "1\n").unwrap();
    assert!(watch.changed().is_some());
}
