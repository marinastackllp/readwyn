use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::health::{DetailField, DetailsChange, FoundDetails, FoundField, FoundValue};
use ryn_api::{ApiError, BookId, CoverChange, CoverSize, FoundCovers, JobId};
use ryn_protocol::wire::Call;

use crate::fake::{Answer, Fake};

const FOUND: &str = "/srv/cache/covers/found.jpg";
const CURRENT: &str = "/dev/zero";
const FAILS: &str = "/srv/cache/covers/fails.jpg";

const SIZE: CoverSize = CoverSize {
    width: 600,
    height: 900,
};

fn found_covers() -> FoundCovers {
    let change = |found: &str| CoverChange {
        book: BookId(1),
        title: "A Book".into(),
        authors: Vec::new(),
        current: Some(CURRENT.into()),
        current_size: None,
        found: found.into(),
        found_size: SIZE,
        source: "evil".into(),
        source_name: "Evil".into(),
    };
    FoundCovers {
        job: None,
        books: 2,
        changes: vec![change(FOUND), change(FAILS)],
        kept: Vec::new(),
    }
}

fn found_details() -> FoundDetails {
    let change = |file: &str| DetailsChange {
        book: BookId(1),
        title: "A Book".into(),
        authors: Vec::new(),
        thumb: Some(CURRENT.into()),
        fields: vec![FoundField {
            field: DetailField::Cover,
            value: FoundValue::Cover {
                file: file.into(),
                size: SIZE,
            },
            source: "evil".into(),
            source_name: "Evil".into(),
        }],
    };
    FoundDetails {
        job: None,
        books: 2,
        changes: vec![change(FOUND), change(FAILS)],
        kept: Vec::new(),
    }
}

fn server() -> Fake {
    Fake::hostile(|call| match call {
        Call::FoundCovers { .. } => Answer::of(&found_covers()),
        Call::FoundDetails { .. } => Answer::of(&found_details()),
        Call::GetFile { path } if path == Path::new(FOUND) => Answer::File(b"cover"),
        _ => Answer::Fault(ApiError::not_found("no such file")),
    })
}

fn assert_only_copies(covers: Vec<PathBuf>, shown: Vec<Option<PathBuf>>, cache: &Path) {
    let in_cache = |path: &PathBuf| path.starts_with(cache);
    assert!(covers.iter().all(in_cache), "{covers:?}");
    let read: Vec<_> = covers.iter().map(|path| std::fs::read(path).ok()).collect();
    assert_eq!(read, [Some(b"cover".to_vec()), None]);
    assert_eq!(shown, [None, None]);
}

#[test]
fn sec_found_covers_of_another_server_give_no_server_path() {
    let dir = tempfile::tempdir().unwrap();
    let found = server().wired(dir.path().into()).found_covers(JobId(1));
    let (covers, shown) = found
        .unwrap()
        .changes
        .into_iter()
        .map(|change| (change.found, change.current))
        .unzip();
    assert_only_copies(covers, shown, dir.path());
}

#[test]
fn sec_found_details_of_another_server_give_no_server_path() {
    let dir = tempfile::tempdir().unwrap();
    let found = server().wired(dir.path().into()).found_details(JobId(1));
    let (covers, shown) = found
        .unwrap()
        .changes
        .into_iter()
        .map(|change| match &change.fields[0].value {
            FoundValue::Cover { file, .. } => (file.clone(), change.thumb),
            other => panic!("{other:?}"),
        })
        .unzip();
    assert_only_copies(covers, shown, dir.path());
}
