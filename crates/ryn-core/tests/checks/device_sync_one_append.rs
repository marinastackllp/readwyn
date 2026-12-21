//! A sync from an e-reader puts all its records in the library in one append: a fault in
//! the middle leaves the library as before the sync or as after it, never with a part of
//! the sync (`docs/storage.md`, "Records"; `docs/devices/kobo.md`, "A sync that stops").

#[path = "../support/mod.rs"]
mod support;

use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, SyncDirection};
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};
use ryn_store::Event;
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";

fn data_folder(env: &Env, lib: &LibraryId) -> PathBuf {
    env.core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| &l.id == lib)
        .unwrap()
        .data_folder
}

/// The records of the log of the library, in the order of their numbers.
fn records(env: &Env, lib: &LibraryId) -> Vec<ryn_store::log::LogRecord> {
    let mut all: Vec<ryn_store::log::LogRecord> =
        ryn_store::log::read_all(&data_folder(env, lib).join("log"))
            .unwrap()
            .into_iter()
            .flat_map(|segment| segment.records)
            .collect();
    all.sort_by_key(|record| record.seq);
    all
}

/// A classic Kindle with Dune, opened at its middle, with a highlight and a note.
fn kindle_with_dune(env: &Env) -> PathBuf {
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 1)
        .unwrap()
        .spec;
    let mut dune = KindleBook::new(DUNE_PATH, spec, 0x00D0_0E01);
    let html = dune.html();
    let paragraph = &dune.spec.chapters[1][1];
    let start = html.find(paragraph.as_str()).unwrap() as u32;
    let highlight = "sand sand sand";
    let end = start + highlight.len() as u32;
    let note_at = start + 20;
    dune.mbp = Some(kindle_mbp(
        "Dune",
        dune.uid,
        html.len() as u32 / 2,
        1_790_000_000,
        &[
            MbpEntry::Highlight {
                start,
                end,
                text: highlight.into(),
            },
            MbpEntry::Note {
                start: note_at,
                end: note_at + 4,
                text: "Dry.".into(),
            },
        ],
    ));
    let mount = env.paths.mount_roots[0].join("Kindle");
    write_kindle(&mount, &[dune]);
    mount
}

#[test]
fn a_first_sync_from_an_e_reader_is_one_append() {
    // The clock of the tests moves on at each reading, so each append has its own time.
    let env = Env::new();
    let lib = env.imported();
    let mount = kindle_with_dune(&env);
    let before = records(&env, &lib).len();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let all = records(&env, &lib);
    let new = &all[before..];
    // The registration of the Kindle, the progress, the highlights, and the record of the
    // sync.
    assert!(new.len() >= 4, "{new:?}");
    let has = |wanted: fn(&Event) -> bool| new.iter().any(|r| wanted(&r.event));
    assert!(has(|e| matches!(e, Event::DeviceRegistered { .. })));
    assert!(has(
        |e| matches!(e, Event::ProgressRecorded { book, .. } if *book == DUNE)
    ));
    assert!(has(|e| matches!(e, Event::SyncApplied { .. })));
    let times: std::collections::BTreeSet<i64> = new.iter().map(|r| r.ts.0).collect();
    assert_eq!(times.len(), 1, "the sync took {} appends", times.len());
}
