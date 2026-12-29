use super::*;

use std::collections::BTreeMap;
use std::sync::Arc;

use parking_lot::Condvar;
use ryn_protocol::wire::Reply;

#[derive(Default)]
struct Received {
    files: Mutex<BTreeMap<String, Vec<u8>>>,
    folder: Mutex<String>,
    on_windows: bool,
}

/// The server keeps each file, and `before` runs before each answer.
fn pool_of(received: &Arc<Received>, before: impl Fn(&str) + Send + Sync + 'static) -> Pool {
    let received = Arc::clone(received);
    crate::conn::fake::serve(move |call, body| {
        let Call::PutFile { name, dir, .. } = call else {
            panic!("{call:?}")
        };
        before(&name);
        let dir = dir.unwrap_or_default();
        let (folder, separator) = if received.on_windows {
            (format!(r"uploads\{dir}"), r"\")
        } else {
            (format!("/server/uploads/{dir}"), "/")
        };
        let stored = format!("{folder}{separator}{}", name.replace('/', separator));
        *received.folder.lock() = folder;
        received.files.lock().insert(name, body);
        (Reply::Ok(serde_json::json!(stored)), Vec::new())
    })
}

#[core::prelude::v1::test]
fn sec_the_small_files_of_a_folder_go_on_several_connections() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("Kindle");
    fs::create_dir_all(root.join("documents/Books")).unwrap();
    let mut expected = BTreeMap::new();
    for i in 0..PARALLEL * 2 {
        let name = format!("documents/Books/Book {i}.txt");
        fs::write(root.join(&name), b"").unwrap();
        expected.insert(name, Vec::new());
    }
    let large = vec![b'x'; PARALLEL_UPLOAD_BYTES as usize + 1];
    let clippings = "documents/My Clippings.txt";
    fs::write(root.join(clippings), &large).unwrap();
    expected.insert(clippings.to_owned(), large);

    let received = Arc::new(Received::default());
    let running = (Mutex::new(0), Condvar::new());
    let pool = pool_of(&received, move |name| {
        if name == clippings {
            return;
        }
        let (count, more) = &running;
        let mut count = count.lock();
        *count += 1;
        more.notify_all();
        let wait = std::time::Duration::from_secs(20);
        let alone = more.wait_while_for(&mut count, |count| *count < 2, wait);
        assert!(!alone.timed_out(), "the files went one call after another");
    });
    let stored = upload_folder_with_empty(&pool, &root, &[]).unwrap();

    assert_eq!(*received.files.lock(), expected);
    assert!(stored.starts_with("/server/uploads"));
    assert_eq!(stored.components().count(), 4);
}

#[core::prelude::v1::test]
fn sec_the_empty_files_of_a_list_go_as_files_of_the_folder() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("Kindle");
    fs::create_dir_all(root.join("system")).unwrap();
    fs::write(root.join("system/version.txt"), b"5.16").unwrap();
    let empty = ["documents/Emma.txt", "documents/Books/Dune.txt"];
    let hostile = ["", "/etc/hosts", "documents/../../Dune.txt", "./Dune.txt"];
    let list: Vec<String> = empty.iter().chain(&hostile).map(|s| (*s).into()).collect();

    let received = Arc::new(Received::default());
    let pool = pool_of(&received, |_| ());
    upload_folder_with_empty(&pool, &root, &list).unwrap();

    let mut expected = BTreeMap::from(empty.map(|name| (name.to_owned(), Vec::new())));
    expected.insert("system/version.txt".to_owned(), b"5.16".to_vec());
    assert_eq!(*received.files.lock(), expected);
}

#[core::prelude::v1::test]
fn a_folder_sent_to_a_server_of_any_system_gets_the_name_that_the_server_reads() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("Calibre Library");
    fs::create_dir_all(root.join("Author/Book")).unwrap();
    let large = vec![b'x'; PARALLEL_UPLOAD_BYTES as usize + 1];
    fs::write(root.join("Author/Book/a.epub"), large).unwrap();

    for on_windows in [false, true] {
        let received = Arc::new(Received {
            on_windows,
            ..Received::default()
        });
        let pool = pool_of(&received, |_| ());
        let stored = upload_folder_with_empty(&pool, &root, &[]).unwrap();
        assert_eq!(
            stored.to_str(),
            Some(received.folder.lock().as_str()),
            "on_windows: {on_windows}"
        );
    }
}
