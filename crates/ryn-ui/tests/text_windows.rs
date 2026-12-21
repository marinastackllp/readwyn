//! The text system of Windows (DirectWrite, `vendor/gpui/src/platform/windows/direct_write.rs`)
//! with the fonts of the app and the fonts of the system: the rules of
//! `vendor/gpui/READWYN.md`, "The fallbacks of a family", that only a real text system shows.
//! The binary of `ryn-ui` has the manifest that a program of GPUI needs on Windows
//! (`crates/ryn-ui/build.rs`); a test of GPUI itself does not start there.
//!
//! The tests run on Windows only: the other systems have their own tests in GPUI.
#![cfg(windows)]

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    Application, Font, FontFallbacks, FontFeatures, FontId, FontStyle, FontWeight, SharedString,
    TextRun, WindowTextSystem, px,
};

/// The faces of the test: "Literata Display" has one upright face and no italic face, as
/// the headlines of year in review (`crates/ryn-ui/src/stats/story.rs`, `LineLook::Emphasis`).
const LITERATA_DISPLAY: &[u8] = include_bytes!("../assets/fonts/LiterataDisplay-Medium.ttf");
const GEIST: &[u8] = include_bytes!("../assets/fonts/Geist-Regular.ttf");
const GEIST_ITALIC: &[u8] = include_bytes!("../assets/fonts/Geist-Italic.ttf");

/// A Latin word, the corner brackets and the letters of Japanese, and Hangul.
const TEXT: &str = "Kindle「日本語」한국";

/// The font of each character of `TEXT` in a text of `family` in `style`: the font id of
/// the glyph of the character.
type Fonts = Vec<(char, FontId)>;

fn fonts_of(text_system: &WindowTextSystem, family: &str, style: FontStyle) -> Fonts {
    let font = Font {
        family: SharedString::from(family.to_owned()),
        features: FontFeatures::default(),
        fallbacks: None,
        weight: FontWeight::MEDIUM,
        style,
    };
    let run = TextRun {
        len: TEXT.len(),
        font,
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = text_system.shape_line(TEXT.into(), px(24.), &[run], None);
    TEXT.char_indices()
        .map(|(index, c)| {
            let font_id = line
                .runs
                .iter()
                .find_map(|run| {
                    run.glyphs
                        .iter()
                        .any(|glyph| glyph.index == index)
                        .then_some(run.font_id)
                })
                .unwrap_or_else(|| panic!("no glyph for {c:?} in {family}"));
            (c, font_id)
        })
        .collect()
}

/// The fonts of `TEXT` in each family of `families`, upright and italic.
fn fonts_in(families: &[&str]) -> Vec<(String, Fonts, Fonts)> {
    let results = Rc::new(RefCell::new(Vec::new()));
    let out = results.clone();
    let families: Vec<String> = families.iter().map(|f| (*f).to_owned()).collect();
    Application::new().run(move |cx| {
        cx.text_system()
            .add_fonts(vec![
                Cow::Borrowed(LITERATA_DISPLAY),
                Cow::Borrowed(GEIST),
                Cow::Borrowed(GEIST_ITALIC),
            ])
            .expect("the faces load");
        // The fallbacks of the app in Japanese on Windows (`ryn_ui::languages::fonts`):
        // the fonts of the system of each script.
        let fallbacks =
            FontFallbacks::from_fonts(vec!["Yu Gothic UI".into(), "Malgun Gothic".into()]);
        cx.text_system().set_family_fallbacks(
            families
                .iter()
                .map(|family| (SharedString::from(family.clone()), fallbacks.clone())),
            &[],
            "ja",
        );
        // The test job of Windows has no desktop, so the lines take a text system of
        // their own, not the one of a window.
        let text_system = WindowTextSystem::new(cx.text_system().clone());
        for family in &families {
            let upright = fonts_of(&text_system, family, FontStyle::Normal);
            let italic = fonts_of(&text_system, family, FontStyle::Italic);
            out.borrow_mut().push((family.clone(), upright, italic));
        }
        cx.quit();
    });
    results.take()
}

fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic()
}

