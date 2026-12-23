//! The state of the Notebook screen, and the words of its highlights and its words.

use std::collections::BTreeSet;
use std::path::PathBuf;

use ryn_api::{
    Annotation, ApiResult, BookDetail, BookId, BookRow, DictionaryInfo, DictionaryState,
    ExportFormat, HighlightColor, HighlightHits, LabelPlace, LibraryId, MyWords, NotebookCounts,
    PlacedHighlight, ReaderBook, ReadingPosition, Timestamp, WordBook,
};

use crate::asks::Asks;
use crate::book::highlights::ReaderLayoutPages;
use crate::format::short_date;
use crate::state::{NotebookView, Screen, ViewState};

pub use ryn_api::words::first_sense;

/// The request of `actions::load_words`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordsRequest {
    /// The book that the Words view shows. `None` shows every book.
    pub only: Option<WordBook>,
    pub query: String,
    /// The number of the load. The reply of an earlier load is stale.
    pub seq: u64,
}

/// The reply of `actions::load_words`: the terms, and if a dictionary is ready.
#[derive(Debug, Clone, PartialEq)]
pub struct WordsReply {
    pub words: MyWords,
    /// True if a dictionary is ready. Without one, no term has an entry, and each term
    /// says why (`notebook-no-dictionary`).
    pub dictionary_ready: bool,
}

/// True if a dictionary of `dictionaries` is ready. An empty list tells nothing: a backend
/// lists each dictionary that it can download also before the download.
pub fn dictionary_ready(dictionaries: &[DictionaryInfo]) -> bool {
    dictionaries.is_empty()
        || dictionaries
            .iter()
            .any(|d| d.state == DictionaryState::Ready)
}

/// What `NotebookState::apply_words` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordsApplied {
    /// The book of the Words view has no words now. The view shows every book, and the
    /// front end loads the words again.
    LoadAgain,
    /// The words show.
    Shown,
    /// A later load started: the reply changes nothing.
    Stale,
}

/// The request of `actions::speak`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechRequest {
    pub headword: String,
    /// The book whose language speaks the word. `None` is the system default voice.
    pub book: Option<WordBook>,
    /// The number of this speech. `ViewState::apply_word_speech_end` compares it.
    pub turn: u64,
}

/// What `NotebookState::begin_word_speech` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordSpeech {
    /// No word group has this index. Nothing changed.
    NoGroup,
    /// The group speaks. The front end stops the speech.
    Stop,
    /// The group starts to speak. The front end runs `actions::speak`.
    Speak(SpeechRequest),
}

/// What `ViewState::apply_word_speech_end` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordSpeechEnd {
    /// A newer speech or stop started. Nothing changed.
    Stale,
    /// The speech ended.
    Done,
    /// The speech failed. The toast has the error.
    Failed,
}

/// The request of `actions::remove_word_group`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveWordsRequest {
    pub terms: Vec<String>,
    /// True if the group speaks. The front end stops the speech before the call.
    pub speaks: bool,
    /// The headword of the group: after the remove, a screen reader says which word went.
    pub headword: String,
    /// The place of the group in the list. After the remove, the focus goes to the group
    /// that takes this place ([`NotebookState::group_after_remove`]).
    pub index: usize,
}

/// What the front end does after [`NotebookState::set_view`] or
/// [`NotebookState::select_words_book`], in the order of the fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordsFollowUp {
    /// The speech of the Words view stopped: the front end runs `actions::stop_speaking`.
    pub stop_speaking: bool,
    pub load_words: bool,
}

/// What [`ViewState::notebook_detail_reply`] says about the detail of a book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotebookDetailReply {
    /// The Notebook shows another book now. Nothing changes.
    Stale,
    /// The front end builds the highlights of the book if `build_highlights` is true, and
    /// then runs [`NotebookState::apply_detail`].
    Show { build_highlights: bool },
}

