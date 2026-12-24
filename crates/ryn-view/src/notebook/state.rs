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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordsRequest {
    pub only: Option<WordBook>,
    pub query: String,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WordsReply {
    pub words: MyWords,
    pub dictionary_ready: bool,
    /// `None`: the list did not load.
    pub ready_dictionaries: Option<Vec<String>>,
}

/// An empty list tells nothing: a backend also lists each dictionary that it can download.
pub fn dictionary_ready(dictionaries: &[DictionaryInfo]) -> bool {
    dictionaries.is_empty()
        || dictionaries
            .iter()
            .any(|d| d.state == DictionaryState::Ready)
}

pub fn ready_dictionaries(dictionaries: &[DictionaryInfo]) -> Vec<String> {
    dictionaries
        .iter()
        .filter(|d| d.state == DictionaryState::Ready)
        .map(|d| d.name.clone())
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordsApplied {
    LoadAgain,
    Shown,
    Stale,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechRequest {
    pub headword: String,
    pub book: Option<WordBook>,
    pub turn: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordSpeech {
    NoGroup,
    Stop,
    Speak(SpeechRequest),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordSpeechEnd {
    Stale,
    Done,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveWordsRequest {
    pub terms: Vec<String>,
    pub speaks: bool,
    pub headword: String,
    pub index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordsFollowUp {
    pub stop_speaking: bool,
    pub load_words: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotebookDetailReply {
    Stale,
    Show { build_highlights: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotebookSelect {
    pub library: LibraryId,
    pub book: BookId,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotebookBooksRequest {
    pub library: LibraryId,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExportRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub format: ExportFormat,
    pub pages: Option<ReaderLayoutPages>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenBookStart {
    NoLibrary,
    Away,
    Open { library: LibraryId, private: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchApplied {
    Stale,
    Shown { select: Option<BookId> },
}

#[derive(Debug, Clone, Default)]
pub struct HighlightSearch {
    pub hits: Option<(String, Vec<HighlightHits>)>,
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

    pub fn end(&mut self) {
        self.asked.end_all();
        self.hits = None;
    }

    pub fn begin(&mut self, query: &str) -> Option<u64> {
        let turn = self.asked.ask();
        if query.trim().is_empty() {
            self.hits = None;
            return None;
        }
        Some(turn)
    }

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

    /// A book without hits that the user opened beside the hits stays.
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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum BooksLoad {
    #[default]
    Waits,
    Loaded,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotebookBookRow<'a> {
    pub id: BookId,
    pub title: &'a str,
    pub thumb: Option<&'a PathBuf>,
    pub line: String,
}

#[derive(Debug, Clone, Default)]
pub struct NotebookState {
    pub books: Vec<BookRow>,
    pub(crate) books_load: BooksLoad,
    pub book: Option<BookId>,
    pub detail: Option<BookDetail>,
    pub color: Option<HighlightColor>,
    pub view: NotebookView,
    pub counts: Option<NotebookCounts>,
    pub words: Option<MyWords>,
    pub words_failed: Option<String>,
    pub words_book: Option<WordBook>,
    pub open_words: BTreeSet<String>,
    pub speaking_word: Option<String>,
    pub speeches_asked: Asks,
    pub search: HighlightSearch,
    pub words_query: String,
    pub words_said: Option<(u64, String)>,
    pub said_turn: u64,
    pub no_dictionary: bool,
    pub(crate) words_dictionaries: Option<Vec<String>>,
    pub(crate) words_asked: Asks,
    pub(crate) books_asked: Asks,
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

    pub fn toggle_word_group(&mut self, headword: &str) -> bool {
        let stop_speaking = self.word_speaks(headword) && self.stop_speech();
        let key = ryn_api::word_key(headword);
        if !self.open_words.remove(&key) {
            self.open_words.insert(key);
        }
        stop_speaking
    }

    pub fn set_view(&mut self, view: NotebookView) -> WordsFollowUp {
        let stop_speaking = view != NotebookView::Words && self.stop_speech();
        self.view = view;
        self.words_said = None;
        WordsFollowUp {
            stop_speaking,
            load_words: view == NotebookView::Words,
        }
    }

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

    pub fn word_speaks(&self, headword: &str) -> bool {
        self.speaking_word.as_deref() == Some(ryn_api::word_key(headword).as_str())
    }

    pub fn books_request(&mut self, library: Option<LibraryId>) -> Option<NotebookBooksRequest> {
        let library = library?;
        if matches!(self.books_load, BooksLoad::Failed(_)) {
            self.books_load = BooksLoad::Waits;
        }
        Some(NotebookBooksRequest {
            library,
            seq: self.books_asked.ask(),
        })
    }

    pub fn clear_library(&mut self) {
        self.books.clear();
        self.books_load = BooksLoad::Waits;
        self.book = None;
        self.detail = None;
        self.search.end();
        self.books_asked.end_all();
        self.selects_asked.end_all();
    }

    /// The current book loads again, because its highlights can have changed. After a switch of the
    /// library, the reply of an earlier load has the books of the library before.
    pub fn apply_books(
        &mut self,
        asked: &NotebookBooksRequest,
        rows: Vec<BookRow>,
    ) -> Option<BookId> {
        if !self.books_asked.is_latest(asked.seq) {
            return None;
        }
        self.books = rows;
        self.books_load = BooksLoad::Loaded;
        let keep = self.book.filter(|b| self.books.iter().any(|r| r.id == *b));
        let next = keep.or_else(|| self.books.first().map(|r| r.id));
        if next.is_none() {
            self.book = None;
            self.detail = None;
        }
        next
    }

    pub fn apply_books_failed(&mut self, asked: &NotebookBooksRequest, reason: &str) {
        if self.books_asked.is_latest(asked.seq) && self.books_load != BooksLoad::Loaded {
            self.books_load = BooksLoad::Failed(reason.to_owned());
        }
    }

    pub fn words_request(&mut self) -> WordsRequest {
        self.words_failed = None;
        WordsRequest {
            only: self.words_book.clone(),
            query: self.words_query.clone(),
            seq: self.words_asked.ask(),
        }
    }

    pub fn apply_hits(
        &mut self,
        hits: Vec<HighlightHits>,
        query: String,
        turn: u64,
    ) -> SearchApplied {
        self.search.apply_hits(hits, query, turn, self.book)
    }

    pub fn book_row_count(&self) -> usize {
        match self.search.results() {
            Some(hits) => hits.len(),
            None => self.books.len(),
        }
    }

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

    pub fn no_hits(&self) -> Option<String> {
        match &self.search.hits {
            Some((query, hits)) if hits.is_empty() => Some(super::no_hits_text(query)),
            _ => None,
        }
    }

    pub fn apply_words_reply(&mut self, asked: &WordsRequest, reply: WordsReply) -> WordsApplied {
        let applied = self.apply_words(asked, reply.words);
        if applied != WordsApplied::Stale {
            self.no_dictionary = !reply.dictionary_ready;
            self.words_dictionaries = reply.ready_dictionaries;
        }
        applied
    }

    pub fn apply_words_failed(&mut self, asked: &WordsRequest, reason: &str) {
        if self.words_asked.is_latest(asked.seq) && self.words.is_none() {
            self.words_failed = Some(reason.to_owned());
        }
    }

    pub fn apply_polled_dictionaries(&mut self, ready: Vec<String>) -> bool {
        if self.words.is_none() || self.words_dictionaries.as_ref() == Some(&ready) {
            return false;
        }
        // Kept before the words load: a load that fails does not start again at each poll.
        self.words_dictionaries = Some(ready);
        true
    }

    pub fn no_entry_text(&self) -> &'static str {
        if self.no_dictionary {
            ryn_text::text!("notebook-no-dictionary")
        } else {
            ryn_text::text!("notebook-no-entry")
        }
    }

    pub fn apply_words(&mut self, asked: &WordsRequest, words: MyWords) -> WordsApplied {
        if !self.words_asked.is_latest(asked.seq) {
            return WordsApplied::Stale;
        }
        if let Some(book) = &self.words_book
            && !words.books.iter().any(|b| &b.book == book)
        {
            self.words_book = None;
            return WordsApplied::LoadAgain;
        }
        if let Some(counts) = &mut self.counts {
            counts.words = words.total;
        }
        self.words = Some(words);
        WordsApplied::Shown
    }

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

    pub fn apply_remove_words(&mut self, removed: &RemoveWordsRequest) -> u64 {
        self.said_turn += 1;
        self.words_said = Some((
            self.said_turn,
            words_removed_text(&removed.headword, removed.terms.len()),
        ));
        self.said_turn
    }

    pub fn clear_words_said(&mut self, turn: u64) -> bool {
        if self.words_said.as_ref().is_some_and(|(t, _)| *t == turn) {
            self.words_said = None;
            return true;
        }
        false
    }

    pub fn group_after_remove(&self, index: usize) -> Option<usize> {
        let count = self.words.as_ref().map_or(0, |w| w.groups.len());
        count.checked_sub(1).map(|last| index.min(last))
    }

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

    pub fn detail_is_current(&self, asked: &NotebookSelect) -> bool {
        self.book == Some(asked.book) && self.selects_asked.is_latest(asked.seq)
    }

    /// The backend can have read the book before the change, so a waiting reply is stale.
    pub fn highlights_changed(&mut self, book: BookId) {
        if self.book == Some(book) {
            self.selects_asked.end_all();
        }
    }

    /// The Notebook goes back to the book whose detail it has. `None` if nothing changes.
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
    pub fn notebook_books_load(&self) -> &BooksLoad {
        if self.library.loaded && self.library.current.is_none() {
            return &BooksLoad::Loaded;
        }
        &self.notebook.books_load
    }

    pub fn notebook_export_request(&self, format: ExportFormat) -> Option<ExportRequest> {
        self.export_request(self.notebook.book?, format)
    }

    pub fn notebook_detail_reply(&self, asked: &NotebookSelect) -> NotebookDetailReply {
        if !self.notebook.detail_is_current(asked) {
            return NotebookDetailReply::Stale;
        }
        NotebookDetailReply::Show {
            build_highlights: self.screen == Screen::Notebook,
        }
    }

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

pub fn open_place(
    book: &ReaderBook,
    at: Option<&Annotation>,
    placed: &[PlacedHighlight],
) -> Option<ReadingPosition> {
    let (chapter, offset) =
        ryn_api::notebook::place_in_book(&book.chapters, &book.chapter_lengths, at?, placed)?;
    Some(ReadingPosition {
        chapter: book.chapters.get(chapter as usize)?.clone(),
        offset,
    })
}

pub fn highlight_rgb(color: HighlightColor) -> u32 {
    match color {
        HighlightColor::Yellow => 0xf2c230,
        HighlightColor::Pink => 0xe8649e,
        HighlightColor::Blue => 0x3f8ae0,
        HighlightColor::Green => 0x4caf50,
    }
}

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

pub fn remove_words_name(headword: &str, terms: usize) -> String {
    ryn_text::text!("notebook-remove-words-name", word = headword, count = terms)
}

/// `removable`: the count of the terms, or `None` if the user cannot remove the word.
pub fn word_group_description(sense: Option<&str>, removable: Option<usize>) -> Option<String> {
    let keys = removable.map(|terms| {
        ryn_text::text!(
            "notebook-word-remove-keys",
            remove = remove_words_label(terms)
        )
    });
    match (sense, keys) {
        (Some(sense), Some(keys)) => Some(ryn_text::text!(
            "notebook-word-description",
            sense = sense,
            keys = keys
        )),
        (sense, keys) => keys.or_else(|| sense.map(str::to_owned)),
    }
}

pub fn words_removed_text(headword: &str, terms: usize) -> String {
    ryn_text::text!("notebook-words-removed", word = headword, count = terms)
}

pub fn word_date(at: Timestamp, now: Timestamp) -> String {
    short_date(Some(at), now)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextDisplay {
    pub lead: String,
    pub marked: std::ops::Range<usize>,
    pub rest: Option<String>,
    pub footnotes: Vec<ryn_api::Footnote>,
    pub labels: Vec<std::ops::Range<usize>>,
    pub rest_labels: Vec<std::ops::Range<usize>>,
}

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

const SUPERSCRIPT_DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

/// The context holds a label of digits in its superscript form, so it never matches a number of the
/// text ("1871").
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

/// `rest` has its start in the whole display text. A label whose place holds another text has no
/// place.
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
