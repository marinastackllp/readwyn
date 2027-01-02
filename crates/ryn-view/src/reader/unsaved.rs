use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, Backend, BookId, ChangedNote, Computer, Connection, LibraryId,
    ReviewAnswer, ReviewStep, WaitingNote, join_notes, review_text,
};

use super::highlights::store_highlight;
use super::model::{ReaderMarks, ReaderModel};
use crate::book::{
    BookTarget, DetailRequest, NoteEdit, ReviewDraft, ReviewKey, ReviewSave, is_review_of,
};
use crate::open_stores::{OpenStore, OpenStores, Touched};

mod quit_check;

pub use quit_check::{Checked, TypedTexts};

/// In the order of the stores at the end of the app: a note of the reader joins a note of the book
/// page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Page {
    Review(u64),
    /// Also the Notebook.
    Book,
    #[default]
    Reader,
}

const NO_REVIEW_FIELD: Page = Page::Review(0);

/// The highlight, or `None` for the review of the book.
type Field = (Computer, LibraryId, BookId, Option<String>);
type Place = (Page, Field);

#[derive(Debug, Clone)]
struct Kept {
    number: u64,
    page: Page,
    /// It also replaces the earlier texts of the user: their stores can have run.
    note: WaitingNote,
    /// The note that the editor opened with.
    seen: Vec<Option<String>>,
    failure: Option<String>,
    over: Vec<WaitingNote>,
    beside: Vec<WaitingNote>,
    is_undecided: bool,
}

enum Took {
    Text,
    Nothing,
    Undecided,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewOutcome {
    Stored,
    NotSent,
    Other {
        review: Option<String>,
        waiting: Vec<WaitingNote>,
    },
}

impl Kept {
    fn is_of(&self, page: Page, field: &Field) -> bool {
        self.page == page && self::field(&self.note) == *field
    }

    fn is_review(&self) -> bool {
        self.note.highlight.is_none()
    }

    fn place(&self) -> Place {
        (self.page, field(&self.note))
    }

    fn is_shown_in(&self, shown: &[WaitingNote]) -> bool {
        shown.iter().any(|note| note.has_text_of(&self.note))
            && !shown.iter().any(|note| self.over.contains(note))
    }

    fn without_beside(&self, mut note: WaitingNote) -> WaitingNote {
        let beside = self.beside.iter();
        (note.replaces).retain(|text| {
            let text = review_text(text.as_deref());
            !(beside.clone()).any(|other| review_text(other.text.as_deref()) == text)
        });
        note
    }
}

fn field(note: &WaitingNote) -> Field {
    let of = (note.computer.clone(), note.library.clone());
    (of.0, of.1, note.book, note.highlight.clone())
}

/// The library that `place` names has the book.
fn review_field((place, target): &ReviewKey) -> Field {
    let computer = place.of_library().map(|(computer, _)| computer.clone());
    (
        computer.unwrap_or_default(),
        target.library.clone(),
        target.book,
        None,
    )
}

/// What the app left in the note of a highlight: its texts, each with the pages that can replace it.
/// No page can replace a text of another writer that the user did not see.
#[derive(Debug, Clone, Default)]
struct Joined(Vec<(Option<String>, HashSet<Page>)>);

impl Joined {
    fn note(&self) -> Option<String> {
        let texts = self.0.iter();
        texts.fold(None, |note, (text, _)| {
            join_notes(note.as_deref(), text.as_deref())
        })
    }

    fn with(&self, page: Page, text: Option<&String>) -> Self {
        let mut texts = self.0.clone();
        let first = texts.iter().position(|(_, pages)| pages.contains(&page));
        texts.retain(|(_, pages)| !pages.contains(&page));
        let text = (text.cloned(), HashSet::from([page]));
        texts.insert(first.unwrap_or(texts.len()), text);
        Self(texts)
    }

    /// If a user saw the whole note, the page can replace all of it. A note that is only the text of
    /// the page can hide a shorter text of the other page.
    fn see(&mut self, page: Page, seen: &[Option<String>]) {
        let note = self.note();
        let is_own = |(text, pages): &(_, HashSet<_>)| *text == note && pages.contains(&page);
        let is_shorter = |(text, pages): &(Option<String>, HashSet<_>)| {
            text.is_some() && *text != note && !pages.is_empty()
        };
        let hides_other = self.0.iter().any(is_own) && self.0.iter().any(is_shorter);
        if seen.contains(&note) && !hides_other {
            for (_, pages) in &mut self.0 {
                pages.insert(page);
            }
        }
    }

