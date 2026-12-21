//! A hostile file (`docs/security.md`, "The offline dictionary"): a file of more entries,
//! synsets, or senses than its bounds fails the build and leaves no index.

use super::*;

use crate::wordnet::test_files::nouns;

/// A file of `count` nouns.
fn file(count: usize) -> String {
    let words: Vec<(String, String)> = (0..count)
        .map(|i| (format!("w{i}"), format!("the word {i}")))
        .collect();
    let words: Vec<(&str, &str)> = words
        .iter()
        .map(|(w, d)| (w.as_str(), d.as_str()))
        .collect();
    nouns(&words)
}

fn fine(_: &Path) -> io::Result<()> {
    Ok(())
}

/// The result of a build of `data` with `bounds` in a new folder, and the names in the
/// folder after it.
fn built(data: &str, bounds: Bounds) -> (Result<u64, String>, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wordnet.db");
    let result = build_within(&mut data.as_bytes(), &path, fine, bounds);
    let left = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    (result, left)
}

#[test]
fn sec_a_file_over_each_bound_of_its_counts_is_refused_without_an_index() {
    let data = file(50);
    let wide = Bounds {
        entries: 50,
        synsets: 50,
        rows: 50,
    };
    let (result, left) = built(&data, wide);
    assert_eq!(result, Ok(50));
    assert_eq!(left, ["wordnet.db"]);
    for bounds in [
        Bounds {
            entries: 49,
            ..wide
        },
        Bounds {
            synsets: 49,
            ..wide
        },
        Bounds { rows: 49, ..wide },
    ] {
        let (result, left) = built(&data, bounds);
        assert_eq!(result, Err(text!("dict-wordnet-too-many").to_owned()));
        assert!(left.is_empty(), "{left:?}");
    }
}

/// The 2026 edition (136,018 entries, 107,535 synsets, 185,181 senses, 4,473 forms, and
/// 73,518 `derivation` links) is far inside the bounds.
#[test]
fn the_real_file_is_far_inside_the_bounds_of_its_counts() {
    const { assert!(ENTRIES > 5 * 136_018) };
    const { assert!(SYNSETS > 5 * 107_535) };
    const { assert!(ROWS > 5 * (185_181 + 4_473 + 73_518)) };
}
