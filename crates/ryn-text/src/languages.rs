//! The language of the app (`docs/ui/text.md`, "The language of the app"): the rule that turns
//! the preferred languages of the system and the choice of Settings into a folder of
//! `locales/`, the scripts that some languages need, and the grouping of digits.

use crate::DEFAULT_LANGUAGE;

/// The language of the app for the preferred languages of the system, in their order:
/// the first that the app has (`available`). A preferred language is a BCP 47 tag
/// (`ta-IN`, `zh-Hant-TW`) or a POSIX locale (`ta_IN.UTF-8`). `None` if the app has none
/// of them. A system language whose folder `locales/` does not have yet does not choose: the
/// next preferred language does.
///
/// | System languages | Language of the app |
/// |---|---|
/// | `ta-*` | `ta` |
/// | `de-*`, `fr-*`, `es-*`, `ja-*`, `nl-*`, `it-*`, `ko-*`, `pl-*`, `en-*` | the folder of the same code |
/// | `zh-Hans-*`, `zh-CN`, `zh-SG`, and `zh` | `zh-Hans` |
/// | `zh-Hant-*`, `zh-TW`, `zh-HK`, `zh-MO` | `zh-Hant` |
/// | `pt-*` | `pt-BR`: Portuguese of Portugal also gets it, not English |
///
/// The script of a Chinese tag wins over its region: `zh-Hans-HK` is `zh-Hans`. `C` and
/// `POSIX` are no language.
pub fn language_of_system<'a>(preferred: &[&str], available: &[&'a str]) -> Option<&'a str> {
    preferred.iter().find_map(|tag| {
        let wanted = app_language_of(tag)?;
        available.iter().copied().find(|a| *a == wanted)
    })
}

/// The folder of `locales/` that a system language chooses, whether or not the app has it.
fn app_language_of(tag: &str) -> Option<String> {
    // A POSIX locale: `ta_IN.UTF-8`, `sr_RS@latin`.
    let tag = tag
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .replace('_', "-");
    let parts: Vec<String> = tag
        .split('-')
        .filter(|p| !p.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let primary = parts.first()?.as_str();
    if primary.len() < 2 || primary.len() > 3 || !primary.chars().all(|c| c.is_ascii_lowercase()) {
        // `C`, `POSIX`, and the private tags.
        return None;
    }
    let has = |part: &str| parts.iter().skip(1).any(|p| p == part);
    Some(match primary {
        "zh" => {
            let traditional = if has("hant") {
                true
            } else if has("hans") {
                false
            } else {
                has("tw") || has("hk") || has("mo")
            };
            if traditional { "zh-Hant" } else { "zh-Hans" }.to_owned()
        }
        // Portuguese of Portugal also gets the translation of Brazil, not English.
        "pt" => "pt-BR".to_owned(),
        other => other.to_owned(),
    })
}

/// The language that the app uses, and the language that the user wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// The folder of `locales/` of the app.
    pub language: String,
    /// The language of the choice or of the system. It differs from `language` when its
    /// script has no font on this computer: the app is then in English.
    pub wanted: String,
}

/// The language of the app. A language of the app is a folder of `locales/`. The rule:
///
/// 1. The knob [`ryn_knobs::LANGUAGE`] (`variable`, `RYN_LANGUAGE`), for a translator and
///    the captures, if `locales/` has the folder. Only a debug build or a build with the
///    feature `knobs` reads it (`docs/build-and-test.md`, "The developer knobs").
/// 2. The choice of Settings › Language (`chosen`), if `locales/` has the folder.
/// 3. Else the first preferred language of the system that the app has
///    ([`language_of_system`]), else English.
/// 4. If the script of that language has no font on this computer (`drawable` is false;
///    [`Script`]: Tamil, Japanese, Simplified Chinese, Traditional Chinese, and Korean), the
///    app is in English: it never shows boxes. The decision keeps the language that the user
///    wants ([`Decision::wanted`], `ryn_text::wanted_language`): the offer of the library
///    shows it (`docs/features.md`, row 47).
///
/// A language that the app does not have is ignored.
pub fn decide(
    variable: Option<&str>,
    chosen: Option<&str>,
    preferred: &[&str],
    available: &[&str],
    drawable: impl Fn(&str) -> bool,
) -> Decision {
    let has =
        |language: Option<&str>| language.and_then(|l| available.iter().copied().find(|a| *a == l));
    if let Some(language) = has(variable) {
        return Decision {
            language: language.to_owned(),
            wanted: language.to_owned(),
        };
    }
    let wanted = has(chosen)
        .or_else(|| language_of_system(preferred, available))
        .unwrap_or(DEFAULT_LANGUAGE);
    let language = if drawable(wanted) {
        wanted
    } else {
        DEFAULT_LANGUAGE
    };
    Decision {
        language: language.to_owned(),
        wanted: wanted.to_owned(),
    }
}