/// Japanese, Chinese, and Korean have no italic, and their fonts have no italic face. A
/// letter of these scripts (and their marks) in an italic text draws upright, in the face
/// of an upright text, as on Linux. Before 2026-12-16, DirectWrite slanted the face of the
/// fallback (`DWRITE_FONT_SIMULATIONS_OBLIQUE`), and the corner bracket "「" of the quote
/// card of year in review read as "/" (fault W17). A Latin word keeps its italic: the
/// italic face of its family (Geist), or the slant of a family without an italic face
/// (Literata Display).
#[test]
fn a_fallback_without_an_italic_face_draws_upright_in_an_italic_text() {
    for (family, upright, italic) in fonts_in(&["Geist", "Literata Display"]) {
        for ((c, upright), (_, italic)) in upright.iter().zip(&italic) {
            if is_latin(*c) {
                assert_ne!(
                    upright, italic,
                    "{c:?} in {family}: the italic text takes the face of the upright text"
                );
            } else {
                assert_eq!(
                    upright, italic,
                    "{c:?} in {family}: the italic text takes another face than the upright \
                     text (a slanted face of the fallback)"
                );
            }
        }
    }
}

/// The font of each character of `text` (a glyph of its own, else `None`) and the advance of
/// its glyph, in a text of `font` at 24 px.
fn shape(
    text_system: &WindowTextSystem,
    text: &str,
    font: Font,
) -> Vec<(char, Option<FontId>, f32)> {
    let run = TextRun {
        len: text.len(),
        font,
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = text_system.shape_line(text.to_owned().into(), px(24.), &[run], None);
    let mut glyphs: Vec<(usize, FontId, f32)> = line
        .runs
        .iter()
        .flat_map(|run| {
            run.glyphs
                .iter()
                .map(|glyph| (glyph.index, run.font_id, f32::from(glyph.position.x)))
        })
        .collect();
    glyphs.sort_by(|a, b| a.2.total_cmp(&b.2));
    let width = f32::from(line.width);
    text.char_indices()
        .map(|(index, c)| {
            let at = glyphs.iter().position(|g| g.0 == index);
            let font = at.map(|at| glyphs[at].1);
            let advance = at.map_or(0., |at| {
                glyphs.get(at + 1).map_or(width, |next| next.2) - glyphs[at].2
            });
            (c, font, advance)
        })
        .collect()
}

/// Each character of a text, the font of its glyph, and the advance of its glyph.
type Shaped = Vec<(char, Option<FontId>, f32)>;

/// The shaped `texts` in the font of the app (Geist), with the fallbacks of the app in each
/// of `locales` on Windows (`ryn_ui::languages::fonts`): the font of the system of the
/// language first. The last text of each locale is [`ELLIPSIS_OF_THE_LANGUAGE`] in the font
/// of the language.
fn shaped_in(locales: &'static [&'static str], texts: &'static [&'static str]) -> Vec<Vec<Shaped>> {
    let results = Rc::new(RefCell::new(Vec::new()));
    let out = results.clone();
    Application::new().run(move |cx| {
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(GEIST)])
            .expect("the faces load");
        let text_system = WindowTextSystem::new(cx.text_system().clone());
        let font = Font {
            family: "Geist".into(),
            features: FontFeatures::default(),
            fallbacks: None,
            weight: FontWeight::NORMAL,
            style: FontStyle::Normal,
        };
        for locale in locales {
            let first = match *locale {
                "zh-CN" => "Microsoft YaHei UI",
                "zh-TW" => "Microsoft JhengHei UI",
                _ => "Yu Gothic UI",
            };
            let mut families = vec![first.to_owned()];
            for family in [
                "Yu Gothic UI",
                "Microsoft YaHei UI",
                "Microsoft JhengHei UI",
            ] {
                if family != first {
                    families.push(family.to_owned());
                }
            }
            families.push("Malgun Gothic".to_owned());
            cx.text_system().set_family_fallbacks(
                [("Geist".into(), FontFallbacks::from_fonts(families.clone()))],
                &families,
                locale,
            );
            let mut shaped: Vec<Shaped> = texts
                .iter()
                .map(|text| shape(&text_system, text, font.clone()))
                .collect();
            // Last, the ellipsis in the font of the language itself.
            let language = Font {
                family: first.into(),
                ..font.clone()
            };
            shaped.push(shape(&text_system, ELLIPSIS_OF_THE_LANGUAGE, language));
            out.borrow_mut().push(shaped);
        }
        cx.quit();
    });
    results.take()
}

