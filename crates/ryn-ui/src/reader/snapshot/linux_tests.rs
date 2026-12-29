use super::*;
use crate::languages::fonts_tests::FONTS_OF_THE_PROCESS;
use ryn_api::{LanguageSetting, Script, ScriptFont, ScriptFontUse};
use ryn_view::languages::LanguagesState;
use swash::scale::StrikeWith;

fn is_bundled(face: &Face) -> bool {
    let fonts = FONTS.lock();
    let db = fonts.system.db();
    let id = db
        .query(&fontdb::Query {
            families: &[Family::Name(&face.family)],
            weight: face.weight,
            stretch: face.stretch,
            style: face.style,
        })
        .unwrap();
    matches!(db.face(id).unwrap().source, fontdb::Source::Binary(_))
}

#[test]
fn the_bundled_families_have_only_the_bundled_faces() {
    let mut db = fontdb::Database::new();
    db.load_font_data(crate::fonts::FONTS[0].to_vec());
    assert_eq!(db.len(), 1, "the system has a copy of a bundled face");
    let fonts = Fonts::new(db);
    let bundled: Vec<_> = fonts
        .system
        .db()
        .faces()
        .filter(|face| {
            face.families
                .iter()
                .any(|(family, _)| crate::fonts::FAMILIES.contains(&family.as_str()))
        })
        .collect();
    assert_eq!(bundled.len(), crate::fonts::FONTS.len());
    for face in bundled {
        assert!(
            matches!(face.source, fontdb::Source::Binary(_)),
            "{} is a system face",
            face.post_script_name
        );
    }
}

#[test]
fn a_bundled_family_draws_in_its_bundled_face() {
    for (family, bold, italic) in [
        ("Literata", false, false),
        ("Literata", true, false),
        ("Literata", false, true),
        ("Geist", false, false),
    ] {
        let font = FragmentFont {
            bold,
            italic,
            ..FragmentFont::default()
        };
        let face = FONTS.lock().resolve(family, font, 16.0).unwrap();
        assert_eq!(face.family, family);
        assert_eq!(
            face.weight,
            if bold { Weight::BOLD } else { Weight::NORMAL }
        );
        assert_eq!(
            face.style,
            if italic { Style::Italic } else { Style::Normal }
        );
        assert!(is_bundled(&face), "{family} {bold} {italic}");
    }
}

#[test]
fn a_medium_run_draws_in_the_bundled_medium_face() {
    let font = FragmentFont {
        medium: true,
        ..FragmentFont::default()
    };
    let face = FONTS.lock().resolve("Literata", font, 16.0).unwrap();
    assert_eq!(face.family, "Literata");
    assert_eq!(face.weight, Weight::MEDIUM);
    assert!(is_bundled(&face));
}

#[test]
fn a_missing_family_falls_back_as_gpui_falls_back() {
    let fonts = FONTS.lock();
    let has = |name: &str| {
        fonts
            .system
            .db()
            .faces()
            .any(|face| face.families.iter().any(|(family, _)| family == name))
    };
    let fallback = GPUI_FALLBACKS
        .into_iter()
        .chain([LAST_RESORT])
        .find(|name| has(name))
        .unwrap();
    let regular = fonts
        .resolve(fallback, FragmentFont::default(), 16.0)
        .unwrap();
    let bold = FragmentFont {
        bold: true,
        ..FragmentFont::default()
    };
    let face = fonts.resolve("No Such Family", bold, 16.0).unwrap();
    assert_eq!(
        (face.family, face.weight, face.style),
        (regular.family, regular.weight, regular.style)
    );
}

#[test]
fn a_colour_glyph_keeps_its_own_colours() {
    let painted = |source: Source, pixel: [u8; 4], ink: Hsla| {
        let mut glyph = SwashImage::new();
        glyph.source = source;
        glyph.content = SwashContent::Color;
        (glyph.placement.width, glyph.placement.height) = (1, 1);
        glyph.data = pixel.to_vec();
        let mut paper = vec![255u8; 4];
        blend(&mut paper, 1, 1, &glyph, 0, 0, ink);
        paper
    };
    let bitmap = Source::ColorBitmap(StrikeWith::BestFit);
    let outline = Source::ColorOutline(0);
    let ink = gpui::black();
    for source in [bitmap, outline] {
        let red = painted(source, [255, 0, 0, 255], ink);
        assert_eq!(red, [255, 0, 0, 255], "{source:?}");
        let pale = painted(source, [255, 0, 0, 255], ink.opacity(0.4));
        assert_eq!(pale, [255, 153, 153, 255], "{source:?}");
    }
    let soft_edge = [204, 204, 255, 255];
    assert_eq!(painted(bitmap, [0, 0, 255, 51], ink), soft_edge);
    assert_eq!(painted(outline, [0, 0, 51, 51], ink), soft_edge);
}

