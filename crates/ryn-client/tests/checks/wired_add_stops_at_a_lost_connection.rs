use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{AddReport, ApiResult, ErrorKind, LibraryId};
use ryn_client::Wired;

use crate::fake::{Answer, Fake, greeting};

const FILES: usize = 20;

fn assert_stops(add: impl FnOnce(&Wired, &LibraryId, &[PathBuf]) -> ApiResult<AddReport>) {
    let folder = tempfile::tempdir().unwrap();
    let files: Vec<PathBuf> = (0..FILES)
        .map(|n| folder.path().join(format!("{n}.epub")))
        .collect();
    for file in &files {
        std::fs::write(file, b"book").unwrap();
    }
    let server = Fake::serve(greeting("server", "Mac A"), |_| {
        Answer::LastBeforeGone("/uploads/0.epub".into())
    });
    let wired = server.wired(folder.path().join("cache"));

    let error = add(&wired, &LibraryId("library".into()), &files).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Network);
    let later = server.connections() - 1;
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
