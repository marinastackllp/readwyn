use ryn_api::listen::is_voice_id;
use ryn_api::{ApiResult, BookDetail, BookId, BookVoice, LibraryId, WordBook};
use ryn_speech::{Turn, variety};
use ryn_store::Event;

use ryn_host::voice::{detect_later, language_code};

use crate::listening::speech_tag;
use crate::{Core, store_error};

impl Core {
    pub(crate) fn speak_text(&self, text: &str, book: Option<&WordBook>) -> ApiResult<()> {
        let turn = self.begin_speech();
        let (language, voice) = match book {
            Some(book) => self.book_language_and_voice(&book.library, book.book),
            None => (Ok(None), Ok(BookVoice::default())),
        };
        let language = language.ok().flatten();
        self.speak_in_voice(&turn, text, language.as_deref(), &voice.unwrap_or_default());
        Ok(())
    }

    /// `language` and `voice` come from the server of the book.
    pub fn speak_in_voice(
        &self,
        turn: &Turn<'_>,
        text: &str,
        language: Option<&str>,
        voice: &BookVoice,
    ) {
        let language = language.map(language_code);
        let language = language.as_deref();
        let chosen = voice.chosen.as_deref();
        let system_voice = chosen.filter(|id| !is_voice_id(id));
        let system = speech_tag(system_voice.or(voice.automatic.as_deref()), language);
        let spoken = language
            .or_else(|| Some(ryn_tts::catalog::voice(chosen?)?.tag))
            .or(system.as_deref());
        if system_voice.is_none()
            && spoken.is_some()
            && let Ok(true) =
                self.listening
                    .speak_term_with_voice(self, turn, text, spoken, Some(voice))
        {
            return;
        }
        turn.speak(text, system.as_deref());
    }

    pub fn begin_speech(&self) -> Turn<'_> {
        self.listening.begin_speech()
    }

    pub(crate) fn stop_term_speech(&self) {
        self.listening.stop_term_speech();
    }

    pub(crate) fn ensure_voice(
        &self,
        library: &LibraryId,
        book: BookId,
        force: bool,
    ) -> ApiResult<BookVoice> {
        let (detail, rules) = self.with_store(library, |store| {
            let detail = Core::detail(store, book)?;
            let rules = store.cache().voice_rules(book).map_err(store_error)?;
            Ok((detail, rules))
        })?;
        if !force && rules.is_some_and(|r| r >= variety::RULES) {
            return Ok(detail.voice);
        }
        let event = match detect(&detail) {
            Ok(event) => event,
            Err(_) if force => detect_later(&detail),
            Err(_) => return Ok(detail.voice),
        };
        self.with_store(library, |store| {
            ryn_host::store::append(store, vec![event])?;
            Ok(Core::detail(store, book)?.voice)
        })
    }

    pub(crate) fn voice_varieties(&self, language: &str) -> Vec<String> {
        let code = language_code(language.split(['-', '_']).next().unwrap_or(language));
        self.listening.varieties(&code)
    }
}

fn detect(detail: &BookDetail) -> ApiResult<Event> {
    ryn_host::voice::detect(detail, ryn_add::books::text_file(detail).ok())
}

/// None: the events change no language.
pub(crate) fn voice_after(mut detail: BookDetail, events: &[Event]) -> Option<Event> {
    let languages = events.iter().find_map(|event| match event {
        Event::LanguagesSet { languages, .. } => Some(languages.clone()),
        _ => None,
    })?;
    detail.row.languages = languages;
    for event in events {
        if let Event::IdentifierSet { scheme, value, .. } = event {
            match value.clone() {
                Some(value) => detail.identifiers.insert(scheme.clone(), value),
                None => detail.identifiers.remove(scheme),
            };
        }
    }
    Some(detect_again(&detail))
}

pub(crate) fn detect_again(detail: &BookDetail) -> Event {
    detect(detail).unwrap_or_else(|_| detect_later(detail))
}
