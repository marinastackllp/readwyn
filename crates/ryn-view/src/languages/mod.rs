//! The languages of the app and the fonts of their scripts (`docs/ui/text.md`, "The language
//! of the app"; `docs/features.md`, "Languages"): the choice of Settings › Language, the
//! part "Fonts for languages", the offer of a language at the top of the library, and the
//! offer of a font in the reader.

pub mod actions;

use ryn_api::{DictionaryState, LanguageSetting, Script, ScriptFont, ScriptFontUse};
use ryn_text::text;

use crate::asks::Asks;

/// The languages of the app in the order of Settings (`SettingsLanguage.dc.html`), after
/// "Same as the system". A folder of `locales/` that is not here comes last.
const ORDER: [&str; 13] = [
    "en", "ta", "de", "fr", "es", "ja", "zh-Hans", "zh-Hant", "nl", "it", "pt-BR", "ko", "pl",
];

/// The name of `language` (a folder of `locales/`) in its own language and script: the
/// same in every language of the app. A folder without a name shows its code.
pub fn language_name(language: &str) -> String {
    let name = match language {
        "en" => text!("languages-name-en"),
        "ta" => text!("languages-name-ta"),
        "de" => text!("languages-name-de"),
        "fr" => text!("languages-name-fr"),
        "es" => text!("languages-name-es"),
        "ja" => text!("languages-name-ja"),
        "zh-Hans" => text!("languages-name-zh-hans"),
        "zh-Hant" => text!("languages-name-zh-hant"),
        "nl" => text!("languages-name-nl"),
        "it" => text!("languages-name-it"),
        "pt-BR" => text!("languages-name-pt-br"),
        "ko" => text!("languages-name-ko"),
        "pl" => text!("languages-name-pl"),
        other => other,
    };
    name.to_owned()
}

/// The name of `script` in the language of the app: "Tamil".
pub fn script_name(script: Script) -> &'static str {
    match script {
        Script::Tamil => text!("languages-script-tamil"),
        Script::Japanese => text!("languages-script-japanese"),
        Script::SimplifiedChinese => text!("languages-script-simplified-chinese"),
        Script::TraditionalChinese => text!("languages-script-traditional-chinese"),
        Script::Korean => text!("languages-script-korean"),
    }
}

/// The name of `script` in `language`, for the offer that the app shows in that language.
pub fn script_name_in(language: &str, script: Script) -> &'static str {
    match script {
        Script::Tamil => ryn_text::text_in!(language, "languages-script-tamil"),
        Script::Japanese => ryn_text::text_in!(language, "languages-script-japanese"),
        Script::SimplifiedChinese => {
            ryn_text::text_in!(language, "languages-script-simplified-chinese")
        }
        Script::TraditionalChinese => {
            ryn_text::text_in!(language, "languages-script-traditional-chinese")
        }
        Script::Korean => ryn_text::text_in!(language, "languages-script-korean"),
    }
}

/// The script of the language of a book (a BCP 47 tag or an ISO 639 code), if the faces of
/// the UI do not have it: Japanese, Chinese (`zh`, `zho`, `chi`, `cmn`, and Cantonese
/// `yue`), Korean, and Tamil. A Chinese tag is Traditional Chinese with the script `Hant`,
/// and, without the script `Hans`, for the regions `TW`, `HK`, and `MO` and for Cantonese
/// (`yue`); else Simplified Chinese.
pub fn script_of_book(language: &str) -> Option<Script> {
    let tag = language.replace('_', "-").to_ascii_lowercase();
    let mut parts = tag.split('-');
    let primary = parts.next().unwrap_or_default();
    let rest: Vec<&str> = parts.collect();
    match primary {
        "ja" | "jpn" => Some(Script::Japanese),
        "ko" | "kor" => Some(Script::Korean),
        "ta" | "tam" => Some(Script::Tamil),
        "zh" | "zho" | "chi" | "cmn" | "yue" => {
            let traditional = rest.contains(&"hant")
                || (!rest.contains(&"hans")
                    && (rest.iter().any(|p| matches!(*p, "tw" | "hk" | "mo")) || primary == "yue"));
            Some(if traditional {
                Script::TraditionalChinese
            } else {
                Script::SimplifiedChinese
            })
        }
        _ => None,
    }
}