    /// The user opened a field that shows `shown`. Its page can be older than the last text of the
    /// user: the user then did not see that text there.
    fn open(&mut self, page: Page, shown: &Option<String>) {
        if self.note() != *shown {
            for (text, pages) in &mut self.0 {
                if text != shown {
                    pages.remove(&page);
                }
            }
        }
    }

    fn after(&self, page: Page, note: &WaitingNote, changed: &ChangedNote) -> Self {
        let own = self.with(page, note.text.as_ref());
        if self.note() == changed.before && own.note() == changed.now {
            return own;
        }
        let of_others = |text| Self(vec![(text, HashSet::new())]);
        let above = changed.above(note.text.as_deref(), &note.replaces);
        let joined = of_others(above).with(page, note.text.as_ref());
        if joined.note() == changed.now {
            joined
        } else {
            // Another writer replaced the text meanwhile.
            of_others(changed.now.clone())
        }
    }
}

#[derive(Debug, Clone, Default)]
struct Notes {
    /// The computer whose libraries the windows show.
    shown: Computer,
    serial: u64,
    kept: Vec<Kept>,
    /// The last text of each place that the library took: a page can still show the one before. Below
    /// it, the later ones that the library can have: a check of a quit got no reply for them.
    stored: HashMap<Place, Vec<Option<String>>>,
    /// The serial number at the last load of each review field: it shows no earlier text of the user.
    opened: HashMap<Place, u64>,
    /// The highlights of which the library took a text. It can have joined two texts there.
    joined: HashMap<Field, Joined>,
    /// The texts of the user at the last look at the open fields.
    typed: Vec<WaitingNote>,
    /// The texts that a check of a quit wrote.
    on_disk: Vec<WaitingNote>,
    /// The failed stores of an emptied note, whose entry is not in `kept` any more.
    not_emptied: HashMap<u64, String>,
    kept_at_end: Vec<Kept>,
}

impl Notes {
    fn keep(
        &mut self,
        page: Page,
        note: WaitingNote,
        seen: Vec<Option<String>>,
        failure: Option<String>,
    ) -> u64 {
        self.serial += 1;
        self.kept.push(Kept {
            number: self.serial,
            page,
            note,
            seen,
            failure,
            over: Vec::new(),
            beside: Vec::new(),
            is_undecided: false,
        });
        self.serial
    }

    fn in_order(&self) -> Vec<&Kept> {
        let mut kept: Vec<&Kept> = self.kept.iter().collect();
        kept.sort_by_key(|kept| match kept.page {
            Page::Review(_) => NO_REVIEW_FIELD,
            page => page,
        });
        kept
    }

    fn waiting(&self) -> Vec<WaitingNote> {
        let mut waiting: Vec<WaitingNote> = Vec::new();
        for kept in self.in_order() {
            for note in &kept.beside {
                if !waiting.iter().any(|other| other.has_text_of(note)) {
                    waiting.push(note.clone());
                }
            }
            waiting.push(kept.without_beside(self.with_joined(kept)));
        }
        waiting
    }

    fn page_at_end(&self, review: &WaitingNote) -> Page {
        let mut kept = self.kept_at_end.iter().rev();
        let kept = kept.find(|kept| kept.note.has_text_of(review));
        kept.map_or(NO_REVIEW_FIELD, |kept| kept.page)
    }

    fn forget_stored(&mut self, of: &ReviewKey, draft: u64) {
        let place = (Page::Review(draft), review_field(of));
        self.stored.remove(&place);
        self.serial += 1;
        self.opened.insert(place, self.serial);
    }

    fn in_library(&self, note: &WaitingNote) -> WaitingNote {
        let mut note = note.clone();
        if let Some(joined) = self.joined.get(&field(&note)) {
            note.text = joined.note();
        }
        note
    }

