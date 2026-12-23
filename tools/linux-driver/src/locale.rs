use crate::incus::Result;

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

#[derive(Debug, PartialEq, Eq)]
pub struct Locale {
    pub language: String,
    pub region: String,
}

impl Locale {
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

    pub fn name(&self) -> String {
        format!("{}_{}.UTF-8", self.language, self.region)
    }

    /// The same folder as `app_language_of` of `ryn_text::languages` takes.
    pub fn app_language(&self) -> String {
        match (self.language.as_str(), self.region.as_str()) {
            ("zh", "TW" | "HK" | "MO") => "zh-Hant".into(),
            ("zh", _) => "zh-Hans".into(),
            ("pt", _) => "pt-BR".into(),
            (language, _) => language.into(),
        }
    }

    /// `locale -a` lists `utf8`, not `UTF-8`.
    pub fn listed(&self) -> String {
        format!("{}_{}.utf8", self.language, self.region)
    }

    /// `zh` alone names no script, so Chinese has no fallback to the language.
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
