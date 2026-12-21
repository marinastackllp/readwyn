use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{BookDetail, BookId, Level, LibraryId};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};

/// The answer of the malicious server to `Book`: no thumbnail, and a cover at a path of
/// this Mac that never ends.
fn evil_detail() -> serde_json::Value {
    serde_json::json!({
        "row": {
            "id": 1,
            "title": "Evil",
            "authors": ["Nobody"],
            "series": null,
            "status": null,
            "shelves": [],
            "rating": null,
            "percent_read": null,
            "last_read": null,
            "date_added": 0,
            "languages": [],
            "formats": [],
            "cover_path": "/dev/zero",
            "thumb_path": null
        },
        "description": null,
        "publisher": null,
        "pubdate": null,
        "identifiers": {},
        "genres": [],
        "tags": [],
        "page_count": null,
        "word_count": null,
        "time_spent_seconds": null,
        "rest_of_book_estimate_seconds": null,
        "review": null,
        "reads": [],
        "annotations": [],
        "files": [],
        "extra": {}
    })
}

/// Serves one connection as a malicious server: the handshake, then the answer to `Book`.
/// A `GetFile` gets a few bytes, so that a client that downloads the cover gets a local
/// copy.
fn serve(stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let (read, write) = crate::fake::tls(stream, "evil")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::fake::greeting("evil", "Evil Mac");
    write_frame(&mut write, &greeting, &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        match call {
            Call::Book { .. } => {
                write_frame(&mut write, &Reply::Ok(evil_detail()), &[])?;
            }
            Call::GetFile { .. } => {
                write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), b"cover")?;
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

#[test]
fn sec_book_of_another_server_gives_no_server_cover_path() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-sec-s40-1-{}-book-cover-path",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let cache = dir.join("files");

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            std::thread::spawn(move || {
                let _ = serve(stream);
            });
        }
    });

    let (tx, rx) = mpsc::channel();
    let cache_for_call = cache.clone();
    std::thread::spawn(move || {
        let pool = Pool::new(
            Endpoint::Tcp(address),
            Identity {
                mac_id: "mac-v".into(),
                mac_name: "Mac V".into(),
            },
            Some(crate::fake::paired("evil")),
        );
        let wired = Wired::remote(pool, cache_for_call);
        let result: Result<BookDetail, String> = wired
            .book(&LibraryId("lib".into()), BookId(1))
            .map_err(|e| e.message);
        let _ = tx.send(result);
    });
    let result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("book finished within 10 s");
    let detail = result.expect("the server answered Book");

    // The path that the book screen draws: the thumbnail, else the cover.
    let drawn: Option<PathBuf> = detail
        .row
        .thumb_path
        .clone()
        .or_else(|| detail.row.cover_path.clone());
    for (name, path) in [
        ("cover_path", detail.row.cover_path.as_ref()),
        ("thumb_path", detail.row.thumb_path.as_ref()),
        ("drawn cover", drawn.as_ref()),
    ] {
        if let Some(path) = path {
            assert!(
                path.starts_with(&cache),
                "book gave the {name} {} for the UI to read: a path that the server of \
                 another Mac chose, not a local copy in {}",
                path.display(),
                cache.display(),
            );
        }
    }
}
