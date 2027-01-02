use std::cmp::Ordering;
use std::ops::Range;

use ryn_api::{
    DictionaryState, ListenControl, ListenRequest, ListenSource, ListenStart, ListenState,
    ListenStatus, ListenTurn, ListenVoice, ReaderBook, ReadingPosition, VoiceOption, VoicePack,
};

use super::picker::{BookReads, PickerBook};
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
    /// What the user chose for this listening. `state` holds the other choices.
    pub voice: ListenVoice,
    /// While the library stores `voice`, a start that asks for the voice of the book gets the old one.
    open_stores: u32,
    /// Listen began before a page showed, and the voice starts at the top of that page.
    awaits_page: bool,
    pub followed: Option<(u32, Range<u32>)>,
    /// `followed` is a passage without word times, and the voice is somewhere in it.
    in_passage: bool,
    /// `followed`, as the page last went to it or stayed for it.
    answered: Option<(u32, Range<u32>)>,
    /// Only a move of the user sets it: a new layout, a load, or a page turn that runs also changes
    /// what shows.
    user_moved: bool,
    /// Of the last call to the voice.
    turn: ListenTurn,
    /// The calls of this listening without a reply: a state can be from before each of them.
    open_calls: u32,
    /// The start is one of the open calls.
    starting: bool,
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
        from: ReadingPosition::new(
            book.chapters
                .get(chapter as usize)
                .cloned()
                .unwrap_or_default(),
            offset,
        ),
        chapters: book.chapters.clone(),
        language: book.language.clone(),
        word,
        listening: 0,
        voice: ListenVoice::OfBook,
        paused: false,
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

    /// The turn of the "Stop" for the old voice.
    pub fn await_page(&mut self) -> ListenTurn {
        self.begin_open();
        self.restart_follow();
        self.show_no_place();
        self.awaits_page = true;
        self.begin_listening()
    }

    /// Each reply of the listening before it comes too late.
    fn begin_listening(&mut self) -> ListenTurn {
        self.turn = ListenTurn::begin();
        self.open_calls = 0;
        self.starting = false;
        self.turn
    }

    fn show_no_place(&mut self) {
        let shown = std::mem::take(&mut self.state);
        self.state = ListenState {
            status: match shown.status {
                ListenStatus::Paused => ListenStatus::Paused,
                _ => ListenStatus::Preparing,
            },
            voice: shown.voice,
            speed: shown.speed,
            narration: shown.narration,
            narrated: shown.narrated,
            automatic: shown.automatic,
            ..ListenState::default()
        };
    }

    pub fn awaits_page(&self) -> bool {
        self.awaits_page
    }

    pub fn is_paused(&self) -> bool {
        self.state.status == ListenStatus::Paused
    }

    /// The player shows the control at once. False: no voice needs it.
    pub fn show_control(&mut self, control: &ListenControl) -> bool {
        let has_voice = self.has_voice();
        match control {
            ListenControl::Pause => self.state.status = ListenStatus::Paused,
            ListenControl::Resume => self.state.status = ListenStatus::Preparing,
            ListenControl::Speed(speed) => self.state.speed = *speed,
            _ => {}
        }
        match control {
            ListenControl::Speed(_) => true,
            ListenControl::Forward | ListenControl::Back => has_voice && !self.starting,
            _ => has_voice,
        }
    }

    /// Also for a start without a reply. After a refused start, there is none.
    fn has_voice(&self) -> bool {
        !self.awaits_page && self.state.status != ListenStatus::Off
    }

    /// A new place goes to the voice, not to a new start.
    pub fn can_seek(&self) -> bool {
        self.bar_shows()
            && self.has_voice()
            && !self.starting
            && !matches!(self.state.status, ListenStatus::Failed(_))
    }

    /// [`Self::end_call`] gets the turn back with the reply.
    pub fn begin_call(&mut self) -> ListenTurn {
        self.open_calls += 1;
        self.turn = self.turn.next();
        self.turn
    }

    /// True: the reply of the last call, and no other call is open. Its state is the newest one.
    pub fn end_call(&mut self, turn: ListenTurn) -> bool {
        if turn.listening != self.turn.listening {
            return false;
        }
        self.open_calls -= 1;
        self.open_calls == 0 && turn == self.turn
    }

    /// The old place plays until the seek ends, so only its reply restarts the follow.
    pub fn end_seek(&mut self, turn: ListenTurn) {
        if turn.listening == self.turn.listening {
            self.restart_follow();
        }
    }

    pub fn begin_store(&mut self) {
        self.open_stores += 1;
    }

    pub fn end_store(&mut self) {
        self.open_stores = self.open_stores.saturating_sub(1);
        if !self.open {
            self.forget_stored_voice();
        }
    }

    fn forget_stored_voice(&mut self) {
        if self.open_stores == 0 {
            self.voice = ListenVoice::OfBook;
        }
    }

    /// The library did not store the voice, so the next start takes the voice that it has.
    pub fn choice_failed(&mut self, turn: ListenTurn) {
        if turn.listening == self.turn.listening {
            self.voice = ListenVoice::OfBook;
        }
    }

    /// The request takes the turn, the voice, and the pause.
    pub fn begin_start(&mut self) -> ListenTurn {
        self.awaits_page = false;
        self.show_no_place();
        let turn = self.begin_listening();
        self.open_calls = 1;
        self.starting = true;
        turn
    }

    /// False: the player closed, or a later start began.
    pub fn end_start(&mut self, start: ListenTurn) -> bool {
        let is_current = start.listening == self.turn.listening;
        self.end_call(start);
        self.starting &= !is_current;
        is_current
    }

    pub fn start_failed(&mut self) {
        // The backend can know the refused listening, and a state of it would close the player.
        self.begin_listening();
        self.state.status = ListenStatus::Off;
    }

    pub fn apply_start(&mut self, start: ListenStart) {
        match start {
            ListenStart::Stopped => {
                self.close();
            }
            ListenStart::Started(voice) => {
                if !self.show_started() {
                    self.state.voice = Some(voice);
                    self.state.narration = false;
                    self.state.narrated = false;
                }
            }
            ListenStart::Narration => {
                if !self.show_started() {
                    self.state.voice = None;
                    self.state.narration = true;
                }
                self.state.narrated = true;
            }
            ListenStart::NoVoice { language, offer } => {
                self.state.status = ListenStatus::Off;
                self.language = language;
                self.offer = Some(match offer {
                    Some(pack) => ListenOffer::Download(pack),
                    None => ListenOffer::NoVoices,
                });
            }
        }
    }

    /// True: the player already shows what the user chose, which can be newer than the start.
    fn show_started(&mut self) -> bool {
        self.offer = None;
        self.show_no_place();
        match &self.voice {
            ListenVoice::OfBook => false,
            ListenVoice::Voice(id) => self.state.voice.as_ref().is_some_and(|v| v.id == *id),
            ListenVoice::Narration => self.state.narration,
        }
    }

    pub fn apply_state(&mut self, mut state: ListenState) -> Option<NewPlace> {
        match state.listening.cmp(&self.turn.listening) {
            _ if self.awaits_page => return None,
            Ordering::Less => return None,
            Ordering::Equal => {}
            // The voice reads for another window now.
            Ordering::Greater => state = ListenState::default(),
        }
        if matches!(state.status, ListenStatus::Off) && self.offer.is_none() {
            self.close();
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
            ListenStatus::Failed(_) | ListenStatus::Ended | ListenStatus::Off => PlayPause::Start,
            ListenStatus::Paused => PlayPause::Resume,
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

    /// The one end of a listening. It keeps only what is of the book. Gives the turn of the "Stop":
    /// `None` if this window has no voice, because another window can have one.
    pub fn close(&mut self) -> Option<ListenTurn> {
        let stop = (self.state.status != ListenStatus::Off).then(|| self.turn.next());
        let ended = std::mem::take(self);
        *self = ReaderListen {
            voices: ended.voices,
            book_voices: ended.book_voices,
            read_only: ended.read_only,
            voice: ended.voice,
            open_stores: ended.open_stores,
            ..ReaderListen::default()
        };
        self.forget_stored_voice();
        self.begin_listening();
        stop
    }

    /// The voice chip gets the focus back before the backend replies, so the state takes the voice
    /// at once.
    pub fn choose_voice(&mut self, voice: &str, sets_book: bool) -> bool {
        self.voice = ListenVoice::Voice(voice.to_owned());
        let Some(voice) = self.voices.iter().find(|v| v.id == voice).cloned() else {
            return false;
        };
        self.state.voice = Some(voice);
        self.state.narration = false;
        self.state.automatic = !sets_book;
        true
    }

    pub fn choose_narration(&mut self) {
        self.state.narration = true;
        self.voice = ListenVoice::Narration;
    }

    /// `None`: the backend can still answer with a state from before an open call.
    pub fn poll_mark(&self) -> Option<ListenTurn> {
        (self.open_calls == 0).then_some(self.turn)
    }

    pub fn poll_is_current(&self, mark: Option<ListenTurn>) -> bool {
        mark.is_some() && mark == self.poll_mark()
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
