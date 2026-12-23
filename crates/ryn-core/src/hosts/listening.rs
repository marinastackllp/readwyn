use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, AudiobookState, BookId, BookVoice, LibraryId, ListenRequest, ListenSource,
    ListenStart,
};
use ryn_tts::output::Output;

use crate::Core;
use crate::listening::{Fetch, VoiceMaker};

fn doc_fetch(doc: Arc<Mutex<ryn_reader::ReaderDoc>>) -> Fetch {
    Arc::new(move |index| {
        let doc = doc.lock();
        if index as usize >= doc.chapters().len() {
            return Ok(None);
        }
        doc.chapter(index as usize)
            .map(Some)
            .map_err(|e| ApiError::other(e.to_string()))
    })
}

impl Core {
    pub fn local_fetch(&self, source: &ListenSource) -> ApiResult<Fetch> {
        match source {
            ListenSource::Book { library, book } => {
                let (doc, _) = self.as_reading().open_doc(library, *book)?;
                Ok(doc_fetch(doc))
            }
            ListenSource::File(file) => Ok(doc_fetch(self.as_reading().open_doc_of(*file)?)),
        }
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
        request: &ListenRequest,
        fetch: Fetch,
        book_voice: Option<BookVoice>,
        book_file: Option<&Path>,
    ) -> ApiResult<ListenStart> {
        self.listening
            .listen_with(self, request, fetch, book_voice, book_file)
    }

    pub fn audiobook_state_with(
        &self,
        library: &LibraryId,
        book: BookId,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> AudiobookState {
        self.listening
            .audiobook_state_with(self, library, book, language, book_voice)
    }

    /// Give `language` and `book_voice` only as read, never `None` for an error: another voice
    /// removes the audio of a stopped run.
    pub fn create_audiobook_with(
        &self,
        library: &LibraryId,
        book: BookId,
        fetch: Fetch,
        language: Option<&str>,
        book_voice: Option<&BookVoice>,
    ) -> ApiResult<()> {
        self.listening
            .create_audiobook_with(self, library, book, fetch, language, book_voice)
    }
}

#[cfg(test)]
#[path = "listening_speed_tests.rs"]
mod speed_tests;
