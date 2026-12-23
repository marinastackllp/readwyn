//! Japanese, Chinese, and Korean draw some shared characters in their own forms. The check of the
//! letters cannot see a form, so each table lists only families with the forms of that language.

use ryn_api::Script;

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

/// The three tables are in the order of [`Script::ALL`].
// Not UI text: the names of font families.
const MAC: [&[&str]; 5] = [
    &["Tamil Sangam MN", "Tamil MN"],
    &["Hiragino Sans", "Hiragino Kaku Gothic ProN"],
    &["PingFang SC", "Heiti SC", "STHeiti"],
    &["PingFang TC", "Heiti TC"],
    &["Apple SD Gothic Neo", "AppleGothic"],
];

// Not UI text: the names of font families.
const WINDOWS: [&[&str]; 5] = [
    &["Nirmala UI", "Latha"],
    &["Yu Gothic UI", "Meiryo UI", "Yu Gothic", "Meiryo"],
    &["Microsoft YaHei UI", "Microsoft YaHei", "SimSun"],
    &["Microsoft JhengHei UI", "Microsoft JhengHei", "PMingLiU"],
    &["Malgun Gothic", "Gulim"],
];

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

pub fn first_font(
    candidates: &[&'static str],
    has_letters: impl Fn(&str) -> bool,
) -> Option<&'static str> {
    candidates
        .iter()
        .copied()
        .find(|family| has_letters(family))
}

pub fn system_font(script: Script) -> Option<&'static str> {
    system_fonts()
        .iter()
        .find(|(s, _)| *s == script)
        .and_then(|(_, family)| *family)
}

static FOUND: std::sync::OnceLock<Vec<(Script, Option<&'static str>)>> = std::sync::OnceLock::new();

pub fn assume(fonts: Vec<(Script, Option<&'static str>)>) -> bool {
    FOUND.set(fonts).is_ok()
}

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