/// A script that the faces of the UI do not have, and that a language of the app needs.
/// Japanese, Simplified Chinese, Traditional Chinese, and Korean share many characters,
/// but each draws some of them in its own form, so each is a script of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Script {
    Tamil,
    Japanese,
    SimplifiedChinese,
    TraditionalChinese,
    Korean,
}

impl Script {
    /// Each script, in the order of Settings.
    pub const ALL: [Script; 5] = [
        Script::Tamil,
        Script::Japanese,
        Script::SimplifiedChinese,
        Script::TraditionalChinese,
        Script::Korean,
    ];

    /// The script that `language` (a folder of `locales/`) needs, if the faces of the UI do
    /// not have it.
    pub fn of_language(language: &str) -> Option<Script> {
        Script::ALL.into_iter().find(|s| s.language() == language)
    }

    /// The language of the app that is written in this script.
    pub fn language(self) -> &'static str {
        match self {
            Script::Tamil => "ta",
            Script::Japanese => "ja",
            Script::SimplifiedChinese => "zh-Hans",
            Script::TraditionalChinese => "zh-Hant",
            Script::Korean => "ko",
        }
    }

    /// The id of the script: a key of `settings.json` and the name of its folder.
    pub fn id(self) -> &'static str {
        match self {
            Script::Tamil => "tamil",
            Script::Japanese => "japanese",
            Script::SimplifiedChinese => "simplified-chinese",
            Script::TraditionalChinese => "traditional-chinese",
            Script::Korean => "korean",
        }
    }

    pub fn from_id(id: &str) -> Option<Script> {
        Script::ALL.into_iter().find(|s| s.id() == id)
    }

    /// The family of the small font that the app embeds for the names and the offers of
    /// this script (`crates/ryn-ui/assets/fonts/script-names/<id>.ttf`). The name is the
    /// app's own, so the font never stands in for a font of the system.
    pub fn names_family(self) -> &'static str {
        // Not UI text: font families.
        match self {
            Script::Tamil => "Readwyn Names Tamil",
            Script::Japanese => "Readwyn Names Japanese",
            Script::SimplifiedChinese => "Readwyn Names Simplified Chinese",
            Script::TraditionalChinese => "Readwyn Names Traditional Chinese",
            Script::Korean => "Readwyn Names Korean",
        }
    }

    /// True if `c` is a character of this script: a letter, a sign, a digit, or a
    /// punctuation mark that the faces of the UI do not have. The ideographs and the
    /// punctuation of the CJK scripts belong to Japanese, to both Chinese scripts, and to
    /// Korean: each draws them in its own forms.
    pub fn has_char(self, c: char) -> bool {
        let c = u32::from(c);
        let any = |blocks: &[(u32, u32)]| {
            blocks
                .iter()
                .any(|&(first, last)| (first..=last).contains(&c))
        };
        match self {
            Script::Tamil => any(TAMIL),
            Script::Japanese => any(CJK) || any(KANA),
            Script::SimplifiedChinese => any(CJK),
            Script::TraditionalChinese => any(CJK) || any(BOPOMOFO),
            Script::Korean => any(CJK) || any(HANGUL),
        }
    }
}

