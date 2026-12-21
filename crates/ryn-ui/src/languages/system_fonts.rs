//! The fonts of the system for the scripts that the faces of the UI do not have
//! (`docs/ui/components.md`, "The fonts of the scripts"). A font counts only if it has each letter
//! of a sample of the script and it draws the forms of the language: Japanese, Chinese,
//! and Korean share many characters, but each draws some of them in its own form. The
//! check cannot see a form, so the families of each script are a table of fonts whose
//! forms are the forms of that language.
//!
//! The check reads the fonts as GPUI reads them: Core Text on macOS, and the font database
//! of cosmic-text (`fontdb`) on Linux and Windows. It runs before the app has a window.

use ryn_api::Script;

/// A sample of each script: the name of the language, and for Japanese its kana. A font
/// without one of these letters does not count.
pub fn sample(script: Script) -> &'static str {
    // Not UI text: the letters that a font of the script must have.
    match script {
        Script::Tamil => "தமிழ்",
        Script::Japanese => "日本語あア",
        Script::SimplifiedChinese => "简体中文",
        Script::TraditionalChinese => "繁體中文",
        Script::Korean => "한국어",
    }
}

/// The families of each script on macOS, in the order of [`Script::ALL`].
// Not UI text: the names of font families.
const MAC: [&[&str]; 5] = [
    &["Tamil Sangam MN", "Tamil MN"],
    &["Hiragino Sans", "Hiragino Kaku Gothic ProN"],
    &["PingFang SC", "Heiti SC", "STHeiti"],
    &["PingFang TC", "Heiti TC"],
    &["Apple SD Gothic Neo", "AppleGothic"],
];

/// The families of each script on Windows.
// Not UI text: the names of font families.
const WINDOWS: [&[&str]; 5] = [
    &["Nirmala UI", "Latha"],
    &["Yu Gothic UI", "Meiryo UI", "Yu Gothic", "Meiryo"],
    &["Microsoft YaHei UI", "Microsoft YaHei", "SimSun"],
    &["Microsoft JhengHei UI", "Microsoft JhengHei", "PMingLiU"],
    &["Malgun Gothic", "Gulim"],
];

/// The families of each script on Linux: the fonts of the distributions.
// Not UI text: the names of font families.
const LINUX: [&[&str]; 5] = [
    &[
        "Noto Sans Tamil",
        "Noto Sans Tamil UI",
        "Lohit Tamil",
        "Lohit Tamil Classical",
        "Noto Serif Tamil",
    ],
    &[
        "Noto Sans CJK JP",
        "Noto Sans JP",
        "Source Han Sans JP",
        "IPAexGothic",
        "IPAGothic",
        "IPAPGothic",
        "TakaoPGothic",
        "VL PGothic",
        "Noto Serif CJK JP",
    ],
    &[
        "Noto Sans CJK SC",
        "Noto Sans SC",
        "Source Han Sans SC",
        "WenQuanYi Micro Hei",
        "WenQuanYi Zen Hei",
        "AR PL UMing CN",
        "Noto Serif CJK SC",
    ],
    &[
        "Noto Sans CJK TC",
        "Noto Sans TC",
        "Source Han Sans TC",
        "Noto Sans CJK HK",
        "AR PL UMing TW",
        "AR PL UKai TW",
        "Noto Serif CJK TC",
    ],
    &[
        "Noto Sans CJK KR",
        "Noto Sans KR",
        "Source Han Sans KR",
        "NanumGothic",
        "UnDotum",
        "Baekmuk Gulim",
        "Noto Serif CJK KR",
    ],
];

/// The families of the system that draw `script` in the forms of its language on this
/// system, the best first.
pub fn candidates(script: Script) -> &'static [&'static str] {
    let table = if cfg!(target_os = "macos") {
        &MAC
    } else if cfg!(windows) {
        &WINDOWS
    } else {
        &LINUX
    };
    let index = Script::ALL
        .iter()
        .position(|s| *s == script)
        .unwrap_or_default();
    table[index]
}

/// The first family of `candidates` that `has_letters` accepts: it exists on this system
/// and has each letter of the sample.
pub fn first_font(
    candidates: &[&'static str],
    has_letters: impl Fn(&str) -> bool,
) -> Option<&'static str> {
    candidates
        .iter()
        .copied()
        .find(|family| has_letters(family))
}

