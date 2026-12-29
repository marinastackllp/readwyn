use std::path::{Path, PathBuf};

use ryn_api::{FileInfo, Format};
use ryn_fixtures::narration::{self, Audio, Voice};

use super::*;

fn write(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn file(path: &Path, hash: &str) -> FileInfo {
    FileInfo {
        format: Format::Epub,
        path: path.to_owned(),
        content_hash: hash.to_owned(),
        size: 0,
        original_name: None,
        converted_from: None,
        added: None,
    }
}

#[test]
fn a_file_with_media_overlays_that_play_has_a_narration_and_a_plain_file_has_none() {
    let dir = tempfile::tempdir().unwrap();
    let narrated = write(
        &dir,
        "night.epub",
        &narration::epub_in(&Voice::Tone, Audio::Mp3).unwrap(),
    );
    let plain = write(&dir, "plain.epub", &ryn_fixtures::structure::epub());
    let known = KnownNarrations::default();
    assert!(known.of(&file(&narrated, "a")));
    assert!(!known.of(&file(&plain, "b")));
    assert!(!known.of(&file(&dir.path().join("missing.epub"), "c")));
}

#[test]
fn the_answer_for_a_file_is_kept_by_its_content_hash() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(
        &dir,
        "night.epub",
        &narration::epub_in(&Voice::Tone, Audio::Mp3).unwrap(),
    );
    let known = KnownNarrations::default();
    assert!(known.of(&file(&path, "a")));
    std::fs::write(&path, ryn_fixtures::structure::epub()).unwrap();
    assert!(known.of(&file(&path, "a")));
    assert!(!known.of(&file(&path, "b")));
}

#[test]
fn a_narrated_book_whose_file_comes_back_has_its_narration_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("night.epub");
    let known = KnownNarrations::default();
    let last = LastNarration::default();
    assert!(!known.of(&file(&path, "a")));
    assert!(last.of(&path).is_none());
    write(
        &dir,
        "night.epub",
        &narration::epub_in(&Voice::Tone, Audio::Mp3).unwrap(),
    );
    assert!(known.of(&file(&path, "a")));
    assert!(last.of(&path).is_some());
}
