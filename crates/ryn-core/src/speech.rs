use ryn_api::listen::is_voice_id;
use ryn_api::{ApiResult, BookDetail, BookId, BookVoice, LibraryId, WordBook};
use ryn_formats::EmbeddedMetadata;
use ryn_speech::variety;
use ryn_store::Event;

use ryn_host::voice::language_code;
pub(crate) use ryn_host::voice::voice_event;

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

    /// Speaks `text` on this computer for a book in `language` with the voice `voice`: both
    /// come from the server of the book.
    ///
    /// The downloaded voice that listening takes for the book speaks first. If no voice of
    /// the language is ready, the system speech speaks.
    pub fn speak_in_voice(&self, text: &str, language: Option<&str>, voice: &BookVoice) {
        let language = language.map(language_code);
        let chosen = voice.chosen.as_deref();
        let system = speech_tag(
            &BookVoice {
                chosen: chosen.filter(|id| !is_voice_id(id)).map(str::to_owned),
                ..voice.clone()
            },
            language.as_deref(),
        );
        let spoken = language
            .as_deref()
            .or_else(|| Some(ryn_tts::catalog::voice(chosen?)?.tag))
            .or(system.as_deref());
        if spoken.is_some()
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

    /// The answer of `Call::SpeechTag`, which only an app of an earlier build with the same
    /// `PROTOCOL` asks for. `None` for a book or a library that does not exist.
    pub fn book_speech_tag(&self, book: &WordBook) -> Option<String> {
        let (language, voice) = self.book_language_and_voice(&book.library, book.book);
        let language = language.ok().flatten().map(|l| language_code(&l));
        speech_tag(&voice.ok()?, language.as_deref())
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
        let event = detect(&detail);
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

/// The BCP 47 tag that the speech of a book asks for: its chosen or automatic voice if that
/// is of the book's language, else the language.
fn speech_tag(voice: &BookVoice, language: Option<&str>) -> Option<String> {
    let speaks = |tag: &str| {
        let tag = ryn_tts::catalog::voice(tag).map_or(tag, |v| v.tag);
        language.is_none_or(|l| ryn_speech::same_language(tag, l))
    };
    let tag = voice.effective().filter(|tag| speaks(tag));
    tag.or(language).map(str::to_owned)
}

pub(crate) fn detect(detail: &BookDetail) -> Event {
    let book = detail.row.id;
    let language = detail.row.languages.first().map(String::as_str);
    let isbn = detail.identifiers.get("isbn");
    let Ok((format, path)) = ryn_add::books::text_file(detail) else {
        return voice_event(book, language, isbn, &EmbeddedMetadata::default(), "");
    };
    let metadata = ryn_formats::read_metadata(&path, format).unwrap_or_default();
    let text = ryn_formats::extract_text(&path, format).unwrap_or_default();
    voice_event(book, language, isbn, &metadata, &text)
}