/// The request of `actions::select_notebook_book`: the book that the Notebook selects, its
/// library, and the number of the selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotebookSelect {
    pub library: LibraryId,
    pub book: BookId,
    pub seq: u64,
}

/// The request of `actions::load_notebook_books`: the library and the number of the load.
/// The reply of an earlier load is stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotebookBooksRequest {
    pub library: LibraryId,
    pub seq: u64,
}

/// The request of `actions::export_notebook_book`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub format: ExportFormat,
    pub pages: Option<ReaderLayoutPages>,
}

/// What `ViewState::begin_open_book_at` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenBookStart {
    /// No library is open. Nothing changed.
    NoLibrary,
    /// The book is not on this Mac and the other Mac is unreachable. The toast tells it.
    Away,
    /// The book is selected. The front end runs `actions::open_book_at` for this library.
    /// The reader takes `private` when it shows ([`ViewState::apply_prepared_reader`]).
    Open { library: LibraryId, private: bool },
}

/// What `HighlightSearch::apply_hits` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchApplied {
    /// A newer search started. Nothing changed.
    Stale,
    /// The hits show. With `select`, the front end selects that book, because the
    /// selected book has no hits.
    Shown { select: Option<BookId> },
}

/// The search of the highlights and notes of a library.
#[derive(Debug, Clone, Default)]
pub struct HighlightSearch {
    /// The query and the books with hits, after a search.
    pub hits: Option<(String, Vec<HighlightHits>)>,
    /// The highlights searches. An older reply changes nothing.
    pub asked: Asks,
}

impl HighlightSearch {
    pub fn results(&self) -> Option<&[HighlightHits]> {
        self.hits.as_ref().map(|(_, hits)| hits.as_slice())
    }

    pub fn shows(&self, book: BookId, id: &str) -> bool {
        self.results().is_none_or(|hits| {
            hits.iter()
                .filter(|h| h.book == book)
                .any(|h| h.annotations.iter().any(|a| a.id == id))
        })
    }

    /// Ends the search: every highlight shows again, and a reply of a search before is
    /// stale. A switch of the library ends it, because book IDs belong to one library.
    pub fn end(&mut self) {
        self.asked.end_all();
        self.hits = None;
    }

    /// Starts a search, and gives its number. An empty query shows every highlight
    /// again and gives `None`.
    pub fn begin(&mut self, query: &str) -> Option<u64> {
        let turn = self.asked.ask();
        if query.trim().is_empty() {
            self.hits = None;
            return None;
        }
        Some(turn)
    }

    /// Shows the reply of search `turn`. `current` is the book that the Notebook shows.
    pub fn apply_hits(
        &mut self,
        hits: Vec<HighlightHits>,
        query: String,
        turn: u64,
        current: Option<BookId>,
    ) -> SearchApplied {
        if !self.asked.is_latest(turn) {
            return SearchApplied::Stale;
        }
        let first = hits.first().map(|h| h.book);
        let keep = current.filter(|b| hits.iter().any(|h| h.book == *b));
        self.hits = Some((query, hits));
        SearchApplied::Shown {
            select: if keep.is_none() { first } else { None },
        }
    }

    /// [`Self::apply_hits`] for a search that ran again by itself. A book without hits that
    /// the user opened beside the hits stays.
    pub fn apply_hits_again(
        &mut self,
        hits: Vec<HighlightHits>,
        query: String,
        turn: u64,
        current: Option<BookId>,
    ) -> SearchApplied {
        let opened = self.results().is_some_and(|old| {
            !old.is_empty() && current.is_some_and(|book| old.iter().all(|h| h.book != book))
        });
        match self.apply_hits(hits, query, turn, current) {
            SearchApplied::Shown { .. } if opened => SearchApplied::Shown { select: None },
            applied => applied,
        }
    }
}

/// A row of the book list of the Highlights view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotebookBookRow<'a> {
    pub id: BookId,
    pub title: &'a str,
    pub thumb: Option<&'a PathBuf>,
    /// The line under the title: the counts of the book, or with a search, its matches.
    pub line: String,
}