/// The quotation marks of the Linux test of GPUI
/// (`readwyn_the_quotation_marks_of_chinese_take_the_font_of_the_language`), and whether
/// each mark takes the font of the language in Japanese and Chinese.
const QUOTES: &str = "在“ab”中 x“cd”y “ef”在 it’s ‘g’书 《“h”》";
const QUOTES_OF_THE_LANGUAGE: [bool; 11] = [
    true, true, false, false, true, true, false, true, true, true, true,
];
/// The dash of the language ("——") and a single dash.
const DASHES: &str = "在——《书》a—c";
/// The ellipsis of Chinese after a Latin word, after a Han character, and alone; a comma
/// and a full stop after a Latin word.
const ELLIPSES: &str = "iMac\u{22EF} 置\u{22EF} \u{22EF} Kindle，43%。";
/// The ellipsis in a text of the font of the language: the face that draws it there.
const ELLIPSIS_OF_THE_LANGUAGE: &str = "置\u{22EF}";
/// Quotation marks between Han characters: each fills the cell of a Han character.
const CELLS: &str = "在“详”‘书’中";

/// Japanese and Chinese draw their dash ("——"), their ellipsis ("⋯"), and a quotation mark
/// next to their letters ("在“详细信息”中") in the font of the language, as on Linux
/// (`vendor/gpui/READWYN.md`, "The fallbacks of a family"), and such a quotation mark fills
/// the cell of a Han character. Geist has a Latin em dash and Latin quotation marks,
/// narrower than the cell of a Han character: before 2026-12-16 the Windows captures drew
/// "——" as two dashes with a gap and "“" and "”" touching the Han characters beside them
/// (fault W22). English keeps the marks of Geist.
#[test]
fn the_marks_of_japanese_and_chinese_take_the_font_of_the_language() {
    let locales: &[&str] = &["zh-CN", "zh-TW", "ja", "en"];
    for (locale, shaped) in locales
        .iter()
        .zip(shaped_in(locales, &[QUOTES, DASHES, ELLIPSES, CELLS]))
    {
        let locale = *locale;
        let of_the_language = locale != "en";
        let han = shaped[0][0].1;
        let geist = shaped[0][2].1;
        assert_ne!(han, geist, "{locale}: 在 and a");
        let font = |takes: bool| if takes { han } else { geist };
        let quotes: Vec<(char, Option<FontId>)> = shaped[0]
            .iter()
            .filter(|(c, ..)| matches!(c, '‘' | '’' | '“' | '”'))
            .map(|&(c, font, _)| (c, font))
            .collect();
        let expected: Vec<(char, Option<FontId>)> = quotes
            .iter()
            .zip(QUOTES_OF_THE_LANGUAGE)
            .map(|(&(c, _), takes)| (c, font(takes && of_the_language)))
            .collect();
        assert_eq!(quotes, expected, "{locale}: {QUOTES} {:?}", shaped[0]);
        let dashes: Vec<Option<FontId>> = shaped[1]
            .iter()
            .filter(|(c, ..)| *c == '—')
            .map(|d| d.1)
            .collect();
        assert_eq!(
            dashes,
            [font(of_the_language), font(of_the_language), geist],
            "{locale}: {DASHES} {:?}",
            shaped[1]
        );
        // "⋯" draws in the face that draws it in a text of the font of the language (the
        // Chinese fonts of Windows lack it and take a font of their own fallbacks), after a
        // Latin word as after a Han character. "，" and "。" after a Latin word take the font
        // of the language.
        if of_the_language {
            let ellipsis = shaped[4][1].1;
            let marks: Vec<(char, Option<FontId>)> = shaped[2]
                .iter()
                .filter(|(c, ..)| matches!(c, '\u{22EF}' | '，' | '。'))
                .map(|&(c, font, _)| (c, font))
                .collect();
            let expected: Vec<(char, Option<FontId>)> = marks
                .iter()
                .map(|&(c, _)| (c, if c == '\u{22EF}' { ellipsis } else { han }))
                .collect();
            assert_eq!(marks, expected, "{locale}: {ELLIPSES} {:?}", shaped[2]);
        }
        // The fonts of Windows draw "“" and "”" about 0.4 em wide; in the cell of a Han
        // character, the text is 8 em wide, as on Linux. Geist keeps its narrow marks.
        let width: f32 = shaped[3].iter().map(|&(_, _, advance)| advance).sum();
        if of_the_language {
            assert!(
                (width - 8. * 24.).abs() < 0.5,
                "{locale}: {CELLS} is {width} px wide: {:?}",
                shaped[3]
            );
        } else {
            assert!(
                width < 4. * 24. + 4. * 12.,
                "{locale}: {CELLS} is {width} px wide"
            );
        }
    }
}
