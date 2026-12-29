use std::collections::HashSet;

use ryn_api::fault::Fault;
use ryn_api::{DictionaryState, LanguageSetting, Script, ScriptFont};
use ryn_text::text;
use ryn_view::languages::LanguagesState;
use skrifa::raw::TableProvider;
use skrifa::{FontRef, MetadataProvider};

fn small_font(script: Script) -> &'static [u8] {
    match script {
        Script::Tamil => include_bytes!("../../assets/fonts/script-names/tamil.ttf"),
        Script::Japanese => include_bytes!("../../assets/fonts/script-names/japanese.ttf"),
        Script::SimplifiedChinese => {
            include_bytes!("../../assets/fonts/script-names/simplified-chinese.ttf")
        }
        Script::TraditionalChinese => {
            include_bytes!("../../assets/fonts/script-names/traditional-chinese.ttf")
        }
        Script::Korean => include_bytes!("../../assets/fonts/script-names/korean.ttf"),
    }
}

#[test]
fn the_small_font_of_each_script_has_each_character_of_its_names_and_offers() {
    for script in Script::ALL {
        let font = FontRef::new(small_font(script)).expect("a font");
        let charmap = font.charmap();
        let chars = ryn_text::chars_before_font(script);
        assert!(!chars.is_empty(), "{script:?} has no name in locales/en/");
        let missing: String = chars
            .into_iter()
            .filter(|c| charmap.map(*c).is_none())
            .collect();
        assert!(
            missing.is_empty(),
            "the small font of {script:?} has no glyph for {missing:?}: run `ryn-make-fonts scripts names`"
        );
    }
}

fn failed_offer(script: Script, reason: &str) -> String {
    let mut languages = LanguagesState::default();
    let counter = languages.load();
    let setting = LanguageSetting {
        system: vec![script.language().to_owned()],
        ..LanguageSetting::default()
    };
    let font = ScriptFont {
        script,
        size: 9_400_000,
        ready: false,
        download: DictionaryState::Failed {
            message: reason.to_owned(),
        },
        used: None,
        families: Vec::new(),
        serif_families: Vec::new(),
    };
    languages.apply_load(counter, (setting, vec![font]));
    let offer = languages.offer("en", script.language()).expect("the offer");
    offer.text
}

#[test]
fn the_small_font_of_each_script_draws_the_reason_of_a_failed_download() {
    let clauses = [
        text!("core-download-unreachable").to_owned(),
        text!("core-download-busy").to_owned(),
        text!("core-download-server-answered").to_owned(),
        text!("core-download-not-written").to_owned(),
        text!("core-download-not-read").to_owned(),
        text!("core-download-not-kept").to_owned(),
        text!("core-download-lost").to_owned(),
        text!("core-download-too-large", what = "font"),
        text!("core-icon-stopped").to_owned(),
    ];
    let mut reasons = vec![
        text!("core-download-not-expected").to_owned(),
        text!("core-download-cannot-start").to_owned(),
        text!("core-script-font-gone").to_owned(),
    ];
    reasons.extend(
        clauses
            .iter()
            .map(|clause| text!("core-download-stopped", reason = clause.as_str())),
    );
    reasons.extend(Fault::ALL.map(Fault::message));
    for script in Script::ALL {
        let font = FontRef::new(small_font(script)).expect("a font");
        let charmap = font.charmap();
        let mut checked = HashSet::new();
        for reason in &reasons {
            let shown = failed_offer(script, reason);
            assert_ne!(&shown, reason, "the offer is in the language of {script:?}");
            let missing: String = shown
                .chars()
                .filter(|c| checked.insert(*c))
                .filter(|c| script.has_char(*c) && charmap.map(*c).is_none())
                .collect();
            assert!(
                missing.is_empty(),
                "the small font of {script:?} has no glyph for {missing:?} of {shown:?}: run \
                 `ryn-make-fonts scripts names`"
            );
        }
    }
}

#[test]
fn the_small_font_of_each_script_has_a_family_of_its_own() {
    for script in Script::ALL {
        let font = FontRef::new(small_font(script)).expect("a font");
        let name = font.name().expect("a name table");
        let families: Vec<String> = name
            .name_record()
            .iter()
            .filter(|r| matches!(r.name_id().to_u16(), 1 | 16))
            .filter_map(|r| r.string(name.string_data()).ok())
            .map(|s| s.chars().collect())
            .collect();
        assert!(!families.is_empty(), "{script:?}");
        for family in families {
            assert_eq!(family, script.names_family(), "{script:?}");
        }
    }
}

#[test]
fn the_small_fonts_stay_small() {
    // The fonts had 201,556 bytes with 12 translations. A much larger size means that a text that is
    // no name, offer, or reason of a failed download is in them.
    let total: usize = Script::ALL.into_iter().map(|s| small_font(s).len()).sum();
    assert!(total < 250_000, "the small fonts are {total} bytes");
}
