//! A change that another Mac queued offline for a book that two merges moved on, one after
//! the other, reaches the last kept book, also after "Free space". Some changes do not
//! follow a merge: `docs/information/server.md`, "Queued changes after a merge".

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, HighlightColor, LibraryId, NewHighlight, Queued};
use ryn_core::reading_time::SessionOwner;
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn added(env: &Env, lib: &LibraryId, title: &str) -> BookId {
    let mut spec = BookSpec::new(title, title);
    spec.chapters = vec![vec![format!("{title} starts with this one paragraph.")]];
    let path = env.file(&format!("{title}.epub"), &books::epub(&spec));
    let report = env.core.add_books(lib, &[path]).unwrap();
    assert!(report.review.is_empty(), "{report:?}");
    report.added[0]
}

fn merge(env: &Env, lib: &LibraryId, other: BookId, keep: BookId) {
    let merge = BookMerge {
        keep,
        others: vec![other],
        files: Vec::new(),
    };
    env.core.merge_duplicates(lib, &merge).unwrap();
}

#[test]
fn a_queued_highlight_reaches_the_last_kept_book_after_a_compaction() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let first = added(&env, &lib, "Persuasion");
    let second = added(&env, &lib, "Middlemarch");
    let third = added(&env, &lib, "Villette");

    // The MacBook made this highlight offline: the library does not have it.
    let highlight = NewHighlight {
        chapter: 0,
        start: 0,
        end: 10,
        color: HighlightColor::Yellow,
        note: Some("made on the train".to_owned()),
    };
    let annotation = env.core.create_highlight(&lib, first, &highlight).unwrap();
    env.core
        .delete_highlight(&lib, first, &annotation.id)
        .unwrap();
    let queued = Queued::Highlight {
        library: lib.clone(),
        book: first,
        local_id: annotation.id.clone(),
        highlight,
        annotation: Box::new(annotation.clone()),
    };

    merge(&env, &lib, first, second);
    merge(&env, &lib, second, third);
    env.core.compact(&lib).unwrap();

    let macbook = SessionOwner::Mac("macbook".to_owned());
    env.core
        .send_queued_for(&macbook, "highlight", &queued)
        .expect("the library takes the highlight");
    let notes: Vec<_> = env
        .core
        .book(&lib, third)
        .unwrap()
        .annotations
        .into_iter()
        .map(|a| (a.id, a.note))
        .collect();
    assert_eq!(notes, [(annotation.id, annotation.note)]);
}