/// The Unicode blocks of each script, first and last code point.
const TAMIL: &[(u32, u32)] = &[
    (0x0B80, 0x0BFF),   // Tamil
    (0x11FC0, 0x11FFF), // Tamil Supplement
];
/// The blocks that Japanese, Chinese, and Korean share.
const CJK: &[(u32, u32)] = &[
    (0x2E80, 0x2FDF),   // CJK Radicals Supplement, Kangxi Radicals
    (0x3000, 0x303F),   // CJK Symbols and Punctuation
    (0x3200, 0x33FF),   // Enclosed CJK Letters and Months, CJK Compatibility
    (0x3400, 0x4DBF),   // CJK Unified Ideographs Extension A
    (0x4E00, 0x9FFF),   // CJK Unified Ideographs
    (0xF900, 0xFAFF),   // CJK Compatibility Ideographs
    (0xFE10, 0xFE1F),   // Vertical Forms
    (0xFE30, 0xFE4F),   // CJK Compatibility Forms
    (0xFF00, 0xFFEF),   // Halfwidth and Fullwidth Forms
    (0x20000, 0x3FFFF), // The ideographs of the planes 2 and 3
];
const KANA: &[(u32, u32)] = &[
    (0x3040, 0x30FF),   // Hiragana, Katakana
    (0x31F0, 0x31FF),   // Katakana Phonetic Extensions
    (0x1B000, 0x1B16F), // Kana Supplement, Kana Extended-A, Small Kana Extension
];
const BOPOMOFO: &[(u32, u32)] = &[
    (0x3100, 0x312F), // Bopomofo
    (0x31A0, 0x31BF), // Bopomofo Extended
];
const HANGUL: &[(u32, u32)] = &[
    (0x1100, 0x11FF), // Hangul Jamo
    (0x3130, 0x318F), // Hangul Compatibility Jamo
    (0xA960, 0xA97F), // Hangul Jamo Extended-A
    (0xAC00, 0xD7FF), // Hangul Syllables, Hangul Jamo Extended-B
];

/// True for the id of a message that draws before the font of its script is on this
/// computer: the name of a language, the name of a script, and the offer of a language
/// (`languages.ftl`). The app embeds a small font of their characters for each script
/// (`docs/ui/design-assets.md`, "The fonts of the scripts").
pub fn draws_before_font(id: &str) -> bool {
    ["languages-name-", "languages-script-", "languages-offer"]
        .iter()
        .any(|prefix| id.starts_with(prefix))
}

/// `n` with the digits in groups, as `language` writes them:
///
/// | Languages | 1204 | 1234567 |
/// |---|---|---|
/// | `en`, `ja`, `zh-Hans`, `zh-Hant`, `ko` | 1,204 | 1,234,567 |
/// | `ta` | 1,204 | 12,34,567 (the digits above the thousands in twos) |
/// | `de`, `es`, `nl`, `it`, `pt-BR` | 1.204 | 1.234.567 |
/// | `fr`, `pl` | 1 204 (a no-break space, U+00A0) | 1 234 567 |
///
/// A number with a fraction keeps its full stop in each language
/// (`ryn_api::server::size_label`). French groups
/// with a no-break space (U+00A0), not with the narrow no-break space (U+202F) of its
/// typography: the faces of the UI have no narrow no-break space, and a letter that a face
/// lacks draws with a font of the system (`crates/ryn-ui/src/fonts_latin_letters_tests.rs`).
/// A French message uses U+00A0 too.
pub fn group_digits_in(language: &str, n: u64) -> String {
    let separator = match language {
        "de" | "es" | "nl" | "it" | "pt-BR" => ".",
        "fr" | "pl" => "\u{00A0}",
        _ => ",",
    };
    let digits = n.to_string();
    let len = digits.len();
    let breaks_before = |i: usize| {
        let after = len - i;
        if i == 0 || after < 3 {
            return false;
        }
        if language == "ta" {
            after == 3 || (after > 3 && (after - 3).is_multiple_of(2))
        } else {
            after.is_multiple_of(3)
        }
    };
    let mut out = String::with_capacity(len + len / 2);
    for (i, d) in digits.chars().enumerate() {
        if breaks_before(i) {
            out.push_str(separator);
        }
        out.push(d);
    }
    out
}

/// True if a text of the app in `language` can be in italics: only a language of Latin
/// letters. The scripts of [`Script`] have no italic letters: no font of Tamil, Japanese,
/// Chinese, or Korean has an italic face. An italic line in one of them slanted only its
/// Latin marks (a full stop, a digit) beside its upright letters, so the line stays upright,
/// and its colour or its face marks it (the emphasis lines of year in review).
///
/// Each family that the app sets in italics has an italic face of its own
/// (`tools/make-fonts`), so a Latin italic is the same on each system. A text of the book (a
/// highlight on the card "Words that stayed with you") keeps the italics of its design in
/// each language of the app: its letters are of the book.
pub fn writes_italics(language: &str) -> bool {
    Script::of_language(language).is_none()
}

#[cfg(test)]
#[path = "languages_tests.rs"]
mod tests;
