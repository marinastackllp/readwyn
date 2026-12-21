#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::Path;

use ryn_api::calls::*;
use ryn_api::{BookId, ReadingStatus};
use support::Env;

fn people(root: &Path) -> Vec<Option<String>> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "jsonl") {
                for line in fs::read_to_string(&path).unwrap().lines() {
                    let value: serde_json::Value = serde_json::from_str(line).unwrap();
                    out.push(value["rec"]["by"].as_str().map(str::to_owned));
                }
            }
        }
    }
    out
}

#[test]
fn the_server_creates_its_owner_once_and_keeps_it() {
    let mut env = Env::new();
    let owner = env.core.owner().to_owned();
    assert!(!owner.is_empty());
    env.restart();
    assert_eq!(env.core.owner(), owner);
}

#[test]
fn every_change_belongs_to_the_owner() {
    let env = Env::new();
    let library = env.imported();
    env.core
        .set_status(&library, BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    env.core
        .save_word("forlornness", &library, BookId(1))
        .unwrap();
    let info = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == library)
        .unwrap();
    let owner = Some(env.core.owner().to_owned());
    let library_people = people(&info.data_folder.join("log"));
    assert!(!library_people.is_empty());
    assert!(
        library_people.iter().all(|by| *by == owner),
        "{library_people:?}"
    );
    let word_people = people(&env.paths.words_folder());
    assert!(!word_people.is_empty());
    assert!(word_people.iter().all(|by| *by == owner), "{word_people:?}");
}
