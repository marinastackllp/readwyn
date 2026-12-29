use std::sync::Mutex;

use ryn_api::{ApiResult, BookId, ChangedNote, LibraryId, PartialBackend};
use ryn_client::offline::{Offline, Queued};

#[derive(Default)]
struct OtherMac {
    came: Mutex<Vec<String>>,
}

impl PartialBackend for OtherMac {
    fn send_queued(&self, _mark: &str, change: &Queued) -> ApiResult<ChangedNote> {
        if let Queued::Word { term, .. } = change {
            self.came.lock().unwrap().push(term.clone());
        }
        Ok(ChangedNote::default())
    }
}

#[test]
fn a_change_after_a_cut_write_of_the_queue_reaches_the_other_mac() {
    let root = tempfile::tempdir().unwrap();
    let offline = Offline::new(root.path().to_owned());
    offline.set_server(Some("server"));
    let folder = root.path().join("server");
    std::fs::create_dir_all(&folder).unwrap();
    let cut = br#"{"kind":"progress","library":"library","book":1,"perc"#;
    std::fs::write(folder.join("queue.jsonl"), cut).unwrap();

    offline
        .queue_word("forlornness", &LibraryId("library".into()), BookId(1))
        .unwrap();
    assert_eq!(offline.pending().words, 1, "the sidebar counts the word");
    let other = OtherMac::default();
    offline.flush(&other).unwrap();
    assert_eq!(*other.came.lock().unwrap(), ["forlornness"]);
}
