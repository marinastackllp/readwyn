//! A Mac paired as a Guest gets a book without the reading values of the owner: no review,
//! rating, reads, time read, progress, or last-read time
//! (`docs/information/server.md`, "What a level can see and do").

use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{BookDetail, Level, ListenAddress, ReadingStatus};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Reply, read_frame, write_frame};
use ryn_server::{LibraryLock, Server, ServerConfig, client_side};
use ryn_store::StepClock;

#[test]
fn a_guest_mac_gets_no_review_rating_or_reads_of_a_book() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1000);
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core, clock, lock, "Mac A".into()).unwrap();
    server.restart_tcp();
    let library = server.core().libraries().unwrap()[0].id.clone();
    let address = server.tcp_address().expect("the server listens");

    // The owner reads a book on the Mac of the server: a finished read, a rating, and a
    // private review.
    let file = dir.path().join("incoming").join("Piranesi.epub");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(
        &file,
        books::epub(&BookSpec::new("Piranesi", "Susanna Clarke")),
    )
    .unwrap();
    let report = server.core().add_books(&library, &[file]).unwrap();
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    let book = report.added[0];
    let review = "My private review: I read this in hospital, the week after the diagnosis.";
    server
        .core()
        .set_status(&library, book, Some(ReadingStatus::Read))
        .unwrap();
    server.core().set_rating(&library, book, Some(8)).unwrap();
    server
        .core()
        .set_review(&library, book, Some(review.to_owned()))
        .unwrap();
    let owner = server.core().book(&library, book).unwrap();
    assert_eq!(
        owner.review.as_deref(),
        Some(review),
        "the owner sees the review"
    );

    // Another Mac pairs at the Guest level and asks for the book.
    let code = server.new_pairing_code(Level::Guest).unwrap().code;
    let key = HybridKey::generate();
    let stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut stream = client_side::open(stream).unwrap();
    let (_greeting, admission) =
        client_side::pair_with_code(&mut stream, "mac-guest", "Guest Mac", &key, &code).unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Guest
        }
    );
    write_frame(
        &mut stream,
        &Call::Book {
            library: library.clone(),
            book,
        },
        &[],
    )
    .unwrap();
    let (reply, _) = read_frame::<Reply>(&mut stream).unwrap();
    drop(stream);
    server.stop();
    let guest: BookDetail = match reply {
        Reply::Ok(value) => serde_json::from_value(value).unwrap(),
        Reply::Err(error) => panic!("a Guest Mac reads the book: {error:?}"),
    };

    let mut leaked = Vec::new();
    if guest.review.is_some() {
        leaked.push(format!("the review {:?}", guest.review));
    }
    if guest.row.rating.is_some() {
        leaked.push(format!("the rating {:?}", guest.row.rating));
    }
    if !guest.reads.is_empty() {
        leaked.push(format!("the reads {:?}", guest.reads));
    }
    if guest.row.percent_read.is_some() {
        leaked.push(format!("the progress {:?}", guest.row.percent_read));
    }
    if guest.row.last_read.is_some() {
        leaked.push(format!("the last read {:?}", guest.row.last_read));
    }
    if guest.time_spent_seconds.is_some() {
        leaked.push(format!("the time read {:?}", guest.time_spent_seconds));
    }
    assert!(
        leaked.is_empty(),
        "Call::Book of a paired Guest Mac gave the reading data of the owner: {}",
        leaked.join("; ")
    );
}