    /// A text of the page before can wait too. The library can take it or refuse it.
    fn with_joined(&self, kept: &Kept) -> WaitingNote {
        let mut note = kept.note.clone();
        let (page, field) = kept.place();
        if let Some(now) = self.joined.get(&field) {
            let mut others = self.kept.iter().map(|other| (other, other.place()));
            let other = others.find(|(_, (of, other))| *of < page && *other == field);
            let then = other.map(|(other, _)| now.with(other.page, other.note.text.as_ref()));
            // The one with both texts comes first: the other text can want words that are there.
            let left = then.into_iter().chain([now.clone()]);
            let pairs = left.filter_map(|left| {
                let new = left.with(page, note.text.as_ref());
                Some((left.note()?, new.note()))
            });
            note.joined = pairs.collect();
        }
        note
    }
}

#[derive(Debug, Clone, Default)]
pub struct UnsavedNotes {
    page: Page,
    /// The one of the page: a reader that stays open can show a book of another computer than the
    /// windows.
    computer: Computer,
    /// Held while a store runs: the end of the app waits for it, and no older text comes after a
    /// newer one. Take it before `notes`.
    turn: Arc<Mutex<()>>,
    /// Held while the disk gets the typed texts. Take it before `notes`.
    disk: Arc<Mutex<()>>,
    notes: Arc<Mutex<Notes>>,
}

#[derive(Debug, Clone)]
pub struct NoteStore {
    pub target: BookTarget,
    pub edit: NoteEdit,
    first: bool,
    /// The note that the page showed at the save. The field can have opened with an older one.
    shown: Option<Option<String>>,
    number: u64,
    notes: UnsavedNotes,
}

#[derive(Debug, Clone)]
pub struct ReviewStore {
    number: u64,
    notes: UnsavedNotes,
}

impl UnsavedNotes {
    fn with_list(&self, list: Notes) -> Self {
        Self {
            notes: Arc::new(Mutex::new(list)),
            ..self.clone()
        }
    }

    /// Call it when the windows show another connection.
    pub fn show_computer(&self, connection: &Connection) {
        self.notes.lock().shown = connection.into();
    }

    /// The same list, for a page that opens now.
    pub fn of_shown_computer(&self) -> Self {
        let shown = self.notes.lock().shown.clone();
        self.of_computer(shown)
    }

    pub fn of_computer(&self, computer: Computer) -> Self {
        Self {
            computer,
            ..self.clone()
        }
    }

    fn highlight_field(&self, target: &BookTarget, id: &str) -> Field {
        let of = (self.computer.clone(), target.library.clone());
        (of.0, of.1, target.book, Some(id.to_owned()))
    }

    /// The same list. The reader shows no text of the book page, and the book page none of the
    /// reader.
    pub fn of_book_page(&self) -> Self {
        Self {
            page: Page::Book,
            ..self.clone()
        }
    }

    /// `opened` is the note that the editor opened with. `None`: it opened with a text of this list.
    pub fn book_page_note(
        &self,
        target: BookTarget,
        edit: NoteEdit,
        opened: Option<Option<String>>,
    ) -> NoteStore {
        self.of_book_page()
            .begin_note(target, edit, opened.into_iter().collect(), false)
    }

    pub fn review(&self, save: ReviewSave) -> ReviewStore {
        let of_page = Self {
            page: Page::Review(save.draft),
            ..self.clone()
        };
        let seen = save.over.iter().chain(&save.beside);
        let seen = seen.map(|note| note.text.clone());
        let (computer, library, book, highlight) = review_field(&save.key());
        let note = WaitingNote {
            computer,
            library,
            book,
            highlight,
            text: save.review,
            replaces: save.saved.map(Some).into_iter().chain(seen).collect(),
            joined: Vec::new(),
        };
        ReviewStore {
            number: of_page.begin_text(note, save.over, save.beside),
            notes: of_page,
        }
    }

    fn undecided(&self, asked: &DetailRequest) -> Vec<Kept> {
        let notes = self.notes.lock();
        let is_of = |kept: &&Kept| {
            kept.is_undecided && is_review_of(&kept.note, &asked.place, asked.target.book)
        };
        notes.kept.iter().filter(is_of).cloned().collect()
    }

    pub fn waiting_reviews(
        &self,
        backend: &dyn Backend,
        asked: &DetailRequest,
        stored: Option<&str>,
    ) -> Vec<WaitingNote> {
        let target = &asked.target;
        let mut newer: Vec<_> = (self.undecided(asked).into_iter())
            .map(|kept| kept.note)
            .collect();
        newer.retain(|note| note.review_step(stored) == ReviewStep::KeepBoth);
        let mut waiting = backend.waiting_reviews(&target.library, target.book, stored);
        waiting.retain(|older| {
            !(newer.iter()).any(|note| note.has_text_of(older) || note.is_over(older))
        });
        waiting.extend(newer);
        waiting
    }

