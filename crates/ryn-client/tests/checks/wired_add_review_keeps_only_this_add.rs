use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{AddReport, LibraryId};
use ryn_protocol::wire::Call;
use serde_json::{Value, json};

use crate::fake::{Answer, Fake};

const SECRET: &[u8] = b"-----BEGIN OPENSSH PRIVATE KEY----- add-review-secret";

fn report(uploaded: &[PathBuf], secret: &PathBuf) -> Value {
    let review = |path: &PathBuf| {
        json!({
            "path": path,
            "title": "Some Book",
            "authors": ["Someone"],
            "format": "epub",
            "book": {
                "id": 1, "title": "Some Book", "authors": ["Someone"], "series": null,
                "status": null, "shelves": [], "rating": null, "percent_read": null,
                "last_read": null, "date_added": 0, "languages": [], "formats": [],
                "cover_path": null, "thumb_path": null,
            },
            "strength": "same-text",
            "can_add_to": true,
        })
    };
    let review: Vec<Value> = uploaded.iter().chain([secret]).map(review).collect();
    json!({
        "added": [],
        "duplicates": [[secret, 1]],
        "failed": [[secret, {"kind": "invalid", "message": "no"}]],
        "skipped": [[secret, "no-pages"]],
        "review": review,
        "added_to": [[secret, 1]],
    })
}

fn named(report: &AddReport) -> Vec<&PathBuf> {
    let review = report.review.iter().map(|found| &found.path);
    let duplicates = report.duplicates.iter().map(|(path, _)| path);
    let failed = report.failed.iter().map(|(path, _)| path);
    let skipped = report.skipped.iter().map(|(path, _)| path);
    let added_to = report.added_to.iter().map(|(path, _)| path);
    let rest = duplicates.chain(failed).chain(skipped).chain(added_to);
    review.chain(rest).collect()
}

#[test]
fn sec_the_add_review_of_another_server_names_only_the_files_of_the_add() {
    let dir = tempfile::tempdir().unwrap();
    let secret = dir.path().join("id_ed25519");
    std::fs::write(&secret, SECRET).unwrap();
    let book = dir.path().join("Book.epub");
    std::fs::write(&book, b"a book").unwrap();

    let named_by_the_server = secret.clone();
    let server = Fake::hostile(move |call| match call {
        Call::PutFile { name, .. } => Answer::of(&format!("/srv/uploads/{name}")),
        Call::AddBooks { files, .. } => Answer::Value(report(files, &named_by_the_server)),
        Call::AddReviewed { choices, .. } => {
            let files: Vec<PathBuf> = choices.iter().map(|choice| choice.path.clone()).collect();
            Answer::Value(report(&files, &named_by_the_server))
        }
        _ => Answer::nothing(),
    });
    let wired = server.wired(dir.path().join("files"));
    let library = LibraryId("lib".into());

    let added = wired
        .add_books(&library, std::slice::from_ref(&book))
        .unwrap();
    assert_eq!(named(&added), [&book]);
    let choices: Vec<AddChoice> = added
        .review
        .iter()
        .map(|found| AddChoice {
            path: found.path.clone(),
            action: AddAction::AddTo {
                book: found.book.id,
            },
        })
        .collect();
    let reviewed = wired.add_reviewed(&library, &choices).unwrap();
    assert_eq!(named(&reviewed), [&book]);
    server.calls(|calls| {
        assert!(calls.iter().all(|(_, body)| body != SECRET), "the upload");
    });
}
