use super::*;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
struct Received {
    files: Mutex<BTreeMap<String, Vec<u8>>>,
    connections: AtomicUsize,
    running: AtomicUsize,
    most: AtomicUsize,
    folder: Mutex<String>,
    on_windows: bool,
}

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
        thread::sleep(std::time::Duration::from_millis(2));
        let dir = dir.unwrap_or_default();
        let (folder, separator) = if received.on_windows {
            (format!(r"uploads\{dir}"), r"\")
        } else {
            (format!("/server/uploads/{dir}"), "/")
        };
        let stored = format!("{folder}{separator}{}", name.replace('/', separator));
        *received.folder.lock() = folder;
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
    let large: Vec<u8> = (0..(3 << 20)).map(|i| (i % 251) as u8).collect();
    fs::write(root.join("documents/My Clippings.txt"), &large).unwrap();
    expected.insert("documents/My Clippings.txt".to_owned(), large);

    let received = Arc::new(Received::default());
    let pool = pool_of(&received);
    let stored = upload_folder_with_empty(&pool, &root, &[]).unwrap();

    assert_eq!(*received.files.lock(), expected);
    assert!(
        received.most.load(Ordering::SeqCst) > 1,
        "the files went one call after another"
    );
    assert!(received.connections.load(Ordering::SeqCst) <= PARALLEL + 1);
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

#[core::prelude::v1::test]
fn a_folder_sent_to_a_server_of_any_system_gets_the_name_that_the_server_reads() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("Calibre Library");
    fs::create_dir_all(root.join("Author/Book")).unwrap();
    fs::write(root.join("Author/Book/a.epub"), b"a book").unwrap();

    for on_windows in [false, true] {
        let received = Arc::new(Received {
            on_windows,
            ..Received::default()
        });
        let pool = pool_of(&received);
        let stored = upload_folder_with_empty(&pool, &root, &[]).unwrap();
        assert_eq!(
            stored.to_str(),
            Some(received.folder.lock().as_str()),
            "on_windows: {on_windows}"
        );
    }
}
