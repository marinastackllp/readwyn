//! The declarations of the languages of the app to the systems.

pub mod linux;
pub mod macos;

use ryn_text::Texts;

pub type Files<'a> = &'a [(&'a str, &'a str)];

pub const MESSAGES: [&str; 6] = [
    "package-name",
    "package-generic-name",
    "package-summary",
    "package-description",
    "package-keywords",
    "package-local-network",
];

pub fn embedded() -> Vec<(&'static str, Files<'static>)> {
    ryn_text::languages()
        .into_iter()
        .map(|language| (language, ryn_text::files(language)))
        .collect()
}

pub struct Catalog {
    languages: Vec<(String, Texts)>,
}

impl Catalog {
    pub fn new(sources: &[(&str, Files<'_>)]) -> Result<Catalog, String> {
        if !sources
            .iter()
            .any(|(language, _)| *language == ryn_text::DEFAULT_LANGUAGE)
        {
            return Err(format!(
                "locales/ has no folder {}",
                ryn_text::DEFAULT_LANGUAGE
            ));
        }
        let english = sources
            .iter()
            .filter(|(language, _)| *language == ryn_text::DEFAULT_LANGUAGE);
        let others = sources
            .iter()
            .filter(|(language, _)| *language != ryn_text::DEFAULT_LANGUAGE);
        let languages = english
            .chain(others)
            .map(|(language, _)| {
                let texts = Texts::from_sources(sources, &[*language]);
                ((*language).to_owned(), texts)
            })
            .collect();
        Ok(Catalog { languages })
    }

    pub fn languages(&self) -> Vec<&str> {
        self.languages
            .iter()
            .map(|(language, _)| language.as_str())
            .collect()
    }

    pub fn translations(&self, id: &str, system: &str) -> Result<Vec<(&str, String)>, String> {
        let mut out = Vec::new();
        for (language, texts) in &self.languages {
            if !texts.has(id) {
                continue;
            }
            let text = texts.message_with(id, &[(ryn_text::SYSTEM_ARGUMENT, system.into())]);
            // A message that does not format gives its id.
            if text != id {
                out.push((language.as_str(), text));
            }
        }
        match out.first() {
            Some((language, _)) if *language == ryn_text::DEFAULT_LANGUAGE => Ok(out),
            _ => Err(format!(
                "locales/{}/ has no message {id} that formats with only `system`",
                ryn_text::DEFAULT_LANGUAGE
            )),
        }
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
