use super::*;

#[test]
fn the_first_family_with_the_letters_wins() {
    let candidates = &["Missing Sans", "Has It", "Also Has It"];
    assert_eq!(
        first_font(candidates, |family| family.contains("Has")),
        Some("Has It")
    );
    assert_eq!(first_font(candidates, |_| false), None);
}

#[test]
fn each_script_has_families_and_a_sample_of_its_own_letters() {
    for script in Script::ALL {
        assert!(!candidates(script).is_empty(), "{script:?}");
        let sample = sample(script);
        assert!(sample.chars().all(|c| !c.is_ascii()), "{script:?}");
    }
    // A Japanese sample has kana: a Chinese font can have the ideographs only.
    assert!(sample(Script::Japanese).contains('あ'));
}

#[test]
fn a_family_of_one_language_is_not_a_family_of_another() {
    // The forms of a language: a family never serves two of the Han scripts.
    let han = [
        Script::Japanese,
        Script::SimplifiedChinese,
        Script::TraditionalChinese,
        Script::Korean,
    ];
    for a in han {
        for b in han {
            if a != b {
                for family in candidates(a) {
                    assert!(!candidates(b).contains(family), "{family}: {a:?} and {b:?}");
                }
            }
        }
    }
}

#[test]
fn a_family_that_the_system_does_not_have_has_no_letters() {
    let fonts = platform::Fonts::load();
    assert!(!fonts.has_letters("No Such Family Of Readwyn", "தமிழ்"));
}