/// The family of the font of the system for `script`, if this system has one.
pub fn system_font(script: Script) -> Option<&'static str> {
    system_fonts()
        .iter()
        .find(|(s, _)| *s == script)
        .and_then(|(_, family)| *family)
}

/// The fonts of the system of each script, once they are read or given.
static FOUND: std::sync::OnceLock<Vec<(Script, Option<&'static str>)>> = std::sync::OnceLock::new();

/// Gives the fonts of the system of each script before the first check reads them: the
/// captures show the fonts of the system of their board, whatever the VM has. False if
/// the fonts were already read.
///
/// The boards draw Tamil in the font of macOS, Tamil Sangam MN. The Linux captures in
/// English have no font of the system for Tamil (`capture_languages` of
/// `crates/ryn-ui/tests/capture/scripts.rs`), so a Tamil name draws in "Readwyn Names
/// Tamil", a part of Noto Sans Tamil. A capture in Tamil has Noto Sans Tamil of the VM as
/// the font of the system for Tamil, because the app runs in a language only if its script
/// has a font; the small font of the names lacks letters of the text of the app. The
/// letters of Noto Sans Tamil are about a third wider and taller than those of Tamil Sangam
/// MN at the same size, so a title of a tile can wrap to two lines and the columns of the
/// list move right. This is a difference of the fonts, not of the layout.
pub fn assume(fonts: Vec<(Script, Option<&'static str>)>) -> bool {
    FOUND.set(fonts).is_ok()
}

/// The family of the font of the system for each script. The fonts of the system are
/// read once for the process: a font that the user installs later counts at the next
/// start.
pub fn system_fonts() -> &'static [(Script, Option<&'static str>)] {
    FOUND.get_or_init(|| {
        let fonts = platform::Fonts::load();
        Script::ALL
            .into_iter()
            .map(|script| {
                let family = first_font(candidates(script), |family| {
                    fonts.has_letters(family, sample(script))
                });
                (script, family)
            })
            .collect()
    })
}

#[cfg(target_os = "macos")]
mod platform {
    use core_graphics::font::CGGlyph;

    pub struct Fonts;

    impl Fonts {
        pub fn load() -> Fonts {
            Fonts
        }

        pub fn has_letters(&self, family: &str, letters: &str) -> bool {
            let Some(collection) = core_text::font_collection::create_for_family(family) else {
                return false;
            };
            let Some(descriptors) = collection.get_descriptors() else {
                return false;
            };
            let Some(descriptor) = descriptors.iter().next() else {
                return false;
            };
            let font = core_text::font::new_from_descriptor(&descriptor, 12.0);
            if font.family_name() != family {
                return false;
            }
            let units: Vec<u16> = letters.encode_utf16().collect();
            let mut glyphs: Vec<CGGlyph> = vec![0; units.len()];
            // SAFETY: both buffers have the length of the text in UTF-16 units.
            unsafe {
                font.get_glyphs_for_characters(
                    units.as_ptr(),
                    glyphs.as_mut_ptr(),
                    units.len() as isize,
                )
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use cosmic_text::fontdb;
    use cosmic_text::ttf_parser;

    /// The fonts of the system, as cosmic-text loads them.
    pub struct Fonts(fontdb::Database);

    impl Fonts {
        pub fn load() -> Fonts {
            let mut database = fontdb::Database::new();
            database.load_system_fonts();
            Fonts(database)
        }

        pub fn has_letters(&self, family: &str, letters: &str) -> bool {
            self.0
                .faces()
                .filter(|face| face.families.iter().any(|(name, _)| name == family))
                .any(|face| {
                    self.0
                        .with_face_data(face.id, |data, index| {
                            ttf_parser::Face::parse(data, index).is_ok_and(|parsed| {
                                letters
                                    .chars()
                                    .all(|c| parsed.glyph_index(c).is_some_and(|g| g.0 != 0))
                            })
                        })
                        .unwrap_or(false)
                })
        }
    }
}

#[cfg(test)]
#[path = "system_fonts_tests.rs"]
mod tests;
