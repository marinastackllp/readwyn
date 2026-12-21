//! The upload of a folder (`upload_folder`) sends its small files on several connections
//! at once, and each file once with its bytes (`docs/security.md`). The copy of a Kindle
//! with 100,000 books holds 100,000 placeholders, and one call after another for each of
//! them took most of the 30 s of the step.

use super::*;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// What the fake server received: the bytes of each file by its name, the connections,
/// and the most calls that ran at one time.
#[derive(Default)]
struct Received {
    files: Mutex<BTreeMap<String, Vec<u8>>>,
    connections: AtomicUsize,
    running: AtomicUsize,
    most: AtomicUsize,
}

/// Serves one connection as the server of another Mac: the handshake, then each
/// `PutFile`, whose name and body go to `received`.
fn serve(stream: std::net::TcpStream, received: Arc<Received>) -> std::io::Result<()> {
    use ryn_protocol::wire::{Admission, Hello, Opening, Reply, read_frame, write_frame};
    stream.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
    let (read, write) = crate::conn::fake::tls(stream, "other")?;
    let mut read = std::io::BufReader::new(read);
    let mut write = std::io::BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::conn::fake::greeting("other", "Other Mac");
    write_frame(&mut write, &greeting, &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: ryn_api::Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, body) = read_frame::<Call>(&mut read)?;
        let Call::PutFile { name, dir, .. } = call else {
            write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?;
            continue;
        };
        let now = received.running.fetch_add(1, Ordering::SeqCst) + 1;
        received.most.fetch_max(now, Ordering::SeqCst);
        // A call that takes a moment, as a write of the server does.
        thread::sleep(std::time::Duration::from_millis(2));
        let stored = format!("/server/uploads/{}/{name}", dir.unwrap_or_default());
        received.files.lock().insert(name, body);
        received.running.fetch_sub(1, Ordering::SeqCst);
        write_frame(&mut write, &Reply::Ok(serde_json::json!(stored)), &[])?;
    }
}

fn pool_of(received: &Arc<Received>) -> Pool {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let received = Arc::clone(received);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            received.connections.fetch_add(1, Ordering::SeqCst);
            let received = Arc::clone(&received);
            thread::spawn(move || {
                let _ = serve(stream, received);
            });
        }
    });
    Pool::new(
        crate::conn::Endpoint::Tcp(address),
        crate::conn::Identity {
            mac_id: "mac-a".into(),
            mac_name: "Mac A".into(),
        },
        Some(crate::conn::fake::paired("other")),
    )
}

#[core::prelude::v1::test]
fn sec_the_small_files_of_a_folder_go_on_several_connections() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("Kindle");
    let books = root.join("documents/Books");
    fs::create_dir_all(&books).unwrap();
    let mut expected = BTreeMap::new();
    for i in 0..400 {
        let name = format!("documents/Books/Book {i}.txt");
        fs::write(root.join(&name), b"").unwrap();
        expected.insert(name, Vec::new());
    }
    // A large file goes too, whole.
    let large: Vec<u8> = (0..(3 << 20)).map(|i| (i % 251) as u8).collect();
    fs::write(root.join("documents/My Clippings.txt"), &large).unwrap();
    expected.insert("documents/My Clippings.txt".to_owned(), large);

    let received = Arc::new(Received::default());
    let pool = pool_of(&received);
    let stored = upload_folder(&pool, &root).unwrap();

    assert_eq!(*received.files.lock(), expected);
    assert!(
        received.most.load(Ordering::SeqCst) > 1,
        "the files went one call after another"
    );
    assert!(received.connections.load(Ordering::SeqCst) <= PARALLEL + 1);
    // The answer is the upload folder: the folder of each stored file, without its
    // relative path.
    assert!(stored.starts_with("/server/uploads"));
    assert_eq!(stored.components().count(), 4);
}

#[core::prelude::v1::test]
fn sec_the_empty_files_of_a_list_go_as_files_of_the_folder() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("Kindle");
    fs::create_dir_all(root.join("system")).unwrap();
    fs::write(root.join("system/version.txt"), b"5.16").unwrap();
    let empty: Vec<String> = (0..50)
        .map(|i| format!("documents/Books/Book {i}.txt"))
        .collect();

    let received = Arc::new(Received::default());
    let pool = pool_of(&received);
    upload_folder_with_empty(&pool, &root, &empty).unwrap();

    let mut expected: BTreeMap<String, Vec<u8>> = empty
        .iter()
        .map(|name| (name.clone(), Vec::new()))
        .collect();
    expected.insert("system/version.txt".to_owned(), b"5.16".to_vec());
    assert_eq!(*received.files.lock(), expected);
}
