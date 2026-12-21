//! Listening in the reader: the Listen button, the offer of a voice, the player bar, the
//! sentence that is spoken, and the page that follows it (`docs/reading/listening.md`,
//! "Listening in the reader"; `ReaderListening.dc.html`, `ReaderListenOffer.dc.html`).

use std::ops::Range;

use ryn_api::{
    DictionaryState, ListenRequest, ListenSource, ListenStart, ListenState, ListenStatus,
    ReaderBook, ReadingPosition, VoiceOption, VoicePack,
};

use crate::asks::Asks;
use crate::reader::source::Source;

/// The offer of the reader for a book whose language has no ready voice.
#[derive(Debug, Clone, PartialEq)]
pub enum ListenOffer {
    /// "Listen with a natural English voice? 92 MB", with Download; then its progress.
    Download(VoicePack),
    /// "No voices for Japanese yet."
    NoVoices,
}

/// What Book › Listen or Pause does ([`ReaderListen::play_pause`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayPause {
    /// The player bar is closed: listening starts at the place of the spread, as Listen
    /// of the top bar does.
    Start,
    Pause,
    Resume,
    /// The offer of a voice shows: nothing plays yet.
    Nothing,
}

/// What the reader knows of the voice of its book besides the voice that reads
/// (`listen::actions::book_voices`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookVoices {
    /// The id of the voice of its own of the book ("natural-emma"), from the voice chip or
    /// Edit details: the voice picker of the language does not change it.
    pub own: Option<String>,
    /// The name of the voice of the audiobook of the book on this computer ("Heart"): the
    /// reader plays the audiobook only in that voice.
    pub audiobook: Option<String>,
}

/// The component of listening of one reader.
#[derive(Debug, Clone, Default)]
pub struct ReaderListen {
    /// True from a click on Listen until listening stops: the player bar or the offer
    /// shows.
    pub open: bool,
    pub state: ListenState,
    pub offer: Option<ListenOffer>,
    /// The BCP 47 primary tag of the book's language, as the backend named it.
    pub language: String,
    /// The voices of the book's language that are ready: the menu of the voice chip.
    pub voices: Vec<VoiceOption>,
    /// The voice of its own of the book and the voice of its audiobook.
    pub book_voices: BookVoices,
    /// The place that the page followed last, with its chapter: the word that played, or
    /// its sentence before the voice names a word. The page follows only a new place, so
    /// the user can look elsewhere in between.
    pub followed: Option<(u32, Range<u32>)>,
    /// The polls of the state: a state that the reader asked for before the last choice of
    /// the voice menu is stale ([`ReaderListen::poll_mark`]).
    polls: Asks,
    /// True from a choice of the voice menu until its reply.
    choosing: bool,
}

/// The request to listen from `chapter` and `offset` of `book`. With `word`, listening
/// starts at the word of the offset (Listen from here), else at the start of its sentence.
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
    }
}

/// A place of the voice that is new since the last one that the page followed: a word,
/// or a sentence before the voice names a word ([`ReaderListen::spoken_place`]).
#[derive(Debug, Clone, PartialEq)]
pub struct NewPlace {
    /// Its chapter and its canonical range.
    pub place: (u32, Range<u32>),
    /// The place before it that the page followed, if any.
    pub previous: Option<(u32, Range<u32>)>,
}

/// True if the page goes to a new place of the voice. `new_shown`: the page shows the new
/// place. `previous_shown`: the page shows the place before it (`None` at the start
/// of listening, and after a jump). The page stays where the reader turned away from the
/// voice: the bar then offers "Back to the voice" and "Listen from this page"
/// (`ReaderListeningAway.dc.html`).
pub fn follows(new_shown: bool, previous_shown: Option<bool>) -> bool {
    !new_shown && previous_shown != Some(false)
}

/// True if the page waits for the voice at `word`, a word that the page does not show: the
/// word is before `shown` (the text of its chapter that the spread shows), and its sentence
/// `sentence` goes on into `shown`. Listening starts at the start of the sentence at the
/// top of the spread, and that sentence can start on the page before. The page does not
/// turn back to the first word and forward again, and the bar does not offer "Back to
/// voice" (`docs/ui/accessibility.md`, "The robots").
pub fn waits_for_voice(word: &Range<u32>, sentence: &Range<u32>, shown: &Range<u32>) -> bool {
    word.end <= shown.start && sentence.start < shown.end && shown.start < sentence.end
}