#[derive(Debug, Clone, Default)]
pub struct NotebookState {
    pub books: Vec<BookRow>,
    pub book: Option<BookId>,
    pub detail: Option<BookDetail>,
    pub color: Option<HighlightColor>,
    pub view: NotebookView,
    pub counts: Option<NotebookCounts>,
    pub words: Option<MyWords>,
    pub words_book: Option<WordBook>,
    /// The word groups that show their full entry, by the key of their headword.
    pub open_words: BTreeSet<String>,
    /// The key of the headword whose word group speaks it.
    pub speaking_word: Option<String>,
    /// The speeches of the Words view. A speech that ends after a newer one started, or
    /// after a stop, changes nothing.
    pub speeches_asked: Asks,
    /// The search of the highlights and notes of the Highlights view.
    pub search: HighlightSearch,
    /// The text of the search of the Words view.
    pub words_query: String,
    /// What the Words view says to a screen reader after a remove, with its turn. A live
    /// status of the front end speaks it; each remove has a new turn.
    pub words_said: Option<(u64, String)>,
    /// The number of the last remove of the Words view.
    pub said_turn: u64,
    /// True after a load of the words found no ready dictionary.
    pub no_dictionary: bool,
    /// The loads of the Words view ([`WordsRequest::seq`]).
    pub(crate) words_asked: Asks,
    /// The loads of the books with highlights ([`NotebookBooksRequest::seq`]).
    pub(crate) books_asked: Asks,
    /// The selections of a book ([`NotebookState::begin_select_book`]).
    pub(crate) selects_asked: Asks,
}

impl NotebookState {
    pub fn total(&self) -> Option<u64> {
        self.counts.map(|c| u64::from(c.highlights))
    }

    pub fn toggle_notebook_color(&mut self, color: HighlightColor) {
        self.color = if self.color == Some(color) {
            None
        } else {
            Some(color)
        };
    }

    /// Opens the full entry of a word group, or closes it. If the group speaks, its speech
    /// stops: the result is true, and the front end runs `actions::stop_speaking`.
    pub fn toggle_word_group(&mut self, headword: &str) -> bool {
        let stop_speaking = self.word_speaks(headword) && self.stop_speech();
        let key = ryn_api::word_key(headword);
        if !self.open_words.remove(&key) {
            self.open_words.insert(key);
        }
        stop_speaking
    }

    /// Shows `view`. Leaving the Words view stops its speech, and the Words view loads its
    /// words.
    pub fn set_view(&mut self, view: NotebookView) -> WordsFollowUp {
        let stop_speaking = view != NotebookView::Words && self.stop_speech();
        self.view = view;
        // The words view that shows again does not say an old remove again.
        self.words_said = None;
        WordsFollowUp {
            stop_speaking,
            load_words: view == NotebookView::Words,
        }
    }

    /// Shows the words of `book` in the Words view, or of every book with `None`. The
    /// speech stops, and the words load again.
    pub fn select_words_book(&mut self, book: Option<WordBook>) -> WordsFollowUp {
        let stop_speaking = self.stop_speech();
        self.words_book = book;
        WordsFollowUp {
            stop_speaking,
            load_words: true,
        }
    }

    pub fn word_group_open(&self, headword: &str) -> bool {
        self.open_words.contains(&ryn_api::word_key(headword))
    }

    pub fn notebook_shows(&self, annotation: &Annotation) -> bool {
        self.color.is_none_or(|c| c == annotation.color)
    }

    /// True if the word group of `headword` speaks it.
    pub fn word_speaks(&self, headword: &str) -> bool {
        self.speaking_word.as_deref() == Some(ryn_api::word_key(headword).as_str())
    }

    /// A new load of the books with highlights of `library`. Every earlier load is stale.
    /// Without a library, nothing loads.
    pub fn books_request(&mut self, library: Option<LibraryId>) -> Option<NotebookBooksRequest> {
        let library = library?;
        Some(NotebookBooksRequest {
            library,
            seq: self.books_asked.ask(),
        })
    }