/// The font that the app uses for a script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontInUse {
    /// The font of the system, by its family.
    System(String),
    /// The Readwyn font.
    Readwyn,
    /// No font on this computer: the text of the script shows as boxes, but for the small
    /// font of the names of the languages.
    Missing,
}

/// A row of the choice "Language" of Settings.
#[derive(Debug, Clone, PartialEq)]
pub struct LanguageRow {
    /// `None` for "Same as the system".
    pub language: Option<String>,
    pub name: String,
    /// The second line: "Now English", "Needs a font · 9.4 MB", or the progress of the
    /// download of its font.
    pub line: Option<String>,
    /// The share of the bar while the font of the language downloads.
    pub progress: Option<f32>,
    pub chosen: bool,
}

/// The action of a row of "Fonts for languages".
#[derive(Debug, Clone, PartialEq)]
pub enum FontAction {
    /// "Download · 9.4 MB".
    Download(String),
    /// The share of the bar and its line, with "Cancel".
    Progress(f32, String),
    /// The reason, with "Retry".
    Failed(String),
    /// The Readwyn font is on this computer: "Remove", and the choice between the Readwyn
    /// font and the font of the system if the system has one.
    Downloaded { choice: Option<ScriptFontUse> },
}

/// A row of "Fonts for languages".
#[derive(Debug, Clone, PartialEq)]
pub struct FontRow {
    pub script: Script,
    /// The name of the script in its own script: the name of its language.
    pub own_name: String,
    /// The name of the script in the language of the app.
    pub name: &'static str,
    /// "System font · Hiragino Sans", "Readwyn font", or "No font on this computer".
    pub in_use: String,
    pub action: FontAction,
}

/// The step of the offer of a language at the top of the library.
#[derive(Debug, Clone, PartialEq)]
pub enum OfferStep {
    /// "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." with "Download"
    /// and "Not now".
    Offer,
    /// The share of the bar.
    Downloading(f32),
    /// "The Tamil font is ready." with "Restart in தமிழ்".
    Ready,
    /// The reason, with "Retry" and "Not now".
    Failed(String),
}

/// The `reason` of a font download that failed, in `language`. The core gives the reason as
/// text in the language of the app, and the offer shows in the language that it offers. A
/// text that is no message of a download stays as it is.
fn reason_in(language: &str, reason: String) -> String {
    macro_rules! messages {
        ($($id:literal),+ $(,)?) => {
            [$((ryn_text::text!($id), ryn_text::text_in!(language, $id))),+]
        };
    }
    let whole = messages![
        "core-download-not-expected",
        "core-download-cannot-start",
        "core-script-font-gone",
    ];
    if let Some((_, text)) = whole.iter().find(|(text, _)| *text == reason) {
        return (*text).to_owned();
    }
    let too_large = (
        ryn_text::text!("core-download-too-large", what = "font"),
        ryn_text::text_in!(language, "core-download-too-large", what = "font"),
    );
    messages![
        "core-download-unreachable",
        "core-download-busy",
        "core-download-server-answered",
        "core-download-not-written",
        "core-download-not-read",
        "core-download-not-kept",
        "core-download-lost",
        "core-icon-stopped",
    ]
    .into_iter()
    .chain([(too_large.0.as_str(), too_large.1.as_str())])
    .find(|(clause, _)| ryn_text::text!("core-download-stopped", reason = *clause) == reason)
    .map_or(reason, |(_, clause)| {
        ryn_text::text_in!(language, "core-download-stopped", reason = clause)
    })
}

/// The offer of a language at the top of the library, in that language.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    pub language: String,
    pub script: Script,
    pub step: OfferStep,
    /// The text of the offer, in the language of the offer.
    pub text: String,
    /// The labels of its buttons, in the language of the offer: the main one, then "Not
    /// now" if the step has it.
    pub main: Option<&'static str>,
    pub not_now: Option<&'static str>,
}

