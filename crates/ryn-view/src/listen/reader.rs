use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{
    DictionaryState, ListenControl, ListenRequest, ListenSource, ListenStart, ListenState,
    ListenStatus, ReaderBook, ReadingPosition, VoiceOption, VoicePack,
};

use super::picker::{BookReads, PickerBook};
use crate::asks::Asks;
use crate::reader::source::Source;

#[derive(Debug, Clone, PartialEq)]
pub enum ListenOffer {
    Download(VoicePack),
    NoVoices,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayPause {
    Start,
    Pause,
    Resume,
    Nothing,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookVoices {
    pub own: Option<String>,
    pub audiobook: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ReaderListen {
    pub open: bool,
    pub state: ListenState,
    pub offer: Option<ListenOffer>,
    pub language: String,
    pub start_word: Option<(u32, u32)>,
    pub voices: Vec<VoiceOption>,
    pub book_voices: BookVoices,
    pub read_only: bool,
    pub next_start_voice: Option<String>,
    /// Listen began before a page showed, and the voice starts at the top of that page.
    awaits_page: bool,
    /// The last start has no reply yet, so each state of the backend can be from before it.
    starting: bool,
    starts: Asks,
    /// The session of the last start gets the voice or the speed after its reply.
    chose_voice: bool,
    chose_speed: bool,
    pub followed: Option<(u32, Range<u32>)>,
    /// `followed` is a passage without word times, and the voice is somewhere in it.
    in_passage: bool,
    /// `followed`, as the page last went to it or stayed for it.
    answered: Option<(u32, Range<u32>)>,
    /// Only a move of the user sets it: a new layout, a load, or a page turn that runs also changes
    /// what shows.
    user_moved: bool,
    polls: Asks,
    choosing: bool,
    stopped: Arc<AtomicBool>,
}

pub fn request(
    book: &ReaderBook,
    source: &Source,
    chapter: u32,
    offset: u32,
    word: bool,
) -> ListenRequest {
    let source = match source {
        Source::Library(library) => ListenSource::Book {
            library: library.clone(),
            book: book.book,
        },
        Source::File(file) => ListenSource::File(*file),
    };
    ListenRequest {
        source,
        from: ReadingPosition {
            chapter: book
                .chapters
                .get(chapter as usize)
                .cloned()
                .unwrap_or_default(),
            offset,
        },
        chapters: book.chapters.clone(),
        language: book.language.clone(),
        word,
        voice: None,
    }
}

pub fn listening_language(book: &ReaderBook) -> String {
    book.language
        .clone()
        .unwrap_or_else(|| ryn_api::voice::DEFAULT_LANGUAGE_TAG.to_owned())
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewPlace {
    pub place: (u32, Range<u32>),
    pub previous: Option<(u32, Range<u32>)>,
}

impl NewPlace {
    /// A voice that went back read nothing between the two places.
    fn read(&self) -> [((u32, u32), (u32, u32)); 2] {
        let ends =
            |(chapter, range): &(u32, Range<u32>)| ((*chapter, range.start), (*chapter, range.end));
        let now = ends(&self.place);
        let before = self.previous.as_ref().map_or(now, ends);
        if before.0 <= now.0 {
            [(before.0, now.1); 2]
        } else {
            [before, now]
        }
    }

    pub fn comes_to(&self, shown: &[(u32, Range<u32>)]) -> bool {
        let (chapter, range) = &self.place;
        let went_on = self
            .previous
            .as_ref()
            .is_some_and(|(of, before)| (*of, before.start) <= (*chapter, range.start));
        let first = shown.iter().map(|(of, range)| (*of, range.start)).min();
        went_on && first.is_some_and(|first| (*chapter, range.end) <= first)
    }

    pub fn read_past(&self, place: (u32, u32)) -> bool {
        let mut read = self.read().into_iter();
        read.any(|(from, to)| from <= place && place <= to)
    }

    pub fn read_some_of(&self, shown: &[(u32, Range<u32>)]) -> bool {
        let read = self.read();
        shown.iter().any(|(chapter, range)| {
            read.iter()
                .any(|(from, to)| (*chapter, range.start) < *to && *from < (*chapter, range.end))
        })
    }
}

/// Listening starts at the start of the top sentence of the spread, which can be on the page
/// before.
/// Without the wait, the page turns back to its first word and forward again.
pub fn waits_for_voice(word: &Range<u32>, sentence: &Range<u32>, shown: &Range<u32>) -> bool {
    word.end <= shown.start && sentence.start < shown.end && shown.start < sentence.end
}

impl ReaderListen {
    pub fn begin_open(&mut self) -> bool {
        if self.open {
            return false;
        }
        self.open = true;
        self.offer = None;
        self.followed = None;
        true
    }

    pub fn await_page(&mut self) {
        self.begin_open();
        // A start from before the wait would sound in it.
        self.stopped.store(true, Ordering::SeqCst);
        self.restart_follow();
        self.start_with(ListenState::default());
        self.starting = false;
        self.awaits_page = true;
    }

    pub fn awaits_page(&self) -> bool {
        self.awaits_page
    }

    pub fn is_paused(&self) -> bool {
        self.state.status == ListenStatus::Paused
    }

    /// True: the backend stores the choice.
    pub fn control_in_wait(&mut self, control: &ListenControl) -> bool {
        match control {
            ListenControl::Pause => self.state.status = ListenStatus::Paused,
            ListenControl::Resume => self.state.status = ListenStatus::Preparing,
            ListenControl::Speed(speed) => {
                self.state.speed = *speed;
                self.chose_speed = self.starting;
            }
            _ => {}
        }
        matches!(control, ListenControl::Speed(_))
    }

    pub fn before_start(&self) -> bool {
        self.awaits_page || self.starting
    }

    /// Also after a refused start.
    pub fn has_no_session(&self) -> bool {
        self.before_start() || (self.bar_shows() && self.state.status == ListenStatus::Off)
    }

    pub fn start_failed(&mut self, start: u64) {
        if self.end_start(start) {
            self.state.status = ListenStatus::Off;
        }
    }

    /// False: the player closed, or a later start began.
    pub fn end_start(&mut self, start: u64) -> bool {
        let is_current = self.starting && self.starts.is_latest(start);
        if is_current {
            self.starting = false;
            // No state that the backend was asked for before this reply changes the player.
            self.polls.end_all();
            self.choosing = false;
        }
        is_current
    }

    pub fn begin_start(&mut self) -> (u64, Arc<AtomicBool>) {
        self.awaits_page = false;
        let shown = std::mem::take(&mut self.state);
        self.state = ListenState {
            status: status_before_start(&shown),
            voice: shown.voice,
            speed: shown.speed,
            narration: shown.narration,
            narrated: shown.narrated,
            automatic: shown.automatic,
            ..ListenState::default()
        };
        // The request holds a voice, but not the narration.
        self.chose_voice &= self.state.narration;
        if self.stopped.load(Ordering::SeqCst) {
            self.stopped = Arc::default();
        }
        self.starting = true;
        (self.starts.ask(), self.stopped.clone())
    }

    pub fn apply_start(&mut self, start: ListenStart) {
        match start {
            ListenStart::Stopped => {
                self.open = false;
                self.state.status = ListenStatus::Off;
            }
            ListenStart::Started(voice) => self.start_with(ListenState {
                voice: Some(voice),
                ..ListenState::default()
            }),
            ListenStart::Narration => self.start_with(ListenState {
                narration: true,
                narrated: true,
                ..ListenState::default()
            }),
            ListenStart::NoVoice { language, offer } => {
                self.language = language;
                self.state.status = ListenStatus::Off;
                self.offer = Some(match offer {
                    Some(pack) => ListenOffer::Download(pack),
                    None => ListenOffer::NoVoices,
                });
            }
        }
    }

    fn start_with(&mut self, started: ListenState) {
        self.offer = None;
        let shown = std::mem::take(&mut self.state);
        self.state = ListenState {
            status: status_before_start(&shown),
            speed: shown.speed,
            ..started
        };
        if self.chose_voice {
            self.state.voice = shown.voice;
            self.state.narration = shown.narration;
            self.state.automatic = shown.automatic;
        }
    }

    /// What the user chose between a start and its reply. The caller sends it to the backend and
    /// gives the reply to [`Self::apply_choice`].
    pub fn take_choices(&mut self) -> Vec<ListenControl> {
        self.next_start_voice = None;
        let mut choices = Vec::new();
        if self.is_paused() {
            choices.push(ListenControl::Pause);
        }
        if std::mem::take(&mut self.chose_voice) {
            choices.extend(match &self.state.voice {
                _ if self.state.narration => Some(ListenControl::Narration),
                voice => voice.as_ref().map(|v| ListenControl::Voice(v.id.clone())),
            });
        }
        if std::mem::take(&mut self.chose_speed) {
            choices.push(ListenControl::Speed(self.state.speed));
        }
        if !choices.is_empty() {
            self.begin_choice();
        }
        choices
    }

    pub fn apply_state(&mut self, state: ListenState) -> Option<NewPlace> {
        if self.before_start() {
            return None;
        }
        let mut sentence = (
            state.chapter,
            state
                .word
                .clone()
                .filter(|w| w.end > w.start)
                .unwrap_or(state.start..state.end),
        );
        let plays = matches!(state.status, ListenStatus::Playing);
        // Without `followed`, it can be the end of the narrator before this one.
        let ends_passage =
            state.passage && matches!(state.status, ListenStatus::Ended) && self.followed.is_some();
        if ends_passage {
            sentence.1.start = sentence.1.end.saturating_sub(1);
        }
        let new = (plays || ends_passage)
            && state.end > state.start
            && self.followed.as_ref() != Some(&sentence);
        if matches!(state.status, ListenStatus::Off) && self.offer.is_none() {
            self.open = false;
        }
        self.state = state;
        if new {
            self.in_passage = plays && self.state.passage;
            let previous = self.followed.replace(sentence.clone());
            return Some(NewPlace {
                place: sentence,
                previous,
            });
        }
        None
    }

    pub fn restart_follow(&mut self) {
        self.followed = None;
        self.answered = None;
        self.user_moved = false;
    }

    /// Each move of the page calls it. After a move for the voice, the caller calls [`Self::page_follows`].
    pub fn page_moved(&mut self) {
        self.user_moved = true;
        self.answered = self.followed.clone();
    }

    pub fn page_follows(&mut self) {
        self.user_moved = false;
    }

    pub fn user_moved(&self) -> bool {
        self.user_moved
    }

    /// The user moved the voice back, not only to the start of its sentence.
    pub fn went_back(&self) -> bool {
        let (Some((of, before)), Some((chapter, sentence))) = (&self.answered, self.spoken())
        else {
            return false;
        };
        (chapter, sentence.end) <= (*of, before.start)
    }

    pub fn heard(&self) -> Option<NewPlace> {
        Some(NewPlace {
            place: self.followed.clone()?,
            previous: self.answered.clone(),
        })
    }

    /// The last place of `followed` that the voice surely read.
    pub fn read_to(&self) -> Option<u32> {
        let (_, range) = self.followed.as_ref().filter(|_| !self.in_passage)?;
        Some(range.end.saturating_sub(1).max(range.start))
    }

    pub fn answer(&mut self) {
        self.answered = self.followed.clone();
    }

    pub fn is_answered(&self) -> bool {
        self.answered == self.followed
    }

    pub fn spoken(&self) -> Option<(u32, Range<u32>)> {
        let shows = self.open
            && matches!(
                self.state.status,
                ListenStatus::Playing | ListenStatus::Paused | ListenStatus::Preparing
            )
            && self.state.end > self.state.start;
        shows.then_some((self.state.chapter, self.state.start..self.state.end))
    }

    pub fn picker_language(&self, book: &str) -> String {
        if !self.language.is_empty() {
            return self.language.clone();
        }
        let primary = |tag: &str| tag.split(['-', '_']).next().unwrap_or(tag).to_owned();
        match &self.state.voice {
            Some(voice) => primary(&voice.tag),
            None => ryn_api::voice::language_tag(&primary(book)),
        }
    }

    pub fn picker_book(&self, title: &str) -> PickerBook {
        let reads = if self.state.narration {
            Some(BookReads::Narration)
        } else {
            self.state.voice.clone().map(BookReads::Voice)
        };
        PickerBook {
            title: title.to_owned(),
            own_voice: self.book_voices.own.clone(),
            reads,
        }
    }

    pub fn audiobook_note(&self) -> Option<String> {
        self.book_voices
            .audiobook
            .as_deref()
            .map(super::model::audiobook_voice_note)
    }

    pub fn spoken_word(&self) -> Option<(u32, Range<u32>)> {
        let (chapter, _) = self.spoken()?;
        let word = self.state.word.clone()?;
        (word.end > word.start).then_some((chapter, word))
    }

    pub fn spoken_place(&self) -> Option<(u32, Range<u32>)> {
        self.spoken_word().or_else(|| self.spoken())
    }

    pub fn bar_shows(&self) -> bool {
        self.open && self.offer.is_none()
    }

    pub fn play_pause(&self) -> PlayPause {
        if !self.open {
            return PlayPause::Start;
        }
        if !self.bar_shows() {
            return PlayPause::Nothing;
        }
        match self.state.status {
            ListenStatus::Playing | ListenStatus::Preparing => PlayPause::Pause,
            ListenStatus::Paused => PlayPause::Resume,
            ListenStatus::Failed(_) | ListenStatus::Ended | ListenStatus::Off => PlayPause::Start,
        }
    }

    pub fn polls(&self) -> bool {
        if !self.open {
            return false;
        }
        match &self.offer {
            Some(ListenOffer::Download(pack)) => matches!(
                pack.state,
                DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
            ),
            Some(ListenOffer::NoVoices) => false,
            None => !matches!(self.state.status, ListenStatus::Off),
        }
    }

    pub fn plays(&self) -> bool {
        matches!(
            self.state.status,
            ListenStatus::Playing | ListenStatus::Preparing
        )
    }

    pub fn apply_offer_pack(&mut self, pack: Option<VoicePack>) -> bool {
        let Some(pack) = pack else {
            return false;
        };
        if !matches!(self.offer, Some(ListenOffer::Download(_))) {
            return false;
        }
        let ready = pack.state == DictionaryState::Ready;
        self.offer = Some(ListenOffer::Download(pack));
        ready
    }

    pub fn close(&mut self) {
        self.open = false;
        self.offer = None;
        self.followed = None;
        self.state = ListenState::default();
        self.choosing = false;
        self.starting = false;
        self.awaits_page = false;
        self.next_start_voice = None;
        self.chose_speed = false;
        self.stopped.store(true, Ordering::SeqCst);
    }

    /// The voice chip gets the focus back before the backend replies, so the state takes the voice
    /// at once.
    pub fn choose_voice(&mut self, voice: &str, sets_book: bool) -> bool {
        let Some(voice) = self.voices.iter().find(|v| v.id == voice).cloned() else {
            return false;
        };
        self.choose(Some(voice.id.clone()));
        self.state.voice = Some(voice);
        self.state.narration = false;
        self.state.automatic = !sets_book;
        true
    }

    pub fn choose_narration(&mut self) {
        self.state.narration = true;
        self.choose(None);
    }

    fn choose(&mut self, voice: Option<String>) {
        if self.has_no_session() {
            self.next_start_voice = voice;
            self.chose_voice = !self.awaits_page;
        } else {
            self.begin_choice();
        }
    }

    fn begin_choice(&mut self) {
        self.polls.end_all();
        self.choosing = true;
    }

    pub fn choice_mark(&self) -> u64 {
        self.polls.last()
    }

    pub fn apply_choice(&mut self, choice: u64, state: ListenState) -> Option<NewPlace> {
        if !self.polls.is_latest(choice) {
            return None;
        }
        self.choosing = false;
        self.apply_state(state)
    }

    pub fn begin_seek(&mut self) -> u64 {
        self.begin_choice();
        self.choice_mark()
    }

    /// The old place plays until the seek ends, so only its reply restarts the follow.
    pub fn apply_seek(&mut self, seek: u64, state: ListenState) -> Option<NewPlace> {
        if !self.polls.is_latest(seek) {
            return None;
        }
        self.restart_follow();
        self.apply_choice(seek, state)
    }

    pub fn choice_failed(&mut self, choice: u64) {
        if self.polls.is_latest(choice) {
            self.choosing = false;
        }
    }

    /// A state from before the backend had the choice would give the voice chip the old voice
    /// again.
    pub fn poll_mark(&self) -> Option<u64> {
        (!self.choosing && !self.has_no_session()).then_some(self.polls.last())
    }

    pub fn poll_is_current(&self, mark: Option<u64>) -> bool {
        mark.is_some() && mark == self.poll_mark()
    }
}

fn status_before_start(shown: &ListenState) -> ListenStatus {
    match shown.status {
        ListenStatus::Paused => ListenStatus::Paused,
        _ => ListenStatus::Preparing,
    }
}

pub fn spoken_start(state: &ListenState) -> String {
    let voice = super::model::spoken_voice_of(state);
    if voice.is_empty() {
        ryn_text::text!("reader-listen-started-no-voice").to_owned()
    } else {
        ryn_text::text!("reader-listen-started", voice = voice.as_str())
    }
}

pub fn spoken_chapter(book: &ReaderBook, new: &NewPlace) -> Option<String> {
    let (chapter, _) = &new.place;
    let (before, _) = new.previous.as_ref()?;
    if before == chapter {
        return None;
    }
    let title = book.toc.iter().find(|entry| entry.chapter == *chapter)?;
    Some(ryn_text::text!(
        "reader-listen-chapter",
        title = title.title.as_str()
    ))
}

/// Orca says no description of a tool bar, so the name holds the chapter and the time left.
/// A single entry covers the whole text, and its title ("Start") names no chapter.
pub fn spoken_player(book: &ReaderBook, state: &ListenState, left: Option<&str>) -> String {
    let named = matches!(
        state.status,
        ListenStatus::Playing | ListenStatus::Paused | ListenStatus::Preparing
    ) && state.end > state.start
        && book.toc.len() > 1;
    let entry = if named {
        ryn_api::toc::current_entry(&book.toc, state.chapter, state.start)
    } else {
        None
    };
    let chapter = entry
        .and_then(|i| book.toc.get(i))
        .map(|entry| entry.title.trim())
        .filter(|title| !title.is_empty());
    let left = left.map(str::trim).filter(|left| !left.is_empty());
    match (chapter, left) {
        (Some(chapter), Some(left)) => ryn_text::text!(
            "reader-listen-player-chapter-left",
            chapter = chapter,
            left = left
        ),
        (Some(chapter), None) => {
            ryn_text::text!("reader-listen-player-chapter", chapter = chapter)
        }
        (None, Some(left)) => ryn_text::text!("reader-listen-player-left", left = left),
        (None, None) => ryn_text::text!("reader-listen-player").to_owned(),
    }
}

#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