    /// Empties the Notebook for another library: book IDs belong to one library, so every
    /// load and selection that was asked before is stale.
    pub fn clear_library(&mut self) {
        self.books.clear();
        self.book = None;
        self.detail = None;
        self.search.end();
        self.books_asked.end_all();
        self.selects_asked.end_all();
    }

    /// Shows the books with highlights that `asked` loaded. Gives the book that the front
    /// end selects next: the current book, if it stays, else the first book. The current book
    /// loads again, because its highlights can have changed. An empty list clears the book
    /// and its detail. The reply of an earlier load changes nothing and gives `None`: after a
    /// switch of the library, its books are books of the library before.
    pub fn apply_books(
        &mut self,
        asked: &NotebookBooksRequest,
        rows: Vec<BookRow>,
    ) -> Option<BookId> {
        if !self.books_asked.is_latest(asked.seq) {
            return None;
        }
        self.books = rows;
        let keep = self.book.filter(|b| self.books.iter().any(|r| r.id == *b));
        let next = keep.or_else(|| self.books.first().map(|r| r.id));
        if next.is_none() {
            self.book = None;
            self.detail = None;
        }
        next
    }

    /// A new load of the words of the Words view, with the text of its search. Every
    /// earlier load is stale.
    pub fn words_request(&mut self) -> WordsRequest {
        WordsRequest {
            only: self.words_book.clone(),
            query: self.words_query.clone(),
            seq: self.words_asked.ask(),
        }
    }

    /// Shows the reply of highlights search `turn`. The current book is the book that the
    /// Notebook shows now.
    pub fn apply_hits(
        &mut self,
        hits: Vec<HighlightHits>,
        query: String,
        turn: u64,
    ) -> SearchApplied {
        self.search.apply_hits(hits, query, turn, self.book)
    }

    /// The number of rows of the book list: with a search, the books with hits; else the
    /// books with highlights.
    pub fn book_row_count(&self) -> usize {
        match self.search.results() {
            Some(hits) => hits.len(),
            None => self.books.len(),
        }
    }

