use super::*;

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
    let body = prose(7, 2_000);
    let preface = prose(99, 150);
    let notes = prose(123, 120);
    let print = fingerprint(&body).unwrap();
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
fn two_texts_are_the_same_if_three_of_four_samples_are_equal() {
    let print = |samples: [u64; 4]| samples.map(|sample| format!("{sample:016x}")).concat();
    let same = |one, other| {
        let other = keys(&print(other));
        keys(&print(one)).iter().any(|key| other.contains(key))
    };
    assert!(same([10, 20, 30, 40], [10, 20, 30, 40]));
    for other in [[5, 10, 20, 30], [10, 20, 30, 35], [10, 15, 30, 40]] {
        assert!(same([10, 20, 30, 40], other), "{other:?}");
    }
    for other in [[1, 2, 10, 20], [10, 11, 12, 40], [10, 12, 20, 25]] {
        assert!(!same([10, 20, 30, 40], other), "{other:?}");
    }
}

#[test]
fn another_text_or_a_short_text_has_another_fingerprint() {
    let a = keys(&fingerprint(&prose(7, 1_200)).unwrap());
    let b = keys(&fingerprint(&prose(8, 1_200)).unwrap());
    assert!(a.iter().all(|k| !b.contains(k)));
    assert_eq!(fingerprint(&prose(7, 999)), None);
}

#[test]
fn the_hash_of_a_run_is_the_fnv1a_of_its_words_joined_by_one_space() {
    assert_eq!(run_hash(&["a", "b"]), 0xe63f_9919_0483_3892);
    assert_eq!(run_hash(&["foobar"]), 0x8594_4171_f739_67e8);
}

fn gutenberg(name: &str, story: &str) -> String {
    let licence = prose(1, 2_900);
    format!(
        "This eBook is for the use of anyone.\n\
         *** START OF {name} PROJECT GUTENBERG EBOOK A TALE ***\n{story}\n\
         *** END OF {name} PROJECT GUTENBERG EBOOK A TALE ***\n{licence}"
    )
}

#[test]
fn the_licence_of_project_gutenberg_does_not_count() {
    for seed in 100..103 {
        let a = gutenberg("THE", &prose(seed, 1_000));
        let b = gutenberg("THE", &prose(seed + 1_000, 1_000));
        let a = keys(&fingerprint(&a).unwrap());
        let b = keys(&fingerprint(&b).unwrap());
        assert!(a.iter().all(|k| !b.contains(k)), "seed {seed}");
    }
    assert_eq!(fingerprint(&gutenberg("THE", &prose(7, 100))), None);
}

#[test]
fn a_story_with_and_without_the_licence_is_the_same_text() {
    let story = prose(7, 5_000);
    let plain = fingerprint(&story).unwrap();
    for name in ["THE", "THIS"] {
        let print = fingerprint(&gutenberg(name, &story)).unwrap();
        assert!(
            keys(&print).iter().any(|k| keys(&plain).contains(k)),
            "{name}"
        );
    }
}

#[test]
fn the_other_books_of_an_omnibus_count() {
    // More words than the licence of an edition can have.
    let other = prose(8, MOST_LICENCE_WORDS + 200);
    let first = gutenberg("THE", &prose(7, 1_000));
    let alone = keys(&fingerprint(&first).unwrap());
    for omnibus in [
        format!("{first}\n{other}"),
        format!("{other}\n{first}"),
        format!("{first}\n{}", gutenberg("THE", &other)),
    ] {
        let omnibus = keys(&fingerprint(&omnibus).unwrap());
        assert!(alone.iter().all(|k| !omnibus.contains(k)));
    }
}
