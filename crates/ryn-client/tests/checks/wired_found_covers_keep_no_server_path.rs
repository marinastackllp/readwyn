// A found cover of "Find better covers" and of "Fetch missing details" from the server of
// another Mac is a path in the file cache of this Mac, never a path that the server gave
// (`docs/security.md`), also when its download fails or is over the image limit.

use std::io::{BufReader, BufWriter, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::health::{DetailField, DetailsChange, FoundDetails, FoundField, FoundValue};
use ryn_api::{ApiError, BookId, CoverChange, CoverSize, FoundCovers, JobId};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_client::files::MAX_IMAGE_BYTES;
use ryn_protocol::wire::{Call, Hello, Opening, Reply, read_frame, write_frame};

/// A found cover whose `GetFile` fails.
const FAILS: &str = "/srv/cache/covers/fails.jpg";
/// A found cover whose `GetFile` answer is over [`MAX_IMAGE_BYTES`].
const HUGE: &str = "/srv/cache/covers/huge.jpg";

fn size() -> CoverSize {
    CoverSize {
        width: 600,
        height: 900,
    }
}

fn found_covers() -> FoundCovers {
    let change = |book: u64, found: &str| CoverChange {
        book: BookId(book as _),
        title: "A Book".into(),
        authors: Vec::new(),
        current: None,
        current_size: None,
        found: PathBuf::from(found),
        found_size: size(),
        source: "evil".into(),
        source_name: "Evil".into(),
    };
    FoundCovers {
        job: None,
        books: 2,
        changes: vec![change(1, FAILS), change(2, HUGE)],
        kept: Vec::new(),
    }
}

fn found_details() -> FoundDetails {
    let field = |file: &str| FoundField {
        field: DetailField::Cover,
        value: FoundValue::Cover {
            file: PathBuf::from(file),
            size: size(),
        },
        source: "evil".into(),
        source_name: "Evil".into(),
    };
    let change = |book: u64, file: &str| DetailsChange {
        book: BookId(book as _),
        title: "A Book".into(),
        authors: Vec::new(),
        thumb: None,
        fields: vec![field(file)],
    };
    FoundDetails {
        job: None,
        books: 2,
        changes: vec![change(1, FAILS), change(2, HUGE)],
        kept: Vec::new(),
    }
}

/// Writes the header of a frame that announces a body of `body_len` bytes, and no body.
fn announce(write: &mut impl Write, header: &Reply, body_len: u64) -> std::io::Result<()> {
    let json = serde_json::to_vec(header).map_err(std::io::Error::other)?;
    write.write_all(&(json.len() as u32).to_be_bytes())?;
    write.write_all(&json)?;
    write.write_all(&body_len.to_be_bytes())?;
    write.flush()
}

fn serve(stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let (read, write) = crate::fake::tls(stream, "evil")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    write_frame(&mut write, &crate::fake::greeting("evil", "Evil Mac"), &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(&mut write, &crate::fake::welcome(), &[])?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        let value = |v: serde_json::Result<serde_json::Value>| {
            Reply::Ok(v.unwrap_or(serde_json::Value::Null))
        };
        match call {
            Call::FoundCovers { .. } => write_frame(
                &mut write,
                &value(serde_json::to_value(found_covers())),
                &[],
            )?,
            Call::FoundDetails { .. } => write_frame(
                &mut write,
                &value(serde_json::to_value(found_details())),
                &[],
            )?,
            Call::GetFile { path } if path == Path::new(HUGE) => {
                // The client refuses the answer from its announced length and closes the
                // connection.
                announce(
                    &mut write,
                    &Reply::Ok(serde_json::Value::Null),
                    MAX_IMAGE_BYTES + 1,
                )?;
                return Ok(());
            }
            Call::GetFile { .. } => write_frame(
                &mut write,
                &Reply::Err(ApiError::not_found("no such file")),
                &[],
            )?,
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

/// A [`Wired`] of the malicious server, with its file cache in `cache`.
fn wired(cache: PathBuf) -> Wired {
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
    let pool = Pool::new(
        Endpoint::Tcp(address),
        Identity {
            mac_id: "mac-v".into(),
            mac_name: "Mac V".into(),
        },
        Some(crate::fake::paired("evil")),
    );
    Wired::remote(pool, cache)
}

fn in_cache(name: &str, path: &Path, cache: &Path) {
    assert!(
        path.starts_with(cache),
        "{name} gave the found cover {} for the UI to read: a path that the server of \
         another Mac chose, not a path in {}",
        path.display(),
        cache.display(),
    );
}

#[test]
fn sec_found_covers_of_another_server_give_no_server_path() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("files");
    let (tx, rx) = mpsc::channel();
    let for_call = cache.clone();
    std::thread::spawn(move || {
        let _ = tx.send(
            wired(for_call)
                .found_covers(JobId(1))
                .map_err(|e| e.message),
        );
    });
    let found = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("found_covers finished within 10 s")
        .expect("the server answered FoundCovers");
    for change in &found.changes {
        in_cache("found_covers", &change.found, &cache);
        if let Some(current) = &change.current {
            in_cache("found_covers", current, &cache);
        }
    }
}

#[test]
fn sec_found_details_of_another_server_give_no_server_path() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("files");
    let (tx, rx) = mpsc::channel();
    let for_call = cache.clone();
    std::thread::spawn(move || {
        let _ = tx.send(
            wired(for_call)
                .found_details(JobId(1))
                .map_err(|e| e.message),
        );
    });
    let found = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("found_details finished within 10 s")
        .expect("the server answered FoundDetails");
    for change in &found.changes {
        if let Some(thumb) = &change.thumb {
            in_cache("found_details", thumb, &cache);
        }
        for field in &change.fields {
            if let FoundValue::Cover { file, .. } = &field.value {
                in_cache("found_details", file, &cache);
            }
        }
    }
}
