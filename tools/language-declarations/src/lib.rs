//! The declarations of the languages of the app to the systems. The packages of the app declare
//! each language of the app (each folder of `locales/`) to the system. The system then draws its
//! own parts of the app in the language of the app: the open and save dialogs, the standard menu
//! items, and the name of the app in the launcher. The languages are the folders of `locales/` that
//! the build embeds in `ryn-text`, so a new folder needs no change of code and no fixed list.
//!
//! | System | What the package declares | Where |
//! |---|---|---|
//! | macOS | `CFBundleLocalizations`, and `<folder>.lproj/InfoPlist.strings` with the translated keys | [`macos`], `tools/make-app`, `docs/build-and-test.md`, "The languages of the bundle" |
//! | Linux | The keys `Name[<locale>]`, `GenericName[<locale>]`, `Comment[<locale>]`, and `Keywords[<locale>]` of the menu entry, and the elements `xml:lang="<locale>"` of the AppStream metadata | [`linux`], `tools/make-linux-packages`, `docs/platforms/linux.md`, "Packages" |
//! | Windows | `<Resource Language="<folder>"/>` in `<Resources>` of the manifest | `tools/make-windows-packages`, `docs/platforms/windows.md`, "The package" |

pub mod linux;
pub mod macos;

use ryn_text::Texts;

/// The files of one language folder, each with its name and its text.
pub type Files<'a> = &'a [(&'a str, &'a str)];

/// The messages that the packages give the system (`locales/en/package.ftl`). Each needs
/// no argument other than `system`: the tool gives `system` of the target system. The tool
/// names each message by its id here, not with `text!`: `crates/ryn-text/tests/ui_text.rs`
/// reads the ids of the folders of `DECLARING`, so these messages count as used.
pub const MESSAGES: [&str; 6] = [
    "package-name",
    "package-generic-name",
    "package-summary",
    "package-description",
    "package-keywords",
    "package-local-network",
];

/// The language folders of `locales/` that the build embedded, each with its files.
pub fn embedded() -> Vec<(&'static str, Files<'static>)> {
    ryn_text::languages()
        .into_iter()
        .map(|language| (language, ryn_text::files(language)))
        .collect()
}

/// The messages of each language of the app, each language alone, without English for a
/// missing message.
pub struct Catalog {
    /// English first, then the other folders in their order.
    languages: Vec<(String, Texts)>,
}

impl Catalog {
    /// The catalog of `sources`: each language folder with its files. It needs the folder
    /// of English.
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
                // Each language alone: a message that its folder does not have is missing,
                // not English.
                let texts = Texts::from_sources(sources, &[*language]);
                ((*language).to_owned(), texts)
            })
            .collect();
        Ok(Catalog { languages })
    }

    /// The languages: English, then the other folders in their order.
    pub fn languages(&self) -> Vec<&str> {
        self.languages
            .iter()
            .map(|(language, _)| language.as_str())
            .collect()
    }

    /// The text of message `id` in English, then in each other language whose folder has
    /// the message, with `system` as the value of `$system`. A translation that does not
    /// format is left out: the system then takes the English text. An error if English
    /// does not have the message.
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
