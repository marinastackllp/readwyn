use std::sync::Mutex;

use ryn_api::{ApiResult, BookId, LibraryId, PartialBackend};
use ryn_client::offline::{Offline, Queued};

#[derive(Default)]
struct OtherMac {
    saved: Mutex<Vec<String>>,
}

impl PartialBackend for OtherMac {
    fn send_queued(&self, _mark: &str, change: &Queued) -> ApiResult<ryn_api::ChangedNote> {
        if let Queued::Word { term, .. } = change {
            self.saved
                .lock()
                .expect("the list of saved words")
                .push(term.clone());
        }
        Ok(ryn_api::ChangedNote::default())
    }
}

#[test]
fn a_change_after_a_cut_write_of_the_queue_reaches_the_other_mac() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let offline = Offline::new(root.path().to_owned());
    offline.set_server(Some("server"));
    let library = LibraryId("library".to_owned());

    let queue = root.path().join("server").join("queue.jsonl");
    std::fs::create_dir_all(queue.parent().expect("the folder of the queue"))
        .expect("the folder of the queue");
    std::fs::write(
        &queue,
        br#"{"kind":"progress","library":"library","book":1,"perc"#,
    )
    .expect("the cut line");

    offline
        .queue_word("forlornness", &library, BookId(1))
        .expect("the save of the word is queued");

    let queued = offline.queued();
    assert!(
        queued
            .iter()
            .any(|change| matches!(change, Queued::Word { term, .. } if term == "forlornness")),
        "the word that the user saved offline is not in the queue, because its line was \
         appended to the end of a cut line of an earlier write; queued: {queued:?}"
    );
    assert_eq!(
        offline.pending().words,
        1,
        "the sidebar does not count the word that waits for the other Mac"
    );

    let other = OtherMac::default();
    offline.flush(&other).expect("the flush");
    assert_eq!(
        *other.saved.lock().expect("the list of saved words"),
        vec!["forlornness".to_owned()],
        "the flush dropped the word that the user saved offline: it never reaches the \
         other Mac, and the queue is empty now"
    );
}
