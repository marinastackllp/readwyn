//! The glue of `ryn-listening`: the `pub` methods of `Core` that forward to
//! `ryn_listening::Listening`, and the fetch of the chapters of a book of this computer,
//! which opens the book.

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

/// The chapters of an open book document.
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
    /// The chapters of a book of this computer's libraries, or of a file that is open.
    pub fn local_fetch(&self, source: &ListenSource) -> ApiResult<Fetch> {
        match source {
            ListenSource::Book { library, book } => {
                let (doc, _) = self.as_reading().open_doc(library, *book)?;
                Ok(doc_fetch(doc))
            }
            ListenSource::File(file) => Ok(doc_fetch(self.as_reading().open_doc_of(*file)?)),
        }
    }

    /// The first language (`None` for a book without a language) and the voice of a book of
    /// this computer's libraries. Create audiobook needs both: an error is not a book without
    /// a language or a voice.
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

    // The `pub` forwarders to `ryn-listening`.

    /// Replaces the sound output and the maker of the voices: for tests.
    pub fn set_listening_parts(&self, output: Arc<dyn Output>, maker: VoiceMaker) {
        self.listening.set_listening_parts(output, maker)
    }

    /// Starts to read a book aloud (`Listening::listen_with`).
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

    /// The audiobook of a book, with the voice that Create audiobook would use.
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

    /// Starts Create audiobook for a book whose chapters `fetch` gives. The audio of a
    /// stopped run in another voice than `language` and `book_voice` give goes first, so the
    /// caller gives them only as it read them, never in place of an error.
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
