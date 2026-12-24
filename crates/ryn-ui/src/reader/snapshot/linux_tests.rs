use super::*;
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
    let fonts = FONTS.lock();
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