    /// `shown`: the reviews that the field of `save` shows after the answer of the library.
    pub fn take_back(&self, save: &ReviewSave, shown: &[WaitingNote]) -> Vec<u64> {
        let draft = save.draft;
        let mut notes = self.notes.lock();
        notes.forget_stored(&save.key(), draft);
        let is_of = |kept: &Kept| {
            kept.is_undecided && is_review_of(&kept.note, &save.place, save.target.book)
        };
        let is_taken_back = |kept: &Kept| {
            is_of(kept) && kept.page == Page::Review(draft) && !kept.is_shown_in(shown)
        };
        notes.kept.retain(|kept| !is_taken_back(kept));
        let mut numbers = Vec::new();
        for kept in notes.kept.iter_mut().filter(|kept| is_of(kept)) {
            if kept.page == Page::Review(draft) {
                kept.page = NO_REVIEW_FIELD;
            }
            if kept.page == NO_REVIEW_FIELD {
                numbers.push(kept.number);
            }
        }
        numbers
    }

    pub fn keep_undecided(&self, backend: &dyn Backend, numbers: &[u64]) {
        let _turn = self.turn.lock();
        for number in numbers {
            let is_this = |kept: &&Kept| kept.number == *number;
            let Some(kept) = self.notes.lock().kept.iter().find(is_this).cloned() else {
                continue;
            };
            if let Err(error) = backend.keep_undecided_review(&kept.note, &kept.over) {
                log::warn!("a review is not on the disk yet: {}", error.message);
                continue;
            }
            (self.notes.lock().kept).retain(|other| other.number != *number);
        }
    }

    fn begin_text(
        &self,
        mut note: WaitingNote,
        mut over: Vec<WaitingNote>,
        beside: Vec<WaitingNote>,
    ) -> u64 {
        let mut notes = self.notes.lock();
        let of = note.clone();
        let is_of_note = |kept: &Kept| kept.note.is_of_field_of(&of);
        let mut replaced = Vec::new();
        let shown = [&over[..], &beside].concat();
        let is_shown = |kept: &Kept| kept.is_undecided && kept.is_shown_in(&shown);
        let still_undecided = notes
            .kept
            .iter()
            .filter(|kept| is_of_note(kept) && is_shown(kept));
        let more: Vec<_> = still_undecided.flat_map(|kept| kept.over.clone()).collect();
        let older: Vec<_> = (notes.kept)
            .extract_if(.., |kept| {
                kept.page == self.page && is_of_note(kept) && !is_shown(kept)
            })
            .collect();
        over.extend(more);
        for older in older {
            replaced.extend(older.note.replaces);
            replaced.push(older.note.text);
            let known = over.len();
            let more = older.over.into_iter();
            let more: Vec<_> = more.filter(|note| !over[..known].contains(note)).collect();
            over.extend(more);
        }
        for other in notes.kept.iter_mut().filter(|kept| is_of_note(kept)) {
            other.note.keep_later_save(note.text.as_deref());
        }
        let field = field(&note);
        if let Some(joined) = notes.joined.get_mut(&field) {
            joined.see(self.page, &note.replaces);
        }
        let seen = note.replaces.clone();
        let stored = notes.stored.get(&(self.page, field));
        replaced.extend(stored.into_iter().flatten().cloned());
        for text in replaced {
            if !note.replaces.contains(&text) {
                note.replaces.push(text);
            }
        }
        over.retain(|note| !beside.contains(note));
        if note.highlight.is_none() {
            note.limit_replaces();
        }
        let number = notes.keep(self.page, note, seen, None);
        if let Some(kept) = notes.kept.last_mut() {
            kept.over = over;
            kept.beside = beside;
        }
        number
    }

    fn begin(
        &self,
        target: BookTarget,
        edit: NoteEdit,
        base: Option<String>,
        first: bool,
    ) -> NoteStore {
        self.begin_note(target, edit, vec![base], first)
    }