/// The offer of a font in the reader, in the language of the app.
#[derive(Debug, Clone, PartialEq)]
pub struct ReaderOffer {
    pub script: Script,
    pub text: String,
    /// The share of the bar while the font downloads.
    pub progress: Option<f32>,
}

/// The question before "Remove" of a font that the language of the app needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveQuestion {
    pub script: Script,
    pub title: String,
    pub message: String,
}

/// The choice of the language, the fonts of the scripts, and the offers. Settings › Language
/// holds one; the library window holds one for its offer and the reader's.
#[derive(Debug, Clone, Default)]
pub struct LanguagesState {
    pub setting: Option<LanguageSetting>,
    pub fonts: Vec<ScriptFont>,
    /// The family of the font of the system of each script, if the system has one. The UI
    /// finds them.
    pub system_fonts: Vec<(Script, Option<String>)>,
    /// The scripts whose offer in the reader showed in this run.
    pub reader_offers: Vec<Script>,
    /// The question before "Remove".
    pub question: Option<RemoveQuestion>,
    /// The scripts whose download ended in this run, for the screen reader.
    pub finished: Vec<Script>,
    /// The loads: a reply of an older load is stale.
    pub loads_asked: Asks,
}

/// The request of a choice of the language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooseRequest {
    pub language: Option<String>,
    /// The script whose font downloads with the choice: its language has no font.
    pub download: Option<Script>,
}

impl LanguagesState {
    /// The request of a load of the setting and the fonts.
    pub fn load(&mut self) -> u64 {
        self.loads_asked.ask()
    }

    /// Applies the reply of the load `counter`. A stale reply changes nothing.
    pub fn apply_load(&mut self, counter: u64, reply: (LanguageSetting, Vec<ScriptFont>)) {
        if !self.loads_asked.is_latest(counter) {
            return;
        }
        let (setting, fonts) = reply;
        for font in &fonts {
            let was_downloading = self.downloading(font.script).is_some();
            if font.ready && was_downloading && !self.finished.contains(&font.script) {
                self.finished.push(font.script);
            }
        }
        self.setting = Some(setting);
        self.fonts = fonts;
    }

    pub fn set_system_fonts(&mut self, fonts: Vec<(Script, Option<String>)>) {
        self.system_fonts = fonts;
    }

    fn font(&self, script: Script) -> Option<&ScriptFont> {
        self.fonts.iter().find(|f| f.script == script)
    }

    fn system_font(&self, script: Script) -> Option<&str> {
        self.system_fonts
            .iter()
            .find(|(s, _)| *s == script)
            .and_then(|(_, family)| family.as_deref())
    }

    fn ready(&self, script: Script) -> bool {
        self.font(script).is_some_and(|f| f.ready)
    }

    fn downloading(&self, script: Script) -> Option<&DictionaryState> {
        self.font(script).map(|f| &f.download).filter(|d| {
            matches!(
                d,
                DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
            )
        })
    }

    /// True while a font downloads: the window loads again on its tick.
    pub fn any_download(&self) -> bool {
        Script::ALL
            .into_iter()
            .any(|script| self.downloading(script).is_some())
    }

    /// The font that the app uses for `script`: the Readwyn font if it is ready and the user
    /// did not choose the font of the system, else the font of the system.
    pub fn font_in_use(&self, script: Script) -> FontInUse {
        let used = self.font(script).and_then(|f| f.used);
        match (self.ready(script), self.system_font(script)) {
            (true, Some(system)) if used == Some(ScriptFontUse::System) => {
                FontInUse::System(system.to_owned())
            }
            (true, _) => FontInUse::Readwyn,
            (false, Some(system)) => FontInUse::System(system.to_owned()),
            (false, None) => FontInUse::Missing,
        }
    }

    /// True if `language` draws on this computer: its script, if any, has a font.
    pub fn drawable(&self, language: &str) -> bool {
        Script::of_language(language)
            .is_none_or(|script| self.font_in_use(script) != FontInUse::Missing)
    }

    fn size_of(&self, script: Script) -> String {
        ryn_api::server::size_label(self.font(script).map_or(0, |f| f.size))
    }

