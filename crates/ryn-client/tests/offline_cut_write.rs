//! A write of the offline queue that was cut off (a full disk or a power loss) does not
//! take the next change with it: the next change that the user makes while the other Mac
//! is away stays in the queue and reaches the other Mac with the flush.

use std::sync::Mutex;

use ryn_api::{ApiResult, BookId, LibraryId, PartialBackend};
use ryn_client::offline::{Offline, Queued};

/// The other Mac when it is back: it keeps the words that the flush saves.
#[derive(Default)]
struct OtherMac {
    saved: Mutex<Vec<String>>,
}

impl PartialBackend for OtherMac {
    fn send_queued(&self, _mark: &str, change: &Queued) -> ApiResult<()> {
        if let Queued::Word { term, .. } = change {
            self.saved
                .lock()
                .expect("the list of saved words")
                .push(term.clone());
        }
        Ok(())
    }
}

#[test]
fn a_change_after_a_cut_write_of_the_queue_reaches_the_other_mac() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let offline = Offline::new(root.path().to_owned());
    offline.set_server(Some("server"));
    let library = LibraryId("library".to_owned());

    // An earlier append to the queue was cut off: a full disk made `write_all` fail after
    // part of the line, or the power went off during the write. `push_all` removes no
    // byte of a failed write, so the file ends inside a line, without a newline.
    let queue = root.path().join("server").join("queue.jsonl");
    std::fs::create_dir_all(queue.parent().expect("the folder of the queue"))
        .expect("the folder of the queue");
    std::fs::write(
        &queue,
        br#"{"kind":"progress","library":"library","book":1,"perc"#,
    )
    .expect("the cut line");

    // Later, while the other Mac is still away, the user saves a word. The call succeeds.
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

    // The other Mac is back: the flush sends the queue.
    let other = OtherMac::default();
    offline.flush(&other).expect("the flush");
    assert_eq!(
        *other.saved.lock().expect("the list of saved words"),
        vec!["forlornness".to_owned()],
        "the flush dropped the word that the user saved offline: it never reaches the \
         other Mac, and the queue is empty now"
    );
}