    fn begin_note(
        &self,
        target: BookTarget,
        edit: NoteEdit,
        replaces: Vec<Option<String>>,
        first: bool,
    ) -> NoteStore {
        let note = WaitingNote {
            computer: self.computer.clone(),
            library: target.library.clone(),
            book: target.book,
            highlight: Some(edit.id.clone()),
            text: edit.change.note.clone().flatten(),
            replaces,
            joined: Vec::new(),
        };
        let number = self.begin_text(note, Vec::new(), Vec::new());
        NoteStore {
            target,
            edit,
            first,
            shown: None,
            number,
            notes: self.clone(),
        }
    }

    fn kept(&self, target: &BookTarget, id: &str) -> Option<Kept> {
        let field = self.highlight_field(target, id);
        let notes = self.notes.lock();
        let mut kept = notes.kept.iter();
        let kept = kept.find(|kept| kept.is_of(self.page, &field))?;
        kept.note.text.is_some().then(|| kept.clone())
    }

    fn waiting(&self, number: u64) -> Option<WaitingNote> {
        let notes = self.notes.lock();
        let kept = notes.kept.iter().find(|kept| kept.number == number)?;
        Some(notes.with_joined(kept))
    }

    /// Call it if the field opens with the note of the page, and not with a text of this list.
    pub fn open_field(&self, target: &BookTarget, id: &str, shown: &Option<String>) {
        let mut notes = self.notes.lock();
        let field = self.highlight_field(target, id);
        if let Some(joined) = notes.joined.get_mut(&field) {
            joined.open(self.page, shown);
        }
        let place = (self.page, field);
        let mut stored = notes.stored.get(&place).into_iter().flatten();
        if stored.any(|text| text != shown) {
            notes.stored.remove(&place);
        }
    }

    pub fn open_review(&self, draft: &ReviewDraft) {
        let Some(shown) = draft.key() else {
            return;
        };
        let mut notes = self.notes.lock();
        if let Some(waiting) = draft.unstored().last() {
            notes.forget_stored(&shown, draft.number());
            let failure = Some(String::new());
            let page = Page::Review(draft.number());
            notes.keep(page, waiting.clone(), Vec::new(), failure);
            if let Some(kept) = notes.kept.last_mut() {
                kept.over = draft.unstored().to_vec();
            }
        } else if !draft.dirty {
            notes.forget_stored(&shown, draft.number());
        }
    }

    /// The note as the library has it now, after it took the text of `note`.
    pub fn in_library(&self, note: &WaitingNote) -> WaitingNote {
        self.notes.lock().in_library(note)
    }

    pub fn has_failed(&self) -> bool {
        let notes = self.notes.lock();
        let is_of_page =
            |kept: &&Kept| kept.page == self.page && kept.note.computer == self.computer;
        let mut of_page = notes.kept.iter().filter(is_of_page);
        of_page.any(|kept| kept.failure.is_some())
    }

    pub fn failed_text(&self, target: &BookTarget, id: &str) -> Option<String> {
        let kept = self.kept(target, id)?;
        kept.failure.and(kept.note.text)
    }

    /// The text of the user that a store still brings to the library: the note of the page is old.
    pub fn on_its_way(&self, target: &BookTarget, id: &str) -> Option<String> {
        let kept = self.kept(target, id)?;
        kept.note.text.filter(|_| kept.failure.is_none())
    }

    /// A text whose store still runs stays: the user saved it.
    pub fn forget(&self, target: &BookTarget, id: &str) {
        let field = self.highlight_field(target, id);
        self.notes
            .lock()
            .kept
            .retain(|kept| kept.failure.is_none() || !kept.is_of(self.page, &field));
    }

    /// `waiting` can have a note that the library got meanwhile: this call takes it off the disk.
    pub fn store_at_end(&self, backend: &dyn Backend, waiting: &[WaitingNote]) {
        if waiting.is_empty() {
            return;
        }
        let nowhere = backend.store_waiting_notes(waiting);
        self.drop_replaced_on_disk(backend, &[], &nowhere);
        let mut notes = self.notes.lock();
        for note in nowhere {
            // A quit ends the window two times, and the second end tries again.
            let page = match note.highlight {
                Some(_) => self.page,
                None => notes.page_at_end(&note),
            };
            notes.keep(page, note, Vec::new(), Some(String::new()));
        }
    }

