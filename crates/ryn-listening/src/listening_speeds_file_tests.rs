//! `Voices/speeds.json`: the measured real-time factor of each engine on this computer
//! (`docs/storage.md`, "Voices").

use std::collections::BTreeMap;
use std::fs;

use ryn_tts::catalog::Engine;

use super::{SPEEDS, speeds, store_speed};

/// An entry of an engine that a newer version measured, or a value that this version does
/// not read, leaves the other engines as they are.
#[test]
fn an_engine_of_a_newer_version_leaves_the_other_speeds() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join(SPEEDS),
        r#"{"kokoro":0.4,"matcha":0.1,"piper":{"rtf":0.2}}"#,
    )
    .unwrap();
    assert_eq!(speeds(dir.path()), BTreeMap::from([(Engine::Kokoro, 0.4)]));
}

/// A new measure keeps each entry of the file that this version does not read, so a newer
/// version does not measure its engines again.
#[test]
fn a_new_speed_keeps_the_entries_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(SPEEDS), r#"{"kokoro":0.4,"matcha":0.1}"#).unwrap();
    store_speed(dir.path(), Engine::Pocket, 0.5);
    let held: BTreeMap<String, serde_json::Value> =
        serde_json::from_slice(&fs::read(dir.path().join(SPEEDS)).unwrap()).unwrap();
    assert_eq!(
        held,
        BTreeMap::from([
            ("kokoro".to_owned(), serde_json::json!(0.4)),
            ("matcha".to_owned(), serde_json::json!(0.1)),
            ("pocket".to_owned(), serde_json::json!(0.5)),
        ])
    );
    assert_eq!(
        speeds(dir.path()),
        BTreeMap::from([(Engine::Kokoro, 0.4), (Engine::Pocket, 0.5)])
    );
}

/// A byte order mark of UTF-8 in front of the file is not part of it, as in the other
/// files of the app (`ryn_host::kept_json`). A new measure keeps the entries of the file.
#[test]
fn a_speeds_file_with_a_byte_order_mark_reads() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(SPEEDS), b"\xef\xbb\xbf{\"kokoro\":0.4}").unwrap();
    assert_eq!(speeds(dir.path()), BTreeMap::from([(Engine::Kokoro, 0.4)]));
    store_speed(dir.path(), Engine::Pocket, 0.5);
    assert_eq!(
        speeds(dir.path()),
        BTreeMap::from([(Engine::Kokoro, 0.4), (Engine::Pocket, 0.5)])
    );
}
