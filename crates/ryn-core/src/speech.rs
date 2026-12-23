use ryn_api::{ApiResult, BookDetail, BookId, BookVoice, LibraryId, WordBook};
use ryn_formats::EmbeddedMetadata;
use ryn_speech::variety;
use ryn_store::Event;

use ryn_host::voice::language_code;
pub(crate) use ryn_host::voice::voice_event;

use crate::{Core, store_error};

impl Core {
    pub(crate) fn speak_text(&self, text: &str, book: Option<&WordBook>) -> ApiResult<()> {
        let tag = book.and_then(|book| self.speech_tag(book));
        self.speak_tag(text, tag.as_deref());
        Ok(())
    }

    pub fn speak_tag(&self, text: &str, tag: Option<&str>) {
        if let Some(tag) = tag {
            let curated = ryn_tts::catalog::voice(tag);
            let language = curated.map_or(tag, |v| v.tag);
            let book_voice = BookVoice {
                automatic: language.contains(['-', '_']).then(|| language.to_owned()),
                source: None,
                chosen: curated.map(|v| v.id.to_owned()),
            };
            if let Ok(true) =
                self.listening
                    .speak_term_with_voice(self, text, Some(language), Some(&book_voice))
            {
                return;
            }
            self.speech.speak(text, Some(language));
            return;
        }
        self.speech.speak(text, None);
    }

    pub(crate) fn stop_term_speech(&self) {
        self.speech.stop();
        self.listening.stop_voice_speech();
    }

    pub fn book_speech_tag(&self, book: &WordBook) -> Option<String> {
        self.speech_tag(book)
    }

    fn speech_tag(&self, book: &WordBook) -> Option<String> {
        let voice = self.ensure_voice(&book.library, book.book, false).ok()?;
        let language = self.book_language(book);
        let speaks = |tag: &str| {
            let tag = ryn_tts::catalog::voice(tag).map_or(tag, |v| v.tag);
            language
                .as_deref()
                .is_none_or(|l| ryn_speech::same_language(tag, l))
        };
        match voice.effective() {
            Some(tag) if speaks(tag) => Some(tag.to_owned()),
            _ => language,
        }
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

    fn book_language(&self, book: &WordBook) -> Option<String> {
        let row = self
            .with_store(&book.library, |store| {
                store
                    .cache()
                    .book_row(book.book, store.blobs())
                    .map_err(store_error)
            })
            .ok()??;
        let language = row.languages.into_iter().next()?;
        Some(language_code(&language))
    }

    pub(crate) fn voice_varieties(&self, language: &str) -> Vec<String> {
        let code = language_code(language.split(['-', '_']).next().unwrap_or(language));
        self.speech.varieties(&code)
    }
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