    fn run(&self, number: u64, store: impl FnOnce() -> ApiResult<Took>) -> ApiResult<()> {
        let _turn = self.turn.lock();
        let is_this = |kept: &Kept| kept.number == number;
        // A newer text or the end of the app has the note now.
        if !self.notes.lock().kept.iter().any(is_this) {
            return Ok(());
        }
        let result = store();
        let mut notes = self.notes.lock();
        let Some(at) = notes.kept.iter().position(is_this) else {
            return result.map(drop);
        };
        match &result {
            Ok(Took::Text) => {
                let kept = notes.kept.remove(at);
                notes.stored.insert(kept.place(), vec![kept.note.text]);
            }
            Ok(Took::Nothing) => drop(notes.kept.remove(at)),
            Ok(Took::Undecided) => {
                let kept = &mut notes.kept[at];
                kept.note = kept.without_beside(kept.note.clone());
                kept.is_undecided = true;
            }
            // A review that the user emptied stays: the page tries again.
            Err(error) if notes.kept[at].note.text.is_none() && !notes.kept[at].is_review() => {
                notes.kept.remove(at);
                notes.not_emptied.insert(number, error.message.clone());
            }
            Err(error) => notes.kept[at].failure = Some(error.message.clone()),
        }
        result.map(drop)
    }
}

/// The app can connect to another computer before a window shows it. A copy of the library there must
/// not get the text.
fn is_connected_for(backend: &dyn Backend, note: &WaitingNote) -> ApiResult<()> {
    let computer = backend.computer_of_calls();
    if computer.is_none_or(|computer| computer == note.computer) {
        return Ok(());
    }
    Err(ApiError::invalid(ryn_text::text!("client-connect-first")))
}

fn drop_decided(backend: &dyn Backend, over: &[WaitingNote]) {
    if !over.is_empty()
        && let Err(error) = backend.keep_waiting_notes(&[], over)
    {
        log::warn!("reviews still wait after a decision: {}", error.message);
    }
}

impl ReviewStore {
    pub fn run(&self, backend: &dyn Backend) -> ApiResult<ReviewOutcome> {
        let mut outcome = ReviewOutcome::NotSent;
        self.notes.run(self.number, || {
            let kept = self.notes.notes.lock().kept.clone();
            let Some(kept) = kept.into_iter().find(|kept| kept.number == self.number) else {
                return Ok(Took::Nothing);
            };
            is_connected_for(backend, &kept.note)?;
            let (library, book) = (kept.note.library.clone(), kept.note.book);
            let change = kept.note.review_change();
            let answer = backend.change_review(&library, book, &change)?;
            let ReviewAnswer::Other(review) = answer else {
                self.end_decided(backend, &kept.over);
                outcome = ReviewOutcome::Stored;
                return Ok(Took::Text);
            };
            let waits =
                |note: &WaitingNote| note.review_step(review.as_deref()) == ReviewStep::KeepBoth;
            let took = if waits(&kept.note) {
                Took::Undecided
            } else {
                Took::Nothing
            };
            let mut waiting = kept.beside.clone();
            if kept.note.text.is_none() {
                waiting.extend(kept.over);
            } else if waits(&kept.note) {
                waiting.push(kept.without_beside(kept.note.clone()));
            } else {
                self.end_decided(backend, &kept.over);
            }
            waiting.retain(waits);
            outcome = ReviewOutcome::Other { review, waiting };
            Ok(took)
        })?;
        Ok(outcome)
    }

    fn end_decided(&self, backend: &dyn Backend, over: &[WaitingNote]) {
        drop_decided(backend, over);
        let mut notes = self.notes.notes.lock();
        let is_decided = |kept: &Kept| over.iter().any(|note| note.has_text_of(&kept.note));
        notes
            .kept
            .retain(|kept| !(kept.is_undecided && is_decided(kept)));
    }
}

impl NoteStore {
    pub fn over_page(mut self, shown: Option<String>) -> Self {
        self.shown = Some(shown);
        self
    }

    pub fn begin(self, stores: &OpenStores) -> OpenStore<ApiResult<Option<WaitingNote>>> {
        let touched = Touched::highlight_edit(&self.target, &self.edit.id, &self.edit.change);
        stores.begin_change(touched, move |backend| {
            self.run(backend).map_err(|error| ApiError {
                message: note_not_saved_text(&error.message),
                ..error
            })
        })
    }

