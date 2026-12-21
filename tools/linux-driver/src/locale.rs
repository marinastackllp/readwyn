//! The system language of a run: the language of `--language` as a locale of the guest
//! and the variables of the environment that name it.

use crate::incus::Result;

/// The region of a language without one: the region of the system that the language
/// mostly has. Each language of `locales/` and English are here.
const REGIONS: &[(&str, &str)] = &[
    ("de", "DE"),
    ("en", "US"),
    ("es", "ES"),
    ("fr", "FR"),
    ("it", "IT"),
    ("ja", "JP"),
    ("ko", "KR"),
    ("nl", "NL"),
    ("pl", "PL"),
    ("pt", "BR"),
    ("ta", "IN"),
    ("zh", "CN"),
];

/// A locale of the guest: the language and the region, for example `ta` and `IN`.
#[derive(Debug, PartialEq, Eq)]
pub struct Locale {
    pub language: String,
    pub region: String,
}

impl Locale {
    /// Reads a language of the command line: a tag of a language of the app (`ta`,
    /// `zh-Hans`, `pt-BR`), a tag with a region (`de-AT`, `zh-TW`), or a locale of the
    /// system (`de_AT`, `ta_IN.UTF-8`).
    pub fn parse(text: &str) -> Result<Self> {
        let base = text.split('.').next().unwrap_or_default();
        let mut parts = base.split(['_', '-']);
        let language = parts.next().unwrap_or_default().to_ascii_lowercase();
        if language.len() < 2
            || language.len() > 3
            || !language.bytes().all(|b| b.is_ascii_lowercase())
        {
            return Err(format!("not a language: {text}"));
        }
        let mut region = None;
        for part in parts {
            match part.len() {
                // A script: Hans is the Chinese of China, Hant the Chinese of Taiwan.
                4 if region.is_none() => match part.to_ascii_lowercase().as_str() {
                    "hans" => region = Some("CN".to_owned()),
                    "hant" => region = Some("TW".to_owned()),
                    _ => return Err(format!("no region for the script of {text}")),
                },
                2 if part.bytes().all(|b| b.is_ascii_alphabetic()) => {
                    region = Some(part.to_ascii_uppercase());
                }
                _ => {}
            }
        }
        let region = match region {
            Some(region) => region,
            None => REGIONS
                .iter()
                .find(|(l, _)| *l == language)
                .map(|(_, r)| (*r).to_owned())
                .ok_or_else(|| format!("give {text} with a region, for example {text}_XX"))?,
        };
        Ok(Self { language, region })
    }

    /// The name of the locale: `ta_IN.UTF-8`.
    pub fn name(&self) -> String {
        format!("{}_{}.UTF-8", self.language, self.region)
    }

    /// The folder of `locales/` that the app takes for this locale (`ryn_text::languages`,
    /// `app_language_of`): `zh-Hans` for the Chinese of China and Singapore, `zh-Hant` for
    /// the Chinese of Taiwan, Hong Kong, and Macau, `pt-BR` for each Portuguese, else the
    /// language. The capture binary reads only `RYN_LANGUAGE`, not the locale of the system.
    pub fn app_language(&self) -> String {
        match (self.language.as_str(), self.region.as_str()) {
            ("zh", "TW" | "HK" | "MO") => "zh-Hant".into(),
            ("zh", _) => "zh-Hans".into(),
            ("pt", _) => "pt-BR".into(),
            (language, _) => language.into(),
        }
    }

    /// The name that `locale -a` lists: `ta_IN.utf8`.
    pub fn listed(&self) -> String {
        format!("{}_{}.utf8", self.language, self.region)
    }

    /// `LANGUAGE`, `LANG`, `LC_ALL`, and `LC_MESSAGES`. `LANGUAGE` falls back to the
    /// language without the region, except for Chinese: `zh` alone names no script.
    pub fn env(&self) -> Vec<(String, String)> {
        let short = format!("{}_{}", self.language, self.region);
        let language = if self.language == "zh" {
            short
        } else {
            format!("{short}:{}", self.language)
        };
        let name = self.name();
        vec![
            ("LANGUAGE".into(), language),
            ("LANG".into(), name.clone()),
            ("LC_ALL".into(), name.clone()),
            ("LC_MESSAGES".into(), name),
        ]
    }
}

/// The script that makes the locale in the guest if `locale -a` does not list it.
pub fn generate_script(locale: &Locale) -> String {
    format!(
        "locale -a | grep -qx '{listed}' || locale-gen '{name}' >/dev/null",
        listed = locale.listed(),
        name = locale.name()
    )
}

#[cfg(test)]
#[path = "locale_tests.rs"]
mod tests;
