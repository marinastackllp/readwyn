use super::*;

/// A text of `count` words that do not repeat in runs: each word comes from the
/// index of a simple generator.
pub(crate) fn prose(seed: u64, count: usize) -> String {
    const WORDS: [&str; 24] = [
        "river", "lamp", "stone", "quiet", "window", "harbour", "letter", "winter", "garden",
        "violin", "orchard", "silver", "candle", "meadow", "anchor", "thread", "mirror", "lantern",
        "valley", "feather", "copper", "willow", "ember", "compass",
    ];
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            WORDS[(state >> 33) as usize % WORDS.len()]
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn a_new_preface_and_new_back_matter_keep_the_fingerprint() {
    let body = prose(7, 60_000);
    let preface = prose(99, 1_500);
    let notes = prose(123, 1_200);
    let print = fingerprint(&body).unwrap();
    assert_eq!(print.len(), 64);
    let same = |other: &str| {
        let other = keys(&fingerprint(other).unwrap());
        keys(&print).iter().any(|k| other.contains(k))
    };
    assert!(same(&format!("{preface} {body}")));
    assert!(same(&format!("{body} {notes}")));
    assert!(same(&format!("{preface} {body} {notes}")));
    assert_eq!(
        fingerprint(&format!("Copyright © 2019. “{body}”")).as_deref(),
        Some(print.as_str()),
        "case, punctuation, and quotes do not count"
    );
}

#[test]
fn another_text_or_a_short_text_has_another_fingerprint() {
    let a = keys(&fingerprint(&prose(7, 60_000)).unwrap());
    let b = keys(&fingerprint(&prose(8, 60_000)).unwrap());
    assert!(a.iter().all(|k| !b.contains(k)));
    assert_eq!(fingerprint(&prose(7, 999)), None);
}

/// A stored fingerprint stays valid: the hash of a run is the 64-bit FNV-1a of its words
/// joined by one space.
#[test]
fn the_hash_of_a_run_is_the_fnv1a_of_its_words_joined_by_one_space() {
    assert_eq!(run_hash(&["a", "b"]), 0xe63f_9919_0483_3892);
    assert_eq!(run_hash(&["foobar"]), 0x8594_4171_f739_67e8);
}