    /// Gives the note as the library has it now, if the library took the text in this run. It also
    /// replaces the note that the library had.
    pub fn run(&self, backend: &dyn Backend) -> ApiResult<Option<WaitingNote>> {
        let mut stored = None;
        self.notes.run(self.number, || {
            let Some(note) = self.notes.waiting(self.number) else {
                return Ok(Took::Nothing);
            };
            is_connected_for(backend, &note)?;
            let edit = NoteEdit {
                id: self.edit.id.clone(),
                change: note.change(),
            };
            let changed = store_highlight(backend, &self.target, edit)?;
            let mut notes = self.notes.notes.lock();
            let joined = notes.joined.entry(field(&note)).or_default();
            *joined = joined.after(self.notes.page, &note, &changed);
            let mut note = note;
            note.text = changed.now;
            note.replaces.push(changed.before);
            note.replaces.extend(self.shown.clone());
            stored = Some(note);
            Ok(Took::Text)
        })?;
        Ok(stored)
    }

    pub fn failure(&self) -> Option<String> {
        let notes = self.notes.notes.lock();
        let kept = notes.kept.iter().find(|k| k.number == self.number);
        let failure = match kept {
            Some(kept) => kept.failure.as_ref(),
            None => notes.not_emptied.get(&self.number),
        };
        failure.map(|reason| note_not_saved_text(reason))
    }
}

pub fn note_not_saved_text(reason: &str) -> String {
    ryn_text::text!("reader-note-not-saved", reason = reason)
}

impl ReaderModel {
    pub fn save_note(&mut self, text: String) -> Option<NoteStore> {
        if self.only_restores_an_older_note(&text) {
            self.marks.made_for_note = None;
            self.marks.popover = None;
            return None;
        }
        self.end_note(|marks| marks.save_note(text))
    }

    pub fn take_typed_note(&mut self, typed: &str) -> Option<NoteStore> {
        self.leave_note(typed, |marks| marks.take_typed_note(typed))
    }

    pub fn leave_popover(&mut self, typed: &str) -> Option<NoteStore> {
        self.leave_note(typed, |marks| marks.leave_popover(typed))
    }

    /// The user can put the stored note back or empty the field. A failed text that the editor
    /// showed is then no text of the user any more.
    fn leave_note(
        &mut self,
        typed: &str,
        end: impl FnOnce(&mut ReaderMarks) -> Option<NoteEdit>,
    ) -> Option<NoteStore> {
        let taken_back = self.taken_back(typed);
        let note = self.end_note(end);
        if note.is_none()
            && let Some((target, id)) = taken_back
        {
            self.marks.unsaved.forget(&target, &id);
        }
        note
    }

    fn taken_back(&self, typed: &str) -> Option<(BookTarget, String)> {
        let (target, id) = self.highlight_target().zip(self.edited_highlight())?;
        let kept = self.marks.unsaved.kept(&target, &id)?;
        let shown = self.marks.both_texts.clone().or(kept.note.text);
        (shown.as_deref() != Some(typed)).then_some((target, id))
    }

    /// Does to `texts` what [`Self::leave_popover`] does to the list of the app, and the popover
    /// stays open.
    pub fn add_typed_note(&self, typed: &str, texts: &UnsavedNotes) {
        let texts = &texts.of_computer(self.marks.unsaved.computer.clone());
        if let Some(edit) = self.marks.typed_note(typed) {
            let popover = self.marks.popover.as_ref();
            let base = popover.and_then(|popover| popover.note.clone());
            if let Some(target) = self.highlight_target() {
                texts.begin(target, edit, base, false);
            }
        } else if let Some((target, id)) = self.taken_back(typed) {
            texts.forget(&target, &id);
        }
    }

    /// The check of a quit is late. Until its end, the typed note is like one whose save runs: the
    /// earlier text, put back, is a change of the user.
    pub fn begin_check(&mut self, typed: &str) {
        self.marks.in_check = self.marks.typed_note(typed).is_some();
    }

    pub fn end_check(&mut self) {
        self.marks.in_check = false;
    }

    /// The check of a quit gave the note to its library. `false`: the reader has another book.
    pub fn note_in_library(&mut self, page: Page, note: &WaitingNote, typed: &str) -> bool {
        if note.computer != self.marks.unsaved.computer {
            return false;
        }
        let is_shown = self
            .highlight_target()
            .is_some_and(|shown| shown.library == note.library && shown.book == note.book);
        self.note_stored(&self.marks.unsaved.in_library(note));
        if !is_shown || note.highlight.is_none() || self.edited_highlight() != note.highlight {
            return is_shown;
        }
        self.marks.made_for_note = None;
        // The user of the reader did not see a text of the book page.
        if page == Page::Reader {
            let is_typed = |text: &Option<String>| text.as_deref() == Some(typed);
            let in_check = self.marks.in_check;
            if is_typed(&note.text) || !in_check && is_typed(&self.marks.both_texts) {
                self.marks.popover = None;
            } else if in_check {
                self.marks.both_texts = None;
                self.marks.kept_text.clone_from(&note.text);
            }
        }
        true
    }