impl ReaderListen {
    /// True if a click on Listen starts listening: listening is not open yet.
    pub fn begin_open(&mut self) -> bool {
        if self.open {
            return false;
        }
        self.open = true;
        self.offer = None;
        self.followed = None;
        true
    }

    pub fn apply_start(&mut self, start: ListenStart) {
        match start {
            ListenStart::Started(voice) => {
                self.offer = None;
                self.state = ListenState {
                    status: ListenStatus::Preparing,
                    voice: Some(voice),
                    ..ListenState::default()
                };
            }
            ListenStart::Narration => {
                self.offer = None;
                self.state = ListenState {
                    status: ListenStatus::Preparing,
                    narration: true,
                    narrated: true,
                    ..ListenState::default()
                };
            }
            ListenStart::NoVoice { language, offer } => {
                self.language = language;
                self.offer = Some(match offer {
                    Some(pack) => ListenOffer::Download(pack),
                    None => ListenOffer::NoVoices,
                });
            }
        }
    }

    /// Takes a new state. Returns the place (the word) that is new since the last one that
    /// the page followed ([`follows`] decides if the page goes to it). A word near the end
    /// of a long sentence can turn the page before the next sentence starts.
    pub fn apply_state(&mut self, state: ListenState) -> Option<NewPlace> {
        let sentence = (
            state.chapter,
            state
                .word
                .clone()
                .filter(|w| w.end > w.start)
                .unwrap_or(state.start..state.end),
        );
        let new = matches!(state.status, ListenStatus::Playing)
            && state.end > state.start
            && self.followed.as_ref() != Some(&sentence);
        if matches!(state.status, ListenStatus::Off) && self.offer.is_none() {
            self.open = false;
        }
        self.state = state;
        if new {
            let previous = self.followed.replace(sentence.clone());
            return Some(NewPlace {
                place: sentence,
                previous,
            });
        }
        None
    }

    /// After a jump of the voice or of the page: the page follows the next sentence as
    /// at the start of listening.
    pub fn restart_follow(&mut self) {
        self.followed = None;
    }

    /// The sentence to highlight: its chapter and its canonical range. `None` while
    /// nothing plays or pauses.
    pub fn spoken(&self) -> Option<(u32, Range<u32>)> {
        let shows = self.open
            && matches!(
                self.state.status,
                ListenStatus::Playing | ListenStatus::Paused | ListenStatus::Preparing
            )
            && self.state.end > self.state.start;
        shows.then_some((self.state.chapter, self.state.start..self.state.end))
    }

    /// The language of the voice picker of the reader: the language of the offer, else
    /// that of the voice that reads ("en" for "en-GB"), else that of the book (`book`, as
    /// the book stores it: "eng" gives "en") while the narration of the book plays.
    pub fn picker_language(&self, book: Option<&str>) -> Option<String> {
        if !self.language.is_empty() {
            return Some(self.language.clone());
        }
        let primary = |tag: &str| tag.split(['-', '_']).next().map(str::to_owned);
        match &self.state.voice {
            Some(voice) => primary(&voice.tag),
            None => primary(book?).map(|code| ryn_api::voice::language_tag(&code)),
        }
    }

    /// The note of the menu of the voice chip while the book has an audiobook: the reader
    /// plays it only in its voice (`ReaderListeningVoiceAudiobook.dc.html`).
    pub fn audiobook_note(&self) -> Option<String> {
        self.book_voices
            .audiobook
            .as_deref()
            .map(super::model::audiobook_voice_note)
    }

    /// The word to highlight: the chapter of the sentence and the canonical range of the
    /// word that plays (`ListenState::word`). `None` while nothing plays or pauses, and
    /// before the voice names a word.
    pub fn spoken_word(&self) -> Option<(u32, Range<u32>)> {
        let (chapter, _) = self.spoken()?;
        let word = self.state.word.clone()?;
        (word.end > word.start).then_some((chapter, word))
    }

    /// The place of the voice that the page follows: the word that plays, else its
    /// sentence.
    pub fn spoken_place(&self) -> Option<(u32, Range<u32>)> {
        self.spoken_word().or_else(|| self.spoken())
    }