    /// Row `index` of the book list. A book with hits takes its cover from the books with
    /// highlights.
    pub fn book_row(&self, index: usize) -> Option<NotebookBookRow<'_>> {
        match self.search.results() {
            Some(hits) => {
                let hit = hits.get(index)?;
                let thumb = self
                    .books
                    .iter()
                    .find(|r| r.id == hit.book)
                    .and_then(|r| r.thumb_path.as_ref());
                Some(NotebookBookRow {
                    id: hit.book,
                    title: hit.title.as_str(),
                    thumb,
                    line: super::matches_line(hit.annotations.len()),
                })
            }
            None => {
                let r = self.books.get(index)?;
                Some(NotebookBookRow {
                    id: r.id,
                    title: r.title.as_str(),
                    thumb: r.thumb_path.as_ref(),
                    line: super::book_line(r.highlights, r.notes),
                })
            }
        }
    }

    /// What the highlights section says when the search found no book. `None` without a
    /// search, or if the search has hits.
    pub fn no_hits(&self) -> Option<String> {
        match &self.search.hits {
            Some((query, hits)) if hits.is_empty() => Some(super::no_hits_text(query)),
            _ => None,
        }
    }

    /// Takes the reply of [`super::actions::load_words`] to `asked`: the terms, and if a
    /// dictionary is ready. A stale reply changes nothing.
    pub fn apply_words_reply(&mut self, asked: &WordsRequest, reply: WordsReply) -> WordsApplied {
        let applied = self.apply_words(asked, reply.words);
        if applied != WordsApplied::Stale {
            self.no_dictionary = !reply.dictionary_ready;
        }
        applied
    }

    /// The line of a term without an entry: no dictionary has the term, or no dictionary
    /// is ready.
    pub fn no_entry_text(&self) -> &'static str {
        if self.no_dictionary {
            ryn_text::text!("notebook-no-dictionary")
        } else {
            ryn_text::text!("notebook-no-entry")
        }
    }

    /// Takes the terms of the reply of [`super::actions::load_words`] to `asked`.
    pub fn apply_words(&mut self, asked: &WordsRequest, words: MyWords) -> WordsApplied {
        if !self.words_asked.is_latest(asked.seq) {
            return WordsApplied::Stale;
        }
        // A book whose last word went shows every book again.
        if let Some(book) = &self.words_book
            && !words.books.iter().any(|b| &b.book == book)
        {
            self.words_book = None;
            return WordsApplied::LoadAgain;
        }
        // The tab "My Words" counts the words of every book: after a remove or a save, it
        // follows the words that show.
        if let Some(counts) = &mut self.counts {
            counts.words = words.total;
        }
        self.words = Some(words);
        WordsApplied::Shown
    }

    /// Speaks the headword of word group `index`, or tells the front end to stop it if it
    /// speaks.
    pub fn begin_word_speech(&mut self, index: usize) -> WordSpeech {
        let Some(group) = self.words.as_ref().and_then(|w| w.groups.get(index)) else {
            return WordSpeech::NoGroup;
        };
        if self.word_speaks(&group.headword) {
            return WordSpeech::Stop;
        }
        let headword = group.headword.clone();
        let book = group.speech_book();
        self.speaking_word = Some(ryn_api::word_key(&headword));
        WordSpeech::Speak(SpeechRequest {
            headword,
            book,
            turn: self.speeches_asked.ask(),
        })
    }

    /// Ends the speech of the Words view. Returns false if no group speaks. If it returns
    /// true, the front end runs `actions::stop_speaking`.
    pub fn stop_speech(&mut self) -> bool {
        if self.speaking_word.take().is_none() {
            return false;
        }
        self.speeches_asked.end_all();
        true
    }

    pub fn remove_words_request(&self, index: usize) -> Option<RemoveWordsRequest> {
        let group = self.words.as_ref()?.groups.get(index)?;
        Some(RemoveWordsRequest {
            terms: group.terms.iter().map(|t| t.term.clone()).collect(),
            speaks: self.word_speaks(&group.headword),
            headword: group.headword.clone(),
            index,
        })
    }

    /// The remove of `removed` is done: the Words view says to a screen reader which word
    /// went. Gives the turn of what it says. The front end loads the words again.
    pub fn apply_remove_words(&mut self, removed: &RemoveWordsRequest) -> u64 {
        self.said_turn += 1;
        self.words_said = Some((
            self.said_turn,
            words_removed_text(&removed.headword, removed.terms.len()),
        ));
        self.said_turn
    }

    /// Ends what remove `turn` says. Returns false if a newer remove says something else,
    /// or nothing is said.
    pub fn clear_words_said(&mut self, turn: u64) -> bool {
        if self.words_said.as_ref().is_some_and(|(t, _)| *t == turn) {
            self.words_said = None;
            return true;
        }
        false
    }

    /// The word group that takes the focus after the remove of the group at `index`, once
    /// the words loaded again: the group that took its place, else the last group. `None`
    /// if no group stays.
    pub fn group_after_remove(&self, index: usize) -> Option<usize> {
        let count = self.words.as_ref().map_or(0, |w| w.groups.len());
        count.checked_sub(1).map(|last| index.min(last))
    }

    /// Selects `book`, and gives the request of its detail. It makes the replies of the
    /// earlier selections stale. Without a library, nothing changes and the result is
    /// `None`.
    pub fn begin_select_book(
        &mut self,
        book: BookId,
        library: Option<LibraryId>,
    ) -> Option<NotebookSelect> {
        let library = library?;
        self.book = Some(book);
        Some(NotebookSelect {
            library,
            book,
            seq: self.selects_asked.ask(),
        })
    }

    /// True if the reply of `asked` is current: it is for the book that the Notebook shows,
    /// it answers the last selection, and that selection read the book after the last change
    /// of its highlights.
    pub fn detail_is_current(&self, asked: &NotebookSelect) -> bool {
        self.book == Some(asked.book) && self.selects_asked.is_latest(asked.seq)
    }

    /// The highlights of `book` changed (a note, a delete, an Undo). A selection of the
    /// book that waits for its reply is stale: the backend can have read the book before
    /// the change.
    pub fn highlights_changed(&mut self, book: BookId) {
        if self.book == Some(book) {
            self.selects_asked.end_all();
        }
    }

    /// The selection `asked` did not load. The Notebook goes back to the book whose detail it
    /// has, if the list still has it, and gives that detail: the front end builds its
    /// highlights. `None` if nothing changes.
    pub fn apply_select_failed(&mut self, asked: &NotebookSelect) -> Option<&BookDetail> {
        if !self.detail_is_current(asked) {
            return None;
        }
        let books = &self.books;
        let before = self.detail.as_ref().filter(|detail| {
            detail.row.id != asked.book && books.iter().any(|row| row.id == detail.row.id)
        })?;
        self.book = Some(before.row.id);
        Some(before)
    }

    /// The detail of the book that the Notebook shows, if it loaded.
    pub fn shown_detail(&self) -> Option<&BookDetail> {
        self.detail
            .as_ref()
            .filter(|detail| self.book == Some(detail.row.id))
    }

    pub fn apply_detail(&mut self, detail: BookDetail) {
        self.detail = Some(detail);
    }
}

