//! The small font of each script (`assets/fonts/script-names/`) has each character of its
//! script that draws before a font of the script is on the computer: the names of the
//! languages and the offers of every folder of `locales/` (`ryn_text::chars_before_font`).
//! A translation that adds a letter fails this test until `ryn-make-fonts scripts names`
//! runs again (`docs/ui/design-assets.md`, "The fonts of the scripts").

use ryn_api::Script;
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
            "the small font of {script:?} has no glyph for {missing:?}: run `ryn-make-fonts scripts names` (docs/ui/design-assets.md)"
        );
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
    // With the offers of the 12 translations, the five small fonts were 63,504 bytes on
    // 2026-11-24 (`docs/ui/design-assets.md`, "The small fonts of the names"). A much larger
    // font means that a text that is not a name or an offer entered the small fonts.
    let total: usize = Script::ALL.into_iter().map(|s| small_font(s).len()).sum();
    assert!(total < 80_000, "the small fonts are {total} bytes");
}