    /// True while the player bar shows.
    pub fn bar_shows(&self) -> bool {
        self.open && self.offer.is_none()
    }

    /// What Book › Listen or Pause and the play button do now.
    pub fn play_pause(&self) -> PlayPause {
        if !self.open {
            return PlayPause::Start;
        }
        if !self.bar_shows() {
            return PlayPause::Nothing;
        }
        if self.plays() {
            PlayPause::Pause
        } else {
            PlayPause::Resume
        }
    }

    /// True while the reader asks for the state of listening: listening goes on, or the
    /// voice of the offer downloads.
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

    /// True if the pause button shows: listening plays or prepares.
    pub fn plays(&self) -> bool {
        matches!(
            self.state.status,
            ListenStatus::Playing | ListenStatus::Preparing
        )
    }

    /// The new state of the pack of the offer. Returns true if it became ready: listening
    /// starts.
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
    }

    /// A choice of `voice` in the voice menu, before the reply of the backend: the state
    /// takes the voice at once, so the voice chip that gets the focus back as the menu
    /// closes says the new voice, not the old voice "(Automatic)" first. `sets_book`: the
    /// choice becomes the voice of the book, so the voice is no longer automatic. False if
    /// the menu does not offer `voice`.
    pub fn choose_voice(&mut self, voice: &str, sets_book: bool) -> bool {
        let Some(voice) = self.voices.iter().find(|v| v.id == voice).cloned() else {
            return false;
        };
        self.state.voice = Some(voice);
        self.state.narration = false;
        self.state.automatic = !sets_book;
        self.begin_choice();
        true
    }

    /// "Narration" of the voice menu, before the reply of the backend: the chip says
    /// "Narration" at once.
    pub fn choose_narration(&mut self) {
        self.state.narration = true;
        self.begin_choice();
    }

    fn begin_choice(&mut self) {
        self.polls.end_all();
        self.choosing = true;
    }

    /// The reply of a choice of the voice menu.
    pub fn apply_choice(&mut self, state: ListenState) -> Option<NewPlace> {
        self.choosing = false;
        self.apply_state(state)
    }

    /// A choice of the voice menu failed: the next state of the backend is taken again.
    pub fn choice_failed(&mut self) {
        self.choosing = false;
    }

    /// The mark of a request for the state of listening: `None` while a choice of the voice
    /// menu waits for its reply. A state that the backend gave before it had the choice
    /// would give the voice chip the old voice again.
    pub fn poll_mark(&self) -> Option<u64> {
        (!self.choosing).then_some(self.polls.last())
    }

    /// True if the reply of a request with `mark` ([`ReaderListen::poll_mark`]) is
    /// current: no choice of the voice menu came since the request.
    pub fn poll_is_current(&self, mark: Option<u64>) -> bool {
        mark.is_some() && mark == self.poll_mark()
    }
}

/// What a screen reader hears when listening starts: the voice by its spoken name ("Emma,
/// British, Natural", as the voice chip and the voice menu say it), and where the player
/// bar is. The Listen button alone says only "pressed".
pub fn spoken_start(state: &ListenState) -> String {
    let voice = super::model::spoken_voice_of(state);
    if voice.is_empty() {
        ryn_text::text!("reader-listen-started-no-voice").to_owned()
    } else {
        ryn_text::text!("reader-listen-started", voice = voice.as_str())
    }
}

/// What a screen reader hears when the voice goes into another chapter of `book`: the title
/// of the chapter in the table of contents ("Chapter: The Island Light"). `None` at the
/// start of listening, in the same chapter, and for a chapter without a title. Without it,
/// a listener cannot tell when the narration reaches the chapter that they wait for.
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

/// The name of the player bar for a screen reader, which Orca says each time the focus goes
/// into the bar: "Listening", the chapter of the sentence that plays (the entry of the
/// table of contents of `book` that holds it, `ryn_api::toc::current_entry`), and `left`,
/// the line of the time left that the bar shows ("12 min left in chapter"). The chapter is
/// said only while a sentence plays or pauses, and only if the table of contents has more
/// than one entry: one entry covers the whole text, and its title ("Start") names no
/// chapter. No control of the bar says the chapter or the time left, and Orca says no
/// description of a tool bar.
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
