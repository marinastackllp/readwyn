use crate::DEFAULT_LANGUAGE;

pub fn language_of_system<'a>(preferred: &[&str], available: &[&'a str]) -> Option<&'a str> {
    preferred.iter().find_map(|tag| {
        let wanted = app_language_of(tag)?;
        available.iter().copied().find(|a| *a == wanted)
    })
}

fn app_language_of(tag: &str) -> Option<String> {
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
        "pt" => "pt-BR".to_owned(),
        other => other.to_owned(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub language: String,
    pub wanted: String,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Script {
    Tamil,
    Japanese,
    SimplifiedChinese,
    TraditionalChinese,
    Korean,
}

impl Script {
    pub const ALL: [Script; 5] = [
        Script::Tamil,
        Script::Japanese,
        Script::SimplifiedChinese,
        Script::TraditionalChinese,
        Script::Korean,
    ];

    pub fn of_language(language: &str) -> Option<Script> {
        Script::ALL.into_iter().find(|s| s.language() == language)
    }

    pub fn language(self) -> &'static str {
        match self {
            Script::Tamil => "ta",
            Script::Japanese => "ja",
            Script::SimplifiedChinese => "zh-Hans",
            Script::TraditionalChinese => "zh-Hant",
            Script::Korean => "ko",
        }
    }

    /// A key of `settings.json` and the name of the folder of the script.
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

    /// The family of the embedded font `crates/ryn-ui/assets/fonts/script-names/<id>.ttf`. The name
    /// is the app's own, so the font never stands in for a font of the system.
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

const TAMIL: &[(u32, u32)] = &[(0x0B80, 0x0BFF), (0x11FC0, 0x11FFF)];
const CJK: &[(u32, u32)] = &[
    (0x2E80, 0x2FDF),
    (0x3000, 0x303F),
    (0x3200, 0x33FF),
    (0x3400, 0x4DBF),
    (0x4E00, 0x9FFF),
    (0xF900, 0xFAFF),
    (0xFE10, 0xFE1F),
    (0xFE30, 0xFE4F),
    (0xFF00, 0xFFEF),
    (0x20000, 0x3FFFF),
];
const KANA: &[(u32, u32)] = &[(0x3040, 0x30FF), (0x31F0, 0x31FF), (0x1B000, 0x1B16F)];
const BOPOMOFO: &[(u32, u32)] = &[(0x3100, 0x312F), (0x31A0, 0x31BF)];
const HANGUL: &[(u32, u32)] = &[
    (0x1100, 0x11FF),
    (0x3130, 0x318F),
    (0xA960, 0xA97F),
    (0xAC00, 0xD7FF),
];

pub fn draws_before_font(id: &str) -> bool {
    [
        "languages-name-",
        "languages-script-",
        "languages-offer",
        "core-download-",
        "fault-",
    ]
    .iter()
    .any(|prefix| id.starts_with(prefix))
        || matches!(id, "core-icon-stopped" | "core-script-font-gone")
}

/// French groups with U+00A0, not with the U+202F of its typography: the faces of the UI have no
/// U+202F.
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

/// No font of Tamil, Japanese, Chinese, or Korean has an italic face: an italic line slants only
/// its Latin marks.
pub fn writes_italics(language: &str) -> bool {
    Script::of_language(language).is_none()
}

#[cfg(test)]
#[path = "languages_tests.rs"]
mod tests;
