use std::path::Path;
use std::sync::Arc;

use ryn_api::{ApiResult, BookId, BookVoice, LibraryId, ListenRequest, ListenSource, ListenStart};
use ryn_tts::output::Output;

use crate::Core;
use crate::listening::{CreationTicket, Fetch, Listening, StartTicket, VoiceMaker};

impl Core {
    pub fn local_fetch(&self, source: &ListenSource) -> ApiResult<Fetch> {
        Ok(Arc::new(self.as_reading().chapters_of(source)?))
    }

    pub fn book_language_and_voice(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> (ApiResult<Option<String>>, ApiResult<BookVoice>) {
        let language = self.with_store(library, |store| {
            Ok(store
                .cache()
                .book_row(book, store.blobs())
                .map_err(crate::store_error)?
                .and_then(|row| row.languages.into_iter().next()))
        });
        (language, self.ensure_voice(library, book, false))
    }

    pub fn set_listening_parts(&self, output: Arc<dyn Output>, maker: VoiceMaker) {
        self.listening.set_listening_parts(output, maker)
    }

    pub fn listen_with(
        &self,
        ticket: StartTicket,
        request: &ListenRequest,
        fetch: Fetch,
        book_voice: Option<BookVoice>,
        book_file: Option<&Path>,
    ) -> ApiResult<ListenStart> {
        self.listening
            .listen_with(self, ticket, request, fetch, book_voice, book_file)
    }

    pub fn listening(&self) -> &Listening {
        &self.listening
    }

    /// Give `language` and `book_voice` only as read, never `None` for an error: another voice
    /// removes the audio of a stopped run.
    pub fn create_audiobook_with(
        &self,
        ticket: CreationTicket,
        fetch: Fetch,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> ApiResult<()> {
        self.listening
            .create_audiobook_with(self, ticket, fetch, language, book_voice)
    }
}

#[cfg(test)]
#[path = "listening_speed_tests.rs"]
mod speed_tests;
