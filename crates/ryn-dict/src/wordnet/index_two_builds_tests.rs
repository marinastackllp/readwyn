//! Two builds of the index at once (two copies of the app download Open English WordNet at
//! the same time): each build writes its own temporary file, and each rename puts a whole index in
//! place. A build never takes the file of the other build, and never says that a file is
//! gone because the other build renamed it (`docs/reading/dictionaries.md`, "Two copies of the
//! app").

use super::*;

use std::io::Cursor;

/// A file of `count` English nouns.
fn file(count: usize) -> String {
    let words: Vec<(String, String)> = (0..count)
        .map(|i| (format!("word{i}"), format!("the word number {i}")))
        .collect();
    let words: Vec<(&str, &str)> = words
        .iter()
        .map(|(w, d)| (w.as_str(), d.as_str()))
        .collect();
    crate::wordnet::test_files::nouns(&words)
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("the folder reads")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn the_file_of_a_build_names_this_process_and_is_new_for_each_build() {
    let path = Path::new("/dictionaries/WordNet/wordnet.db");
    let first = part_path(path);
    let second = part_path(path);
    assert_ne!(first, second);
    assert_eq!(first.parent(), path.parent());
    let name = first
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    assert!(name.starts_with(".wordnet.db."), "{name}");
    assert_eq!(
        ryn_api::fs_temp::temporary_process(&name),
        Some(std::process::id())
    );
}

#[test]
fn two_builds_at_once_both_put_a_whole_index_in_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("wordnet.db");
    let data = file(2000);
    let results: Vec<Result<u64, String>> = std::thread::scope(|scope| {
        let builds: Vec<_> = (0..2)
            .map(|_| scope.spawn(|| build(&mut Cursor::new(data.as_bytes()), &path)))
            .collect();
        builds
            .into_iter()
            .map(|b| b.join().expect("the build ends"))
            .collect()
    });
    assert_eq!(results, [Ok(2000), Ok(2000)]);
    let index = Index::open_built(&path)
        .expect("the index reads")
        .expect("the index has the format");
    assert!(index.has("word1999"));
    assert_eq!(names(dir.path()), ["wordnet.db"]);
}