const JAPANESE: &str = "Readwyn Pages Japanese";
const KOREAN: &str = "Readwyn Pages Korean";

fn pages_face(script: usize) -> Vec<u8> {
    let mut data = crate::fonts::SCRIPT_NAMES[script].to_vec();
    let utf16 =
        |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_be_bytes).collect() };
    for (old, new) in [
        (b"Names".to_vec(), b"Pages".to_vec()),
        (utf16("Names"), utf16("Pages")),
    ] {
        for at in 0..data.len() - old.len() {
            if data[at..].starts_with(&old) {
                data[at..at + new.len()].copy_from_slice(&new);
            }
        }
    }
    data
}

struct Downloads;

impl ryn_api::PartialBackend for Downloads {
    fn script_font_faces(&self, _: Script) -> ryn_api::ApiResult<Vec<Vec<u8>>> {
        Ok(vec![pages_face(4)])
    }
}

fn apply(state: &LanguagesState, cx: &mut gpui::TestAppContext) {
    cx.update(|cx| crate::languages::fonts::apply(state, Arc::new(Downloads), cx));
    cx.run_until_parked();
}

fn families_of_glyphs(fonts: &mut Fonts, text: &str, font: FragmentFont) -> Vec<String> {
    fonts.update();
    let face = fonts.resolve("Literata", font, 16.0).unwrap();
    let line = fonts.line(text, &face);
    line.glyphs
        .iter()
        .map(|glyph| match glyph.glyph_id {
            0 => "no glyph".to_owned(),
            _ => fonts.system.db().face(glyph.font_id).unwrap().families[0]
                .0
                .clone(),
        })
        .collect()
}

fn styles() -> [FragmentFont; 3] {
    let regular = FragmentFont::default();
    [
        regular,
        FragmentFont {
            bold: true,
            ..regular
        },
        FragmentFont {
            italic: true,
            ..regular
        },
    ]
}

/// Korean: a process loads the font of a script once, and another test loads the Japanese one.
#[gpui::test]
fn the_painter_draws_with_a_font_that_the_reader_downloads(cx: &mut gpui::TestAppContext) {
    let _alone = FONTS_OF_THE_PROCESS.lock();
    let mut fonts = Fonts::new(fontdb::Database::new());
    families_of_glyphs(&mut fonts, "한국어", FragmentFont::default());
    let mut state = LanguagesState::default();
    let counter = state.load();
    let korean = ScriptFont {
        script: Script::Korean,
        size: 0,
        ready: true,
        download: ryn_api::DictionaryState::NotDownloaded,
        used: Some(ScriptFontUse::Readwyn),
        families: vec![KOREAN.to_owned()],
        serif_families: Vec::new(),
    };
    state.apply_load(counter, (LanguageSetting::default(), vec![korean]));
    apply(&state, cx);
    for font in styles() {
        let families = families_of_glyphs(&mut fonts, "한국어", font);
        assert_eq!(families, [KOREAN; 3], "{font:?}");
    }
}

#[gpui::test]
fn each_style_takes_the_letters_of_a_language_from_the_font_of_the_screen(
    cx: &mut gpui::TestAppContext,
) {
    let _alone = FONTS_OF_THE_PROCESS.lock();
    let mut db = fontdb::Database::new();
    db.load_font_data(crate::fonts::SCRIPT_NAMES[1].to_vec());
    db.load_font_data(pages_face(1));
    let mut fonts = Fonts::new(db);
    for font in styles() {
        let families = families_of_glyphs(&mut fonts, "日本語", font);
        assert_eq!(families, ["Readwyn Names Japanese"; 3], "{font:?}");
    }
    let mut state = LanguagesState::default();
    state.set_system_fonts(vec![(Script::Japanese, Some(JAPANESE.to_owned()))]);
    apply(&state, cx);
    for font in styles() {
        let families = families_of_glyphs(&mut fonts, "日本語", font);
        assert_eq!(families, [JAPANESE; 3], "{font:?}");
    }
}
