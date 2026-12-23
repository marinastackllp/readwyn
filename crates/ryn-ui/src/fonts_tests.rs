use super::*;
use crate::theme::HAIR_SPACE_EM as HAIR_SPACE_UNITS_EM;

#[test]
fn every_face_that_the_theme_names_is_bundled() {
    for dark in [false, true] {
        let text = crate::theme::Theme::of(dark, ryn_api::Accent::Cobalt).text;
        for style in [
            text.display,
            text.body,
            text.label,
            text.number,
            text.reader,
            crate::theme::ty::BOOK_TITLE,
        ] {
            assert!(
                FAMILIES.contains(&style.family),
                "{} is not bundled",
                style.family
            );
        }
        assert!(
            FAMILIES.contains(&text.oblique),
            "{} is not bundled",
            text.oblique
        );
    }
    assert_eq!(FONTS.len(), 26);
    assert_eq!(NAMES.len(), FONTS.len());
}

#[test]
fn every_font_of_the_panel_has_its_family_bundled_or_is_a_system_font() {
    for family in [ReaderFont::Atkinson, ReaderFont::Lexend].map(ReaderFont::family) {
        assert!(FAMILIES.contains(&family), "{family} is not bundled");
    }
}

#[test]
fn every_family_of_the_app_is_reserved() {
    for family in FAMILIES {
        assert!(
            ryn_api::RESERVED_FONT_FAMILIES.contains(&family),
            "{family}"
        );
    }
    for font in ReaderFont::ALL {
        let family = font.family();
        assert!(
            ryn_api::RESERVED_FONT_FAMILIES.contains(&family),
            "{family}"
        );
    }
}

fn advances(font: &[u8]) -> (Vec<u16>, u16) {
    let be16 = |at: usize| ryn_parse::bytes::be_u16(font, at).unwrap();
    let be32 = |at: usize| ryn_parse::bytes::be_u32(font, at).unwrap() as usize;
    let table = |tag: &[u8; 4]| {
        (0..be16(4) as usize)
            .map(|i| 12 + 16 * i)
            .find(|&at| &font[at..at + 4] == tag)
            .map(|at| be32(at + 8))
            .unwrap()
    };
    let metrics = be16(table(b"hhea") + 34) as usize;
    let hmtx = table(b"hmtx");
    let upm = be16(table(b"head") + 18);
    ((0..metrics).map(|i| be16(hmtx + 4 * i)).collect(), upm)
}

/// The headlines and the big numbers of year in review are set in faces with the
/// letter spacing of the design in their advances: GPUI has no letter spacing
/// (`tools/make-fonts`, `TRACKING`).
#[test]
fn the_display_faces_carry_the_letter_spacing_of_the_design() {
    use crate::theme::{HEADLINE_FACE, NUMBER_FACE};
    assert!(FAMILIES.contains(&HEADLINE_FACE) && FAMILIES.contains(&NUMBER_FACE));
    assert!(data("LiterataDisplay-Medium").is_some());
    let (plain, upm) = advances(data("Geist-SemiBold").unwrap());
    let (tight, _) = advances(data("GeistDisplay-SemiBold").unwrap());
    assert_eq!(plain.len(), tight.len());
    let delta = (0.04 * f32::from(upm)).round() as u16;
    let hair = (HAIR_SPACE_UNITS_EM * f32::from(upm)).round() as u16;
    for (a, b) in plain.iter().zip(&tight) {
        if *a == 0 || *a == hair {
            assert_eq!(a, b);
        } else {
            assert_eq!(*b, a - delta);
        }
    }
}

/// The emphasis lines of year in review are in an italic face of Literata Display, not a
/// slant of its upright face by the system: Windows slanted the upright face, and Linux
/// drew it upright (`ryn_text::writes_italics`).
#[test]
fn the_headline_face_has_an_italic_of_its_own() {
    let font = data("LiterataDisplay-MediumItalic").expect("the italic is bundled");
    let be16 = |at: usize| ryn_parse::bytes::be_u16(font, at).unwrap();
    let be32 = |at: usize| ryn_parse::bytes::be_u32(font, at).unwrap() as usize;
    let head = (0..be16(4) as usize)
        .map(|i| 12 + 16 * i)
        .find(|&at| &font[at..at + 4] == b"head")
        .map(|at| be32(at + 8))
        .unwrap();
    // macStyle: bit 1 is italic.
    assert_ne!(be16(head + 44) & 0b10, 0, "the face is italic");
    let (upright, _) = advances(data("LiterataDisplay-Medium").unwrap());
    let (italic, _) = advances(font);
    assert_ne!(upright, italic, "the italic has its own letters");
}

/// The titles of the screens (`.h1`) have the letter spacing of -0.02 em of `quire.css`
/// in the advances of "Geist Title" (`tools/make-fonts`, `TRACKING`).
#[test]
fn the_title_face_carries_the_letter_spacing_of_h1() {
    use crate::theme::{TITLE_FACE, ty};
    assert!(FAMILIES.contains(&TITLE_FACE));
    assert_eq!(ty::H1.family, TITLE_FACE);
    is_tighter("GeistTitle-SemiBold", "Geist-SemiBold", 0.02);
}

/// The sentences of the introduction (`.say`) have their letter spacing of -0.01 em in the
/// advances of "Geist Sentence".
#[test]
fn the_sentence_face_carries_the_letter_spacing_of_the_introduction() {
    assert!(FAMILIES.contains(&crate::theme::SENTENCE_FACE));
    is_tighter("GeistSentence-Medium", "Geist-Medium", 0.01);
}

/// Each advance of the face `tight` is `em` less than in the face `plain`, not the hair
/// space.
fn is_tighter(tight: &str, plain: &str, em: f32) {
    let (plain, upm) = advances(data(plain).unwrap());
    let (tight, _) = advances(data(tight).unwrap());
    assert_eq!(plain.len(), tight.len());
    let delta = (em * f32::from(upm)).round() as u16;
    let hair = (HAIR_SPACE_UNITS_EM * f32::from(upm)).round() as u16;
    for (a, b) in plain.iter().zip(&tight) {
        if *a == 0 || *a == hair {
            assert_eq!(a, b);
        } else {
            assert_eq!(*b, a - delta);
        }
    }
}