    /// The progress of the download of `script`: the share and "3.1 of 9.4 MB".
    fn progress(&self, script: Script) -> Option<(f32, String)> {
        match self.downloading(script)? {
            DictionaryState::Downloading { done, total, .. } => {
                let total = total.unwrap_or(*done).max(1);
                Some((
                    share(*done, total),
                    crate::settings::state::bytes_of(*done, total),
                ))
            }
            DictionaryState::Finishing { done, total } => Some((
                share(*done, *total),
                crate::settings::state::bytes_of(*done, *total),
            )),
            _ => None,
        }
    }

    /// The language that "Same as the system" gives now, of the folders `available`.
    fn system_language(&self, available: &[&str]) -> String {
        let system: Vec<&str> = self
            .setting
            .as_ref()
            .map(|s| s.system.iter().map(String::as_str).collect())
            .unwrap_or_default();
        ryn_text::language_of_system(&system, available)
            .unwrap_or(ryn_text::DEFAULT_LANGUAGE)
            .to_owned()
    }

    /// The rows of the choice "Language" for the languages of `available` (the folders of
    /// `locales/`).
    pub fn choices(&self, available: &[&str]) -> Vec<LanguageRow> {
        let chosen = self.setting.as_ref().and_then(|s| s.chosen.clone());
        let mut rows = vec![LanguageRow {
            language: None,
            name: text!("languages-same-as-system").to_owned(),
            line: Some(text!(
                "languages-system-now",
                language = language_name(&self.system_language(available))
            )),
            progress: None,
            chosen: chosen.is_none(),
        }];
        let mut languages: Vec<&str> = ORDER
            .iter()
            .copied()
            .filter(|l| available.contains(l))
            .collect();
        languages.extend(available.iter().copied().filter(|l| !ORDER.contains(l)));
        for language in languages {
            let script = Script::of_language(language);
            let progress = script.and_then(|script| self.progress(script));
            let line = match (script, &progress) {
                (Some(_), Some((_, progress))) => Some(text!(
                    "languages-font-downloading",
                    progress = progress.as_str()
                )),
                (Some(script), None) if !self.drawable(language) => {
                    Some(text!("languages-needs-font", size = self.size_of(script)))
                }
                _ => None,
            };
            rows.push(LanguageRow {
                language: Some(language.to_owned()),
                name: language_name(language),
                line,
                progress: progress.map(|(share, _)| share),
                chosen: chosen.as_deref() == Some(language),
            });
        }
        rows
    }

    /// The request of the choice of `language` (`None`: the same as the system). A
    /// language whose script has no font downloads it too.
    pub fn choose(&mut self, language: Option<String>) -> ChooseRequest {
        let download = language
            .as_deref()
            .and_then(Script::of_language)
            .filter(|script| self.font_in_use(*script) == FontInUse::Missing)
            .filter(|script| self.downloading(*script).is_none());
        if let Some(setting) = self.setting.as_mut() {
            setting.chosen = language.clone();
        }
        ChooseRequest { language, download }
    }

    /// The language that the app will use at its next start.
    fn next_language(&self, available: &[&str]) -> String {
        match self.setting.as_ref().and_then(|s| s.chosen.clone()) {
            Some(language) => language,
            None => self.system_language(available),
        }
    }

    /// True if "Restart now" shows: the language of the next start differs from
    /// `language`, the language that the app runs in now, and it draws on this computer.
    /// `available` are the folders of `locales/`.
    pub fn restart_shown(&self, language: &str, available: &[&str]) -> bool {
        if self.setting.is_none() {
            return false;
        }
        let next = self.next_language(available);
        next != language && self.drawable(&next)
    }

    /// What a screen reader says of the downloads: "Tamil font, 40 percent" in steps of
    /// 10 percent while a font downloads, then "The Tamil font is downloaded."
    pub fn spoken(&self) -> Option<String> {
        for script in Script::ALL {
            if let Some((share, _)) = self.progress(script) {
                let percent = ((share * 10.0).floor() * 10.0) as u32;
                return Some(text!(
                    "languages-font-progress-spoken",
                    script = script_name(script),
                    percent = percent
                ));
            }
        }
        self.finished
            .last()
            .map(|script| text!("languages-font-ready-spoken", script = script_name(*script)))
    }