impl ViewState {
    pub fn notebook_export_request(&self, format: ExportFormat) -> Option<ExportRequest> {
        self.export_request(self.notebook.book?, format)
    }

    /// What the front end does with the detail of the selection `asked`. The highlights are
    /// built only while the Notebook shows.
    pub fn notebook_detail_reply(&self, asked: &NotebookSelect) -> NotebookDetailReply {
        if !self.notebook.detail_is_current(asked) {
            return NotebookDetailReply::Stale;
        }
        NotebookDetailReply::Show {
            build_highlights: self.screen == Screen::Notebook,
        }
    }

    /// Ends speech `turn` of the Words view. A speech that ends after a newer one started
    /// changes nothing.
    pub fn apply_word_speech_end(&mut self, result: ApiResult<()>, turn: u64) -> WordSpeechEnd {
        if !self.notebook.speeches_asked.is_latest(turn) {
            return WordSpeechEnd::Stale;
        }
        self.notebook.speaking_word = None;
        match result {
            Ok(()) => WordSpeechEnd::Done,
            Err(error) => {
                self.notices.error(error.message);
                WordSpeechEnd::Failed
            }
        }
    }

    /// Starts to open `book` from the Notebook. The front end stops the speech of the
    /// Words view after this method, and then opens the book.
    pub fn begin_open_book_at(&mut self, book: BookId) -> OpenBookStart {
        let Some(library) = self.library.current.clone() else {
            return OpenBookStart::NoLibrary;
        };
        if self.book_away(book) {
            self.notices.info(ryn_text::text!("notebook-not-offline"));
            return OpenBookStart::Away;
        }
        self.book.selected = Some(book);
        let private = self.reads_privately();
        self.book.private_reading = private;
        OpenBookStart::Open { library, private }
    }
}

/// Puts the reader of `book` at the annotation `at`, if the annotation has a place in the
/// book: where the reader places it, by `placed`, the highlights of the chapter of its
/// anchor (`ryn_api::notebook::place_in_book`). Else the reader starts where the user
/// stopped.
pub fn apply_open_at(book: &mut ReaderBook, at: Option<&Annotation>, placed: &[PlacedHighlight]) {
    if let Some(annotation) = at
        && let Some((chapter, offset)) = ryn_api::notebook::place_in_book(
            &book.chapters,
            &book.chapter_lengths,
            annotation,
            placed,
        )
        && let Some(name) = book.chapters.get(chapter as usize)
    {
        book.position = Some(ReadingPosition {
            chapter: name.clone(),
            offset,
        });
    }
}

