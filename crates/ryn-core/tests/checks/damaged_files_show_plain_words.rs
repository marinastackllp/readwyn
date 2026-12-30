use crate::support::{self, Env};
use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ErrorKind, LibraryId};
use ryn_fixtures::books::{self, BookSpec};
use ryn_text::text;

fn library(env: &Env) -> (LibraryId, BookId) {
    let library = env.core.create_library("Library").unwrap().id;
    let mut spec = BookSpec::new("Harbour", "Ada Brook");
    spec.chapters = vec![books::paragraphs(1, 10, "harbour")];
    let file = env.file("harbour.epub", &books::epub(&spec));
    let book = env.core.add_books(&library, &[file]).unwrap().added[0];
    (library, book)
}

#[test]
fn a_damaged_mark_of_a_compaction_shows_no_path_and_no_words_of_the_parser() {
    let mut env = Env::new();
    let (library, _) = library(&env);
    let log = support::data_folder(&env.core, &library).join("log");
    env.core.close_all();
    std::fs::write(log.join("compaction.commit"), b"{\"seq\": bad").unwrap();
    env.restart();
    let error = env.core.list_books(&library, &BookQuery::default());
    assert_eq!(error.unwrap_err().message, text!("fault-file-failed"));
}

#[test]
fn a_step_on_a_damaged_book_file_shows_no_words_of_the_parser() {
    let env = Env::new();
    let (library, book) = library(&env);
    for file in &env.core.book(&library, book).unwrap().files {
        let bytes = std::fs::read(&file.path).unwrap();
        std::fs::write(&file.path, &bytes[..bytes.len() / 2]).unwrap();
    }
    let words = env.core.count_words(&library, book).unwrap_err();
    let access = env.core.book_accessibility(&library, book).unwrap_err();
    for error in [words, access] {
        assert_eq!(error.message, text!("formats-book-does-not-read"));
        assert_eq!(error.kind, ErrorKind::Invalid);
    }
}