    /// The rows of "Fonts for languages".
    pub fn font_rows(&self, system: &str) -> Vec<FontRow> {
        Script::ALL
            .into_iter()
            .map(|script| {
                let in_use = match self.font_in_use(script) {
                    FontInUse::System(family) => {
                        text!("languages-font-system", name = family.as_str())
                    }
                    FontInUse::Readwyn => text!("languages-font-readwyn").to_owned(),
                    FontInUse::Missing => text!("languages-font-none", system = system),
                };
                let failed = self.font(script).and_then(|f| match &f.download {
                    DictionaryState::Failed { message } => Some(message.clone()),
                    _ => None,
                });
                let action = if let Some((share, line)) = self.progress(script) {
                    FontAction::Progress(share, line)
                } else if let Some(reason) = failed {
                    FontAction::Failed(reason)
                } else if self.ready(script) {
                    FontAction::Downloaded {
                        choice: self.system_font(script).map(|_| {
                            self.font(script)
                                .and_then(|f| f.used)
                                .unwrap_or(ScriptFontUse::Readwyn)
                        }),
                    }
                } else {
                    FontAction::Download(text!("languages-download", size = self.size_of(script)))
                };
                FontRow {
                    script,
                    own_name: language_name(script.language()),
                    name: script_name(script),
                    in_use,
                    action,
                }
            })
            .collect()
    }

    /// "Remove" of the font of `script`: the question if the language of the app needs the
    /// font and the system has none, else `None` and the font goes at once.
    /// `language` is the language of the app (`ryn_text::language`).
    pub fn ask_remove(
        &mut self,
        script: Script,
        language: &str,
        system: &str,
    ) -> Option<RemoveQuestion> {
        if Script::of_language(language) != Some(script) || self.system_font(script).is_some() {
            return None;
        }
        let question = RemoveQuestion {
            script,
            title: text!("languages-remove-title", script = script_name(script)),
            message: text!(
                "languages-remove-message",
                language = language_name(language),
                system = system
            ),
        };
        self.question = Some(question.clone());
        Some(question)
    }

    /// The offer of a language at the top of the library: the app is in English because
    /// the language of the system has no font, and the user did not choose a language nor
    /// close the offer. `language` is the language of the app, and `wanted` the language
    /// that the user wants (`ryn_text::language`, `ryn_text::wanted_language`).
    pub fn offer(&self, language: &str, wanted: &str) -> Option<Offer> {
        let setting = self.setting.as_ref()?;
        if setting.chosen.is_some() {
            return None;
        }
        if wanted == language {
            return None;
        }
        let script = Script::of_language(wanted)?;
        let script_words = script_name_in(wanted, script);
        let name = language_name(wanted);
        let size = self.size_of(script);
        let failed = self.font(script).and_then(|f| match &f.download {
            DictionaryState::Failed { message } => Some(message.clone()),
            _ => None,
        });
        let (step, text, main, not_now) = if let Some((share, progress)) = self.progress(script) {
            (
                OfferStep::Downloading(share),
                ryn_text::text_in!(
                    wanted,
                    "languages-offer-downloading",
                    script = script_words,
                    progress = progress
                ),
                None,
                None,
            )
        } else if self.ready(script) {
            (
                OfferStep::Ready,
                ryn_text::text_in!(wanted, "languages-offer-ready", script = script_words),
                Some(leak(ryn_text::text_in!(
                    wanted,
                    "languages-offer-restart",
                    language = name.as_str()
                ))),
                None,
            )
        } else if let Some(reason) = failed {
            (
                OfferStep::Failed(reason.clone()),
                // The reason of the core says that the download stopped.
                reason_in(wanted, reason),
                Some(ryn_text::text_in!(wanted, "languages-offer-retry")),
                Some(ryn_text::text_in!(wanted, "languages-offer-not-now")),
            )
        } else if setting.offers_closed.iter().any(|l| l == wanted) {
            return None;
        } else {
            (
                OfferStep::Offer,
                ryn_text::text_in!(
                    wanted,
                    "languages-offer",
                    language = name.as_str(),
                    script = script_words,
                    size = size
                ),
                Some(ryn_text::text_in!(wanted, "languages-offer-download")),
                Some(ryn_text::text_in!(wanted, "languages-offer-not-now")),
            )
        };
        Some(Offer {
            language: wanted.to_owned(),
            script,
            step,
            text,
            main,
            not_now,
        })
    }

