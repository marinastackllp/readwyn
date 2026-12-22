//! The App Sandbox (`docs/engine/server.md`, "The App Sandbox"): the app reads a calibre
//! library or a Kobo only after the user selects it, and remembers each selection.

#[path = "../support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ryn_api::calls::*;
use ryn_api::{ApiResult, ErrorKind, FolderUse};
use ryn_core::access::{Bookmarks, Opened};
use support::Env;

#[derive(Default)]
struct FakeBookmarks {
    opened: Mutex<Vec<PathBuf>>,
}

impl Bookmarks for FakeBookmarks {
    fn create(&self, folder: &Path, _with: FolderUse) -> ApiResult<Vec<u8>> {
        Ok(folder.to_string_lossy().as_bytes().to_vec())
    }

    fn open(&self, bookmark: &[u8]) -> Option<Opened> {
        let folder = PathBuf::from(String::from_utf8(bookmark.to_vec()).unwrap());
        self.opened.lock().unwrap().push(folder.clone());
        Some(Opened {
            folder,
            stale: false,
        })
    }
}

#[test]
fn in_the_sandbox_the_import_needs_a_selected_folder() {
    let mut env = Env::new();
    env.core
        .set_sandbox(Some(Arc::new(FakeBookmarks::default())));
    assert!(env.core.sandboxed());
    ryn_fixtures::calibre::write_standard_library(&env.core.default_calibre_library());
    let error = env.core.import_calibre(None).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(env.core.libraries().unwrap().is_empty(), "no library made");
}

#[test]
fn in_the_sandbox_a_selected_folder_is_remembered_and_opened() {
    let mut env = Env::new();
    let bookmarks = Arc::new(FakeBookmarks::default());
    env.core.set_sandbox(Some(bookmarks.clone()));
    let source = env.dir.path().join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&source);
    env.core.remember_folder(&source, FolderUse::Read).unwrap();

    // Another process, for example the background server, opens the bookmark.
    env.restart();
    let again = Arc::new(FakeBookmarks::default());
    env.core.set_sandbox(Some(again.clone()));
    env.core.import_calibre(Some(source.clone())).unwrap();
    assert_eq!(*again.opened.lock().unwrap(), vec![source]);
}

#[test]
fn outside_the_sandbox_nothing_changes() {
    let env = Env::new();
    assert!(!env.core.sandboxed());
    env.core
        .remember_folder(Path::new("/nowhere"), FolderUse::Read)
        .unwrap();
    assert!(!env.core.paths().app_support.join("access.json").exists());
}

#[test]
fn a_folder_allowed_for_the_command_line_opens_for_an_add_in_another_process() {
    use ryn_fixtures::books::{BookSpec, epub};

    let mut env = Env::new();
    let lib = env.imported();
    let file = env.file(
        "harbour.epub",
        &epub(&BookSpec::new("A Quiet Harbour", "Noor Ellis")),
    );
    let folder = file.parent().unwrap().to_owned();
    env.core
        .set_sandbox(Some(Arc::new(FakeBookmarks::default())));
    assert_eq!(
        env.core.allow_command_line_folder(&folder).unwrap(),
        vec![folder.clone()]
    );

    // The process that holds the libraries for a command, for example the background
    // server, opens the folder before it reads the file.
    env.restart();
    let holder = Arc::new(FakeBookmarks::default());
    env.core.set_sandbox(Some(holder.clone()));
    let report = env.core.add_books(&lib, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    assert_eq!(*holder.opened.lock().unwrap(), vec![folder]);
}

#[test]
fn a_removed_folder_of_the_command_line_leaves_the_list() {
    let mut env = Env::new();
    env.core
        .set_sandbox(Some(Arc::new(FakeBookmarks::default())));
    let books = env.dir.path().join("Books");
    let papers = env.dir.path().join("Papers");
    env.core.allow_command_line_folder(&books).unwrap();
    env.core.allow_command_line_folder(&papers).unwrap();
    assert_eq!(
        env.core.remove_command_line_folder(&books).unwrap(),
        vec![papers.clone()]
    );
    assert_eq!(env.core.command_line_folders().unwrap(), vec![papers]);
}

#[test]
fn outside_the_sandbox_the_command_line_has_no_folders() {
    let env = Env::new();
    let books = env.dir.path().join("Books");
    assert!(
        env.core
            .allow_command_line_folder(&books)
            .unwrap()
            .is_empty()
    );
    assert!(env.core.command_line_folders().unwrap().is_empty());
    assert!(!env.core.paths().app_support.join("access.json").exists());
}
