pub mod actions;

use ryn_api::{DictionaryState, LanguageSetting, Script, ScriptFont, ScriptFontUse};
use ryn_text::text;

use crate::asks::Asks;

const ORDER: [&str; 13] = [
    "en", "ta", "de", "fr", "es", "ja", "zh-Hans", "zh-Hant", "nl", "it", "pt-BR", "ko", "pl",
];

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

pub fn script_name(script: Script) -> &'static str {
    match script {
        Script::Tamil => text!("languages-script-tamil"),
        Script::Japanese => text!("languages-script-japanese"),
        Script::SimplifiedChinese => text!("languages-script-simplified-chinese"),
        Script::TraditionalChinese => text!("languages-script-traditional-chinese"),
        Script::Korean => text!("languages-script-korean"),
    }
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontInUse {
    System(String),
    Readwyn,
    Missing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LanguageRow {
    pub language: Option<String>,
    pub name: String,
    pub line: Option<String>,
    pub progress: Option<f32>,
    pub chosen: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FontAction {
    Download(String),
    Progress(f32, String),
    Failed(String),
    Downloaded { choice: Option<ScriptFontUse> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct FontRow {
    pub script: Script,
    pub own_name: String,
    pub name: &'static str,
    pub in_use: String,
    pub action: FontAction,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OfferStep {
    Offer,
    Downloading(f32),
    Ready,
    Failed(String),
}

/// The core gives the reason in the language of the app, and the offer shows in the language that
/// it offers.
fn reason_in(language: &str, reason: String) -> String {
    macro_rules! messages {
        ($($id:literal),+ $(,)?) => {{
            debug_assert!([$($id),+].into_iter().all(ryn_text::draws_before_font));
            [$((ryn_text::text!($id), ryn_text::text_in!(language, $id))),+]
        }};
    }
    let whole = messages![
        "core-download-not-expected",
        "core-download-cannot-start",
        "core-script-font-gone",
        "fault-disk-full",
        "fault-disk-error",
        "fault-no-access",
        "fault-read-only",
        "fault-folder-gone",
        "fault-file-gone",
        "fault-file-in-use",
        "fault-low-memory",
        "fault-file-failed",
        "fault-network-lost",
        "fault-network-slow",
        "fault-network-offline",
        "fault-network-portal",
        "fault-device-gone",
        "fault-device-read-only",
        "fault-device-unreadable",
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

#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    pub language: String,
    pub script: Script,
    pub step: OfferStep,
    pub text: String,
    pub main: Option<&'static str>,
    pub not_now: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReaderOffer {
    pub script: Script,
    pub text: String,
    pub progress: Option<f32>,
    pub failed: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveQuestion {
    pub script: Script,
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct LanguagesState {
    pub setting: Option<LanguageSetting>,
    pub fonts: Vec<ScriptFont>,
    pub system_fonts: Vec<(Script, Option<String>)>,
    /// The scripts whose offer in the reader the user closed with "Not now".
    pub reader_offers: Vec<Script>,
    pub question: Option<RemoveQuestion>,
    pub finished: Option<Script>,
    pub loads_asked: Asks,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooseRequest {
    pub language: Option<String>,
    pub download: Option<Script>,
}

impl LanguagesState {
    pub fn load(&mut self) -> u64 {
        self.loads_asked.ask()
    }

    pub fn apply_load(&mut self, counter: u64, reply: (LanguageSetting, Vec<ScriptFont>)) {
        if !self.loads_asked.is_latest(counter) {
            return;
        }
        let (setting, fonts) = reply;
        let ready = |script| fonts.iter().any(|f| f.script == script && f.ready);
        let started = fonts
            .iter()
            .any(|f| in_progress(&f.download) && self.downloading(f.script).is_none());
        let ended = Script::ALL
            .into_iter()
            .find(|script| ready(*script) && self.downloading(*script).is_some());
        self.finished = ended.or(self.finished.filter(|script| ready(*script) && !started));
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
        self.font(script)
            .map(|f| &f.download)
            .filter(|d| in_progress(d))
    }

    fn failed(&self, script: Script) -> Option<String> {
        match &self.font(script)?.download {
            DictionaryState::Failed { message } => Some(message.clone()),
            _ => None,
        }
    }

    pub fn any_download(&self) -> bool {
        Script::ALL
            .into_iter()
            .any(|script| self.downloading(script).is_some())
    }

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

    pub fn drawable(&self, language: &str) -> bool {
        Script::of_language(language)
            .is_none_or(|script| self.font_in_use(script) != FontInUse::Missing)
    }

    fn size_of(&self, script: Script) -> String {
        ryn_api::server::size_label(self.font(script).map_or(0, |f| f.size))
    }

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

    fn font_line(&self, language: &str) -> (Option<String>, Option<f32>) {
        let Some(script) = Script::of_language(language) else {
            return (None, None);
        };
        if let Some((share, progress)) = self.progress(script) {
            let line = text!("languages-font-downloading", progress = progress);
            return (Some(line), Some(share));
        }
        let missing = !self.drawable(language);
        let line = missing.then(|| text!("languages-needs-font", size = self.size_of(script)));
        (line, None)
    }

    pub fn choices(&self, available: &[&str]) -> Vec<LanguageRow> {
        let chosen = self.setting.as_ref().and_then(|s| s.chosen.clone());
        let system = self.system_language(available);
        let (font_line, progress) = self.font_line(&system);
        let mut rows = vec![LanguageRow {
            language: None,
            name: text!("languages-same-as-system").to_owned(),
            line: Some(font_line.unwrap_or_else(|| {
                text!("languages-system-now", language = language_name(&system))
            })),
            progress,
            chosen: chosen.is_none(),
        }];
        let mut languages: Vec<&str> = ORDER
            .iter()
            .copied()
            .filter(|l| available.contains(l))
            .collect();
        languages.extend(available.iter().copied().filter(|l| !ORDER.contains(l)));
        for language in languages {
            let (line, progress) = self.font_line(language);
            rows.push(LanguageRow {
                language: Some(language.to_owned()),
                name: language_name(language),
                line,
                progress,
                chosen: chosen.as_deref() == Some(language),
            });
        }
        rows
    }

    pub fn choose(&mut self, language: Option<String>, available: &[&str]) -> ChooseRequest {
        let wanted = match &language {
            Some(language) => language.clone(),
            None => self.system_language(available),
        };
        let download = Script::of_language(&wanted)
            .filter(|script| self.font_in_use(*script) == FontInUse::Missing)
            .filter(|script| self.downloading(*script).is_none());
        if let Some(setting) = self.setting.as_mut() {
            setting.chosen = language.clone();
        }
        ChooseRequest { language, download }
    }

    fn next_language(&self, available: &[&str]) -> String {
        match self.setting.as_ref().and_then(|s| s.chosen.clone()) {
            Some(language) => language,
            None => self.system_language(available),
        }
    }

    pub fn restart_shown(&self, language: &str, available: &[&str]) -> bool {
        if self.setting.is_none() {
            return false;
        }
        let next = self.next_language(available);
        next != language && self.drawable(&next)
    }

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
            .map(|script| text!("languages-font-ready-spoken", script = script_name(script)))
    }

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
                let failed = self.failed(script);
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

    pub fn ask_remove(
        &mut self,
        script: Script,
        language: &str,
        available: &[&str],
        system: &str,
    ) -> Option<RemoveQuestion> {
        if Script::of_language(language) != Some(script) || self.system_font(script).is_some() {
            return None;
        }
        let next = self.next_language(available);
        let next_draws = Script::of_language(&next) != Some(script) && self.drawable(&next);
        let message = if next_draws && next != ryn_text::DEFAULT_LANGUAGE {
            text!(
                "languages-remove-message-next",
                language = language_name(language),
                next = language_name(&next),
                system = system
            )
        } else {
            text!(
                "languages-remove-message",
                language = language_name(language),
                system = system
            )
        };
        let question = RemoveQuestion {
            script,
            title: text!("languages-remove-title", script = script_name(script)),
            message,
        };
        self.question = Some(question.clone());
        Some(question)
    }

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
        let failed = self.failed(script);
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
        } else if setting.offers_closed.iter().any(|l| l == wanted) {
            return None;
        } else if let Some(reason) = failed {
            (
                OfferStep::Failed(reason.clone()),
                reason_in(wanted, reason),
                Some(ryn_text::text_in!(wanted, "languages-offer-retry")),
                Some(ryn_text::text_in!(wanted, "languages-offer-not-now")),
            )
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

    pub fn close_offer(&mut self, language: &str) {
        if let Some(setting) = self.setting.as_mut()
            && !setting.offers_closed.iter().any(|l| l == language)
        {
            setting.offers_closed.push(language.to_owned());
        }
    }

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
                failed: None,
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
            failed: self.failed(script),
        })
    }

    pub fn close_reader_offer(&mut self, script: Script) -> String {
        if !self.reader_offers.contains(&script) {
            self.reader_offers.push(script);
        }
        self.close_offer(script.language());
        script.language().to_owned()
    }

    /// The script of the language of the app comes first: a character that two scripts share takes
    /// the forms of that language.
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

fn in_progress(download: &DictionaryState) -> bool {
    matches!(
        download,
        DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
    )
}

fn share(done: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    let share = (done as f64 / total as f64).clamp(0.0, 1.0);
    ((share * 100.0).round() / 100.0) as f32
}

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