    /// "Not now" on the offer of `language`: it hides at once.
    pub fn close_offer(&mut self, language: &str) {
        if let Some(setting) = self.setting.as_mut()
            && !setting.offers_closed.iter().any(|l| l == language)
        {
            setting.offers_closed.push(language.to_owned());
        }
    }

    /// The offer of a font in the reader for a book in `book_language`: its script has no
    /// font on this computer, and the book has no font of its own (`book_has_font`). It
    /// shows once for a script, and never after "Not now".
    pub fn reader_offer(
        &self,
        book_language: Option<&str>,
        book_has_font: bool,
    ) -> Option<ReaderOffer> {
        if book_has_font {
            return None;
        }
        let script = script_of_book(book_language?)?;
        if let Some((share, progress)) = self.progress(script) {
            return Some(ReaderOffer {
                script,
                text: text!(
                    "languages-reader-downloading",
                    script = script_name(script),
                    progress = progress
                ),
                progress: Some(share),
            });
        }
        if self.font_in_use(script) != FontInUse::Missing {
            return None;
        }
        let closed = self
            .setting
            .as_ref()
            .is_some_and(|s| s.offers_closed.iter().any(|l| l == script.language()));
        if closed || self.reader_offers.contains(&script) {
            return None;
        }
        Some(ReaderOffer {
            script,
            text: text!(
                "languages-reader-offer",
                script = script_name(script),
                size = self.size_of(script)
            ),
            progress: None,
        })
    }

    /// "Not now" of the offer in the reader: it does not show again for the script.
    pub fn close_reader_offer(&mut self, script: Script) -> String {
        if !self.reader_offers.contains(&script) {
            self.reader_offers.push(script);
        }
        self.close_offer(script.language());
        script.language().to_owned()
    }

    /// The families that draw the scripts after a face of the UI (`serif` false) or of the
    /// serif text, in their order: the script of the language of the app first, so that a
    /// character that two scripts share takes the forms of that language. `names` gives the
    /// family of the small font of the names of the languages of each script, which draws
    /// when the script has no other font. `language` is the language of the app.
    pub fn fallbacks(
        &self,
        language: &str,
        serif: bool,
        names: impl Fn(Script) -> &'static str,
    ) -> Vec<String> {
        let first = Script::of_language(language);
        let mut order: Vec<Script> = first.into_iter().collect();
        order.extend(Script::ALL.into_iter().filter(|s| Some(*s) != first));
        let mut families = Vec::new();
        for script in order {
            match self.font_in_use(script) {
                FontInUse::System(family) => families.push(family),
                FontInUse::Readwyn => {
                    let font = self.font(script);
                    let own = font.map(|f| {
                        if serif && !f.serif_families.is_empty() {
                            f.serif_families.clone()
                        } else {
                            f.families.clone()
                        }
                    });
                    families.extend(own.unwrap_or_default());
                }
                FontInUse::Missing => {}
            }
        }
        for script in Script::ALL {
            families.push(names(script).to_owned());
        }
        families
    }
}

fn share(done: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    let share = (done as f64 / total as f64).clamp(0.0, 1.0);
    ((share * 100.0).round() / 100.0) as f32
}

/// A label of a button that the UI keeps as `&'static str`. The labels are few: one for
/// each language of an offer.
fn leak(text: String) -> &'static str {
    use std::sync::Mutex;
    static MADE: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(found) = made.iter().find(|m| **m == text) {
        return found;
    }
    let leaked: &'static str = Box::leak(text.into_boxed_str());
    made.push(leaked);
    leaked
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
