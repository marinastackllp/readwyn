use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{AddReport, ApiResult, ErrorKind, LibraryId};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_protocol::wire::{Call, Hello, Opening, Reply, read_frame, write_frame};

const FILES: usize = 20;

fn store_one_file(stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let (read, write) = crate::fake::tls(stream, "server")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    write_frame(&mut write, &crate::fake::greeting("server", "Mac A"), &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(&mut write, &crate::fake::welcome(), &[])?;
    let _ = read_frame::<Call>(&mut read)?;
    write_frame(&mut write, &Reply::Ok("/uploads/0.epub".into()), &[])
}

fn server_that_leaves_after_one_file() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let connections = Arc::new(AtomicUsize::new(0));
    let count = connections.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if count.fetch_add(1, Ordering::SeqCst) == 0 {
                let _ = store_one_file(stream);
            }
        }
    });
    (address, connections)
}

fn assert_stops(add: impl FnOnce(&Wired, &LibraryId, &[PathBuf]) -> ApiResult<AddReport>) {
    let folder = tempfile::tempdir().unwrap();
    let files: Vec<PathBuf> = (0..FILES)
        .map(|n| folder.path().join(format!("{n}.epub")))
        .collect();
    for file in &files {
        std::fs::write(file, b"book").unwrap();
    }
    let (address, connections) = server_that_leaves_after_one_file();
    let pool = Pool::new(
        Endpoint::Tcp(address),
        Identity {
            mac_id: "mac-b".into(),
            mac_name: "Mac B".into(),
        },
        Some(crate::fake::paired("server")),
    );
    let wired = Wired::remote(pool, folder.path().join("cache"));
    let library = LibraryId("library".into());

    let error = add(&wired, &library, &files).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Network);
    let later = connections.load(Ordering::SeqCst) - 1;
    assert!(later <= 2, "{later} connections after the loss");
}

#[test]
fn an_add_of_books_ends_when_the_connection_is_lost() {
    assert_stops(|wired, library, files| wired.add_books(library, files));
}

#[test]
fn an_add_of_reviewed_books_ends_when_the_connection_is_lost() {
    assert_stops(|wired, library, files| {
        let choice = |path: &PathBuf| AddChoice {
            path: path.clone(),
            action: AddAction::NewBook,
        };
        wired.add_reviewed(library, &files.iter().map(choice).collect::<Vec<_>>())
    });
}