/// The colour (RGB) that the highlights dialog shows for a highlight colour: a saturated
/// form, so the bar and the swatch stand out on a white card.
pub fn highlight_rgb(color: HighlightColor) -> u32 {
    match color {
        HighlightColor::Yellow => 0xf2c230,
        HighlightColor::Pink => 0xe8649e,
        HighlightColor::Blue => 0x3f8ae0,
        HighlightColor::Green => 0x4caf50,
    }
}

/// The pronunciation of a word group between slashes, as `NotebookWords.dc.html` shows it:
/// "fəˈlɔːn" gives "/fəˈlɔːn/". The dictionaries give it without slashes.
/// A pronunciation that has its own slashes or brackets ("[fʊt]") stays as it is.
pub fn pronunciation_text(pronunciation: &str) -> String {
    let pronunciation = pronunciation.trim();
    let marked =
        |open: char, close: char| pronunciation.starts_with(open) && pronunciation.ends_with(close);
    if pronunciation.is_empty() || marked('/', '/') || marked('[', ']') {
        return pronunciation.to_owned();
    }
    format!("/{pronunciation}/")
}

pub fn remove_words_label(terms: usize) -> String {
    ryn_text::text!("notebook-remove-words", count = terms)
}

/// The name of "Remove" of a word group for a screen reader: it says which word it
/// removes ("Remove forlorn"). The label shows only "Remove".
pub fn remove_words_name(headword: &str, terms: usize) -> String {
    ryn_text::text!("notebook-remove-words-name", word = headword, count = terms)
}

/// The description of a word group for a screen reader: its first sense, if it has one, and
/// the key that reaches its Remove button. Without it, a word says only itself, and nothing
/// says that a Remove button comes after it.
pub fn word_group_description(sense: Option<&str>, terms: usize) -> String {
    let keys = ryn_text::text!(
        "notebook-word-remove-keys",
        remove = remove_words_label(terms)
    );
    match sense {
        Some(sense) => ryn_text::text!("notebook-word-description", sense = sense, keys = keys),
        None => keys,
    }
}

/// What a screen reader says after the remove of a word group.
pub fn words_removed_text(headword: &str, terms: usize) -> String {
    ryn_text::text!("notebook-words-removed", word = headword, count = terms)
}

/// The date of a saved word: the date of a list ([`short_date`]), with "Today" and
/// "Yesterday".
pub fn word_date(at: Timestamp, now: Timestamp) -> String {
    short_date(Some(at), now)
}

/// The context of an annotation as display text, with a blank line between paragraphs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextDisplay {
    /// The context up to the highlight's end, then the rest of that word. Without a note,
    /// the whole context.
    pub lead: String,
    pub marked: std::ops::Range<usize>,
    /// With a note, the context after it. `None` if nothing follows the note.
    pub rest: Option<String>,
    pub footnotes: Vec<ryn_api::Footnote>,
    /// The places of the labels of the footnotes in `lead`: the front end draws them as the
    /// `<sup>` of `NotebookContext.dc.html`, not in the style of the text around them.
    pub labels: Vec<std::ops::Range<usize>>,
    /// The places of the labels of the footnotes in `rest`.
    pub rest_labels: Vec<std::ops::Range<usize>>,
}