    fn end_note(
        &mut self,
        end: impl FnOnce(&mut ReaderMarks) -> Option<NoteEdit>,
    ) -> Option<NoteStore> {
        let popover = self.marks.popover.as_ref();
        let base = popover.and_then(|popover| popover.note.clone());
        let first = popover.is_some_and(|p| self.marks.made_for_note.as_ref() == Some(&p.id));
        let edit = end(&mut self.marks)?;
        let target = self.highlight_target()?;
        let mut shown = self.pages.chapters.values().flat_map(|c| &c.highlights);
        let shown = shown.find(|h| h.id == edit.id).map(|h| h.note.clone());
        let mut store = self.marks.unsaved.begin(target, edit, base, first);
        store.shown = shown;
        Some(store)
    }

    pub fn begin_note_edit(&mut self) -> Option<String> {
        let note = self.marks.begin_note_edit()?;
        self.marks.both_texts = None;
        self.marks.in_check = false;
        let target = self.highlight_target();
        let popover = self.marks.popover.as_mut()?;
        let kept =
            (target.as_ref()).and_then(|target| self.marks.unsaved.kept(target, &popover.id));
        self.marks.kept_text = kept.as_ref().and_then(|kept| kept.note.text.clone());
        let Some((kept, text)) = kept.and_then(|kept| Some((kept.clone(), kept.note.text?))) else {
            if let Some(target) = target {
                self.marks
                    .unsaved
                    .open_field(&target, &popover.id, &popover.note);
            }
            return Some(note);
        };
        if kept.note.replaces.contains(&popover.note) || note == text {
            if kept.failure.is_none() {
                // The library gets this text: the note of the page is old.
                popover.note = Some(text.clone());
            }
            return Some(text);
        }
        let shown = if note.is_empty() {
            text
        } else {
            format!("{note}\n\n{text}")
        };
        self.marks.both_texts = Some(shown.clone());
        Some(shown)
    }

    pub fn reopen_note(&mut self, store: &NoteStore) -> Option<String> {
        let id = &store.edit.id;
        let marks = &self.marks;
        if marks.popover.is_some() || marks.selection.is_some() || marks.lookup.is_some() {
            return None;
        }
        marks.unsaved.kept(&store.target, id)?;
        let chapter = self.chapter_of_highlight(id)?;
        let highlight = self.pages.placed_highlight(chapter, id)?.clone();
        if !self.open_highlight(&highlight) {
            return None;
        }
        if store.first && highlight.note.is_none() {
            self.marks.made_for_note = Some(id.clone());
        }
        self.begin_note_edit()
    }

    fn only_restores_an_older_note(&self, text: &str) -> bool {
        let Some(card) = &self.marks.popover else {
            return false;
        };
        self.marks.kept_text.is_none()
            && !self.marks.in_check
            && card.note.as_deref().unwrap_or_default() == text
            && self
                .chapter_of_highlight(&card.id)
                .and_then(|chapter| self.pages.placed_highlight(chapter, &card.id))
                .is_some_and(|placed| placed.note != card.note)
    }

    pub(super) fn keeps_text(&self, id: &str) -> bool {
        self.highlight_target()
            .is_some_and(|target| self.marks.unsaved.kept(&target, id).is_some())
    }

    pub fn edited_highlight(&self) -> Option<String> {
        let popover = self.marks.popover.as_ref().filter(|p| p.editing)?;
        Some(popover.id.clone())
    }

    pub fn forget_unsaved_note(&self, id: &str) {
        if let Some(target) = self.highlight_target() {
            self.marks.unsaved.forget(&target, id);
        }
    }
}

#[cfg(test)]
#[path = "unsaved_end_of_app_tests.rs"]
mod end_of_app_tests;
#[cfg(test)]
#[path = "unsaved_old_page_tests.rs"]
mod old_page_tests;
#[cfg(test)]
#[path = "unsaved_tests.rs"]
mod tests;
