use crate::*;

impl DictionaryCalls for Core {
    fn look_up(&self, paragraph: &str, position: u32) -> ApiResult<Option<ryn_api::Lookup>> {
        self.as_words()
            .look_up_text(paragraph, position as usize, None)
    }

    fn look_up_in(
        &self,
        paragraph: &str,
        position: u32,
        source: &str,
    ) -> ApiResult<Option<ryn_api::Lookup>> {
        self.as_words()
            .look_up_text(paragraph, position as usize, Some(source))
    }

    fn dictionaries(&self) -> ApiResult<Vec<ryn_api::DictionaryInfo>> {
        self.as_words().dictionary_list()
    }

    fn set_dictionary_order(&self, names: &[String]) -> ApiResult<()> {
        self.as_words().set_order_of_dictionaries(names)
    }

    fn download_dictionary(&self, name: &str) -> ApiResult<()> {
        self.as_words().start_dictionary_download(name)
    }

    fn stop_dictionary_download(&self, name: &str) -> ApiResult<()> {
        self.as_words().stop_dictionary(name)
    }

    fn remove_dictionary(&self, name: &str) -> ApiResult<()> {
        self.as_words().remove_dictionary_data(name)
    }

    fn speak(&self, text: &str, book: Option<&ryn_api::WordBook>) -> ApiResult<()> {
        self.speak_text(text, book)
    }

    fn stop_speaking(&self) -> ApiResult<()> {
        self.stop_term_speech();
        Ok(())
    }

    fn book_voice(&self, library: &LibraryId, book: BookId) -> ApiResult<ryn_api::BookVoice> {
        self.ensure_voice(library, book, false)
    }

    fn voices(&self, language: &str) -> ApiResult<Vec<String>> {
        Ok(self.voice_varieties(language))
    }

    fn speak_settings(&self, languages: &[String]) -> ApiResult<ryn_api::SpeakSettings> {
        Ok(self.listening.speak_settings_of(self, languages))
    }

    fn add_speak_language(&self, language: &str) -> ApiResult<()> {
        self.listening.add_language_to_speak(self, language)
    }

    fn set_language_voice(&self, language: &str, voice: Option<&str>) -> ApiResult<()> {
        self.listening.set_voice_of_language(self, language, voice)
    }

    fn download_voice_pack(&self, pack: &str) -> ApiResult<()> {
        self.listening.start_pack_download(self, pack)
    }

    fn stop_voice_pack_download(&self, pack: &str) -> ApiResult<()> {
        self.listening.stop_pack_download(pack)
    }

    fn remove_voice_pack(&self, pack: &str) -> ApiResult<()> {
        self.listening.remove_pack(self, pack)
    }

    fn play_voice_sample(&self, voice: &str) -> ApiResult<()> {
        self.listening
            .play_sample(self, &self.begin_speech(), voice)
    }

    fn ready_voices(&self, language: &str) -> ApiResult<Vec<ryn_api::VoiceOption>> {
        Ok(self.listening.ready_voice_options(self, language))
    }

    fn listen(&self, request: &ryn_api::ListenRequest) -> ApiResult<ryn_api::ListenStart> {
        self.listening.begin_start(request.listening);
        let fetch = self.local_fetch(&request.source)?;
        let (voice, file) = match &request.source {
            ryn_api::ListenSource::Book { library, book } => (
                self.book_language_and_voice(library, *book).1.ok(),
                self.book(library, *book)
                    .ok()
                    .and_then(|detail| detail.reading_epub().map(|f| f.path.clone())),
            ),
            ryn_api::ListenSource::File(file) => (None, self.as_reading().open_file_epub(*file)),
        };
        self.listen_with(request, fetch, voice, file.as_deref())
    }

    fn listen_state(&self) -> ApiResult<ryn_api::ListenState> {
        Ok(self.listening.listen_state_now())
    }

    fn listen_control(
        &self,
        turn: ryn_api::ListenTurn,
        control: &ryn_api::ListenControl,
    ) -> ApiResult<()> {
        self.listening.control_listening(self, turn, control)
    }

    fn audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<ryn_api::AudiobookState> {
        let (language, voice) = self.book_language_and_voice(library, book);
        // An audiobook shows also if its book cannot be read.
        let (language, voice) = (language.ok().flatten(), voice.ok());
        Ok(self.listening.audiobook_state_with(
            self,
            library,
            book,
            language.as_deref(),
            voice.as_ref(),
        ))
    }

    fn create_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        let ticket = self.listening.begin_creation(self, library, book);
        let fetch = self.local_fetch(&ryn_api::ListenSource::Book {
            library: library.clone(),
            book,
        })?;
        let (language, voice) = self.book_language_and_voice(library, book);
        self.create_audiobook_with(ticket, fetch, language?.as_deref(), Some(&voice?))
    }

    fn stop_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.listening.stop_audiobook_of(self, library, book);
        Ok(())
    }

    fn remove_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.listening.remove_audiobook_of(self, library, book)
    }
}