/// The context of an annotation, split after the highlight if the annotation has a note,
/// so that the note can show right below the highlight. The footnotes are apart.
pub fn context_display(annotation: &Annotation) -> Option<ContextDisplay> {
    let context = annotation.context.as_ref()?;
    let before = context.before.replace('\n', "\n\n");
    let after = context.after.replace('\n', "\n\n");
    let start = before.len();
    let marked = start..start + annotation.text.len();
    let footnotes = context.notes.clone();
    if annotation.note.is_none() {
        let lead = format!("{before}{}{after}", annotation.text);
        let (labels, rest_labels) = label_places(context, &marked, &lead, None);
        return Some(ContextDisplay {
            lead,
            marked,
            rest: None,
            footnotes,
            labels,
            rest_labels,
        });
    }
    // A footnote label or the rest of a word stays with the highlight.
    let split = after.find(char::is_whitespace).unwrap_or(after.len());
    let rest = after[split..].trim_start();
    let lead = format!("{before}{}{}", annotation.text, &after[..split]);
    let rest = (!rest.is_empty()).then(|| rest.to_owned());
    let placed_rest = rest
        .as_deref()
        .map(|rest| (rest, marked.end + after.len() - rest.len()));
    let (labels, rest_labels) = label_places(context, &marked, &lead, placed_rest);
    Some(ContextDisplay {
        lead,
        marked,
        rest,
        footnotes,
        labels,
        rest_labels,
    })
}

/// The superscript forms of the digits 0 to 9.
const SUPERSCRIPT_DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

/// The text of a footnote label in the context: a label of digits shows in its
/// superscript form ("1" is "¹"), as the reader gives the reference; any other label as it
/// is. A label of plain digits thus never matches a number of the text ("1871").
fn label_in_text(label: &str) -> String {
    if !label.is_empty() && label.bytes().all(|b| b.is_ascii_digit()) {
        label
            .bytes()
            .map(|b| SUPERSCRIPT_DIGITS[usize::from(b - b'0')])
            .collect()
    } else {
        label.to_owned()
    }
}

/// The label of a footnote as the front end draws it, from its text in the context
/// (`label_in_text`): the superscript digits as plain digits ("¹" is "1"), any other
/// label as it is. The front end draws it raised and small, as the `<sup>` of
/// `NotebookContext.dc.html`.
pub fn label_drawn(shown: &str) -> String {
    shown
        .chars()
        .map(|ch| {
            SUPERSCRIPT_DIGITS
                .iter()
                .zip('0'..='9')
                .find(|(raised, _)| **raised == ch)
                .map_or(ch, |(_, digit)| digit)
        })
        .collect()
}

/// The places of the labels of the footnotes of `context` in `lead` and in `rest`, with the
/// highlight at `marked` of `lead`. `rest` has its start in the whole display text. A label
/// whose place the context does not know, or whose place holds another text, has no place.
fn label_places(
    context: &ryn_api::AnnotationContext,
    marked: &std::ops::Range<usize>,
    lead: &str,
    rest: Option<(&str, usize)>,
) -> (Vec<std::ops::Range<usize>>, Vec<std::ops::Range<usize>>) {
    // A line break of the context is two in the display text.
    let displayed = |text: &str, at: u32| {
        let before = text.get(..at as usize)?;
        Some(before.len() + before.matches('\n').count())
    };
    let (mut in_lead, mut in_rest) = (Vec::new(), Vec::new());
    for note in &context.notes {
        let label = label_in_text(&note.label);
        let start = note.place.and_then(|place| match place {
            LabelPlace::Before(at) => displayed(&context.before, at),
            LabelPlace::Marked(at) => Some(marked.start + at as usize),
            LabelPlace::After(at) => Some(marked.end + displayed(&context.after, at)?),
        });
        let Some(start) = start.filter(|_| !label.is_empty()) else {
            continue;
        };
        let (text, start, places) = match rest {
            Some((rest, from)) if start >= from => (rest, start - from, &mut in_rest),
            _ => (lead, start, &mut in_lead),
        };
        let range = start..start + label.len();
        let follows = |last: &std::ops::Range<usize>| last.end <= range.start;
        if text.get(range.clone()) == Some(label.as_str()) && places.last().is_none_or(follows) {
            places.push(range);
        }
    }
    (in_lead, in_rest)
}

#[cfg(test)]
#[path = "state_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "state_search_after_switch_tests.rs"]
mod search_after_switch_tests;
