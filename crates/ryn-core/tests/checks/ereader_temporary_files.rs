//! A write to an e-reader that stopped (a kill, a power loss, a read-only e-reader that
//! kept the temporary file) leaves no temporary file after the next start of the app, and
//! the temporary file of a write that runs stays (`docs/storage.md`, "Faults of the
//! computer").

#[path = "../support/mod.rs"]
mod support;

use std::fs;

use ryn_fixtures::kindle::write_kindle;
use ryn_fixtures::kobo::write_device;
use support::Env;

/// The name of a temporary file of a write of `name` by a process that does not run: a
/// process ID above the limit of Linux and macOS.
fn stopped(name: &str) -> String {
    format!(".{name}.99999999-1a.tmp")
}

#[test]
fn the_next_start_removes_the_temporary_files_of_a_stopped_send() {
    let mut env = Env::new();
    let kobo = env.kobo();
    write_device(&kobo, &[]);
    let kindle = env.paths.mount_roots[0].join("Kindle");
    write_kindle(&kindle, &[]);
    fs::create_dir_all(kobo.join("Books")).unwrap();
    fs::create_dir_all(kobo.join(".readwyn")).unwrap();
    let gone = [
        kobo.join("Books")
            .join(stopped("Author 2 - Book 2.kepub.epub")),
        kobo.join(".readwyn").join(stopped("device-id")),
        kindle
            .join("documents")
            .join(stopped("Book 1 - Author 1.mobi")),
    ];
    // The write of a process that runs: the app and its background server write at the
    // same time.
    let running = kobo
        .join("Books")
        .join(ryn_api::fs_temp::temporary_name("Book 3.kepub.epub"));
    for file in gone.iter().chain([&running]) {
        fs::write(file, b"a part of a book").unwrap();
    }
    env.restart();
    for file in &gone {
        assert!(!file.exists(), "{} stays", file.display());
    }
    assert!(running.exists());
}
