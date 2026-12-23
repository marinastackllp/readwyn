use ryn_api::listen::is_voice_id;
use ryn_api::{ApiResult, BookDetail, BookId, BookVoice, LibraryId, WordBook};
use ryn_speech::variety;
use ryn_store::Event;

use ryn_host::voice::{detect_later, language_code};

use crate::{Core, store_error};

impl Core {
    pub(crate) fn speak_text(&self, text: &str, book: Option<&WordBook>) -> ApiResult<()> {
        let (language, voice) = match book {
            Some(book) => self.book_language_and_voice(&book.library, book.book),
            None => (Ok(None), Ok(BookVoice::default())),
        };
        let language = language.ok().flatten();
        self.speak_in_voice(text, language.as_deref(), &voice.unwrap_or_default());
        Ok(())
    }

    /// `language` and `voice` come from the server of the book.
    pub fn speak_in_voice(&self, text: &str, language: Option<&str>, voice: &BookVoice) {
        let language = language.map(language_code);
        let chosen = voice.chosen.as_deref();
        let system_voice = chosen.filter(|id| !is_voice_id(id));
        let system = speech_tag(
            system_voice.or(voice.automatic.as_deref()),
            language.as_deref(),
        );
        let spoken = language
            .as_deref()
            .or_else(|| Some(ryn_tts::catalog::voice(chosen?)?.tag))
            .or(system.as_deref());
        if system_voice.is_none()
            && spoken.is_some()
            && let Ok(true) = self
                .listening
                .speak_term_with_voice(self, text, spoken, Some(voice))
        {
            return;
        }
        self.speech.speak(text, system.as_deref());
    }

    pub(crate) fn stop_term_speech(&self) {
        self.speech.stop();
        self.listening.stop_voice_speech();
    }

    /// Only an app of an earlier build with the same `PROTOCOL` asks for it.
    pub fn book_speech_tag(&self, book: &WordBook) -> Option<String> {
        let (language, voice) = self.book_language_and_voice(&book.library, book.book);
        let language = language.ok().flatten().map(|l| language_code(&l));
        speech_tag(voice.ok()?.effective(), language.as_deref())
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
        self.speech.varieties(&code)
    }
}

fn speech_tag(voice: Option<&str>, language: Option<&str>) -> Option<String> {
    let speaks = |tag: &str| {
        let tag = ryn_tts::catalog::voice(tag).map_or(tag, |v| v.tag);
        language.is_none_or(|l| ryn_speech::same_language(tag, l))
    };
    let tag = voice.filter(|tag| speaks(tag));
    tag.or(language).map(str::to_owned)
}

fn detect(detail: &BookDetail) -> ApiResult<Event> {
    ryn_host::voice::detect(detail, ryn_add::books::text_file(detail).ok())
}

pub(crate) fn detect_again(detail: &BookDetail) -> Event {
    detect(detail).unwrap_or_else(|_| detect_later(detail))
}
