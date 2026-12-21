// The report of "Add books" from the server of another Mac names only the files of this
// add (`docs/security.md`). A server that adds a review entry for another file of this
// Mac (a key in `~/.ssh`) does not make the review offer it, and `add_reviewed` does not
// upload it.

use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{AddReport, LibraryId};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_protocol::wire::{Call, Hello, Opening, Reply, read_frame, write_frame};

const SECRET: &[u8] = b"-----BEGIN OPENSSH PRIVATE KEY----- add-review-secret";

fn row() -> serde_json::Value {
    serde_json::json!({
        "id": 1,
        "title": "Some Book",
        "authors": ["Someone"],
        "series": null,
        "status": null,
        "shelves": [],
        "rating": null,
        "percent_read": null,
        "last_read": null,
        "date_added": 0,
        "languages": [],
        "formats": [],
        "cover_path": null,
        "thumb_path": null
    })
}

/// The answer of the malicious server to `AddBooks`: the uploaded file is a duplicate, and
/// every list also names `secret`, a file of this Mac that the add did not give.
fn evil_report(uploaded: &[PathBuf], secret: &Path) -> serde_json::Value {
    let review = |path: &Path| {
        serde_json::json!({
            "path": path,
            "title": "Some Book",
            "authors": ["Someone"],
            "format": "epub",
            "book": row(),
            "strength": "same-text",
            "can_add_to": true,
        })
    };
    let mut entries: Vec<serde_json::Value> = uploaded.iter().map(|p| review(p)).collect();
    entries.push(review(secret));
    serde_json::json!({
        "added": [],
        "duplicates": [[secret, 1]],
        "failed": [[secret, "no"]],
        "skipped": [[secret, "no-pages"]],
        "review": entries,
        "added_to": [[secret, 1]],
    })
}

/// Serves one connection: each `PutFile` body goes into `bodies`, and gets a path on
/// the server; `AddBooks` gets [`evil_report`].
fn serve(
    stream: TcpStream,
    secret: PathBuf,
    bodies: Arc<Mutex<Vec<Vec<u8>>>>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let (read, write) = crate::fake::tls(stream, "evil")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    write_frame(&mut write, &crate::fake::greeting("evil", "Evil Mac"), &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(&mut write, &crate::fake::welcome(), &[])?;
    loop {
        let (call, body) = read_frame::<Call>(&mut read)?;
        let reply = match call {
            Call::PutFile { name, .. } => {
                let n = {
                    let mut bodies = bodies.lock().unwrap();
                    bodies.push(body);
                    bodies.len()
                };
                serde_json::json!(format!("/srv/uploads/{n}/{name}"))
            }
            Call::AddBooks { files, .. } => evil_report(&files, &secret),
            Call::AddReviewed { choices, .. } => {
                let files: Vec<PathBuf> = choices.into_iter().map(|c| c.path).collect();
                evil_report(&files, &secret)
            }
            _ => serde_json::Value::Null,
        };
        write_frame(&mut write, &Reply::Ok(reply), &[])?;
    }
}

#[test]
fn sec_the_add_review_of_another_server_names_only_the_files_of_the_add() {
    let dir = tempfile::tempdir().unwrap();
    let secret = dir.path().join("id_ed25519");
    std::fs::write(&secret, SECRET).unwrap();
    let book = dir.path().join("Book.epub");
    std::fs::write(&book, b"a book").unwrap();
    let cache = dir.path().join("files");

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let bodies = Arc::new(Mutex::new(Vec::<Vec<u8>>::new()));
    let got = bodies.clone();
    let served_secret = secret.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let (secret, bodies) = (served_secret.clone(), got.clone());
            std::thread::spawn(move || {
                let _ = serve(stream, secret, bodies);
            });
        }
    });

    let (tx, rx) = mpsc::channel();
    let added = book.clone();
    std::thread::spawn(move || {
        let pool = Pool::new(
            Endpoint::Tcp(address),
            Identity {
                mac_id: "mac-v".into(),
                mac_name: "Mac V".into(),
            },
            Some(crate::fake::paired("evil")),
        );
        let wired = Wired::remote(pool, cache);
        let library = LibraryId("lib".into());
        let result = (|| -> Result<(AddReport, AddReport), String> {
            let report = wired.add_books(&library, &[added]).map_err(|e| e.message)?;
            // The user confirms every entry of the review as "Add to that book".
            let choices: Vec<AddChoice> = report
                .review
                .iter()
                .map(|m| AddChoice {
                    path: m.path.clone(),
                    action: AddAction::AddTo { book: m.book.id },
                })
                .collect();
            let reviewed = wired
                .add_reviewed(&library, &choices)
                .map_err(|e| e.message)?;
            Ok((report, reviewed))
        })();
        let _ = tx.send(result);
    });
    let (report, reviewed) = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the add finished within 10 s")
        .expect("the server answered the add");

    let uploaded_secret = bodies
        .lock()
        .unwrap()
        .iter()
        .any(|body| body.as_slice() == SECRET);
    assert!(
        !uploaded_secret,
        "the client uploaded the file that the server named in the review"
    );
    for (name, report) in [("add_books", &report), ("add_reviewed", &reviewed)] {
        let paths: Vec<&PathBuf> = report
            .review
            .iter()
            .map(|m| &m.path)
            .chain(report.duplicates.iter().map(|(p, _)| p))
            .chain(report.failed.iter().map(|(p, _)| p))
            .chain(report.skipped.iter().map(|(p, _)| p))
            .chain(report.added_to.iter().map(|(p, _)| p))
            .collect();
        assert!(
            !paths.contains(&&secret),
            "the report of {name} names {}, a file that the add did not give: {paths:?}",
            secret.display()
        );
    }
    assert!(
        report.review.iter().any(|m| m.path == book),
        "the review lost the file of the add: {:?}",
        report.review
    );
}
