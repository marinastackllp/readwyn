//! The lookup of the reader (`ReaderLookup` in the design system): the data of the popover,
//! the actions of a lookup, the saved word, the speech, and the choice of a dictionary.

use std::ops::Range;

use ryn_api::reading_place::{lookup_ranges, paragraph_at};
use ryn_api::server::size_label;
use ryn_api::{
    ApiResult, Backend, BookId, DictionaryInfo, DictionaryState, Entry, LibraryId, Lookup,
    PartOfSpeech, Sense, Timestamp, WordBook, word_key,
};

use ryn_text::text;

use super::model::{ReaderMarks, ReaderModel};
use super::selection::{MenuItem, MenuTarget, marked_range, shown_menu_items};
use crate::download_line::DownloadLine;
use crate::settings::state::dictionary_line;

/// The most words of a selection that the selection popover offers to look up: a lookup
/// tries a phrase of two to four words.
pub const LOOK_UP_WORDS: usize = 4;

/// The text that a lookup looked up: the paragraph, the position in it, and the
/// canonical offset of each of its characters. A pick of another dictionary looks the
/// text up again.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LookupContext {
    pub paragraph: String,
    pub position: u32,
    pub offsets: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LookupPopover {
    pub lookup: Lookup,
    /// The reading that shows: the tab that is on.
    pub reading: usize,
    /// The canonical-text range of each reading in the current chapter.
    pub ranges: Vec<Range<u32>>,
    pub context: LookupContext,
    /// True while the menu of the dictionaries is open.
    pub picking: bool,
    /// True while the term of the reading that shows is spoken.
    pub speaking: bool,
}

impl LookupPopover {
    /// A popover that shows reading `reading`, with the menu of the dictionaries closed
    /// and no speech.
    pub fn new(
        lookup: Lookup,
        reading: usize,
        ranges: Vec<Range<u32>>,
        context: LookupContext,
    ) -> LookupPopover {
        LookupPopover {
            lookup,
            reading,
            ranges,
            context,
            picking: false,
            speaking: false,
        }
    }

    /// The popover of the reply of a lookup, on its first reading. It is `None` if the reply
    /// has no reading, or if a reading has no place in the paragraph.
    pub fn from_reply(found: Option<Lookup>, context: LookupContext) -> Option<LookupPopover> {
        let found = found.filter(|l| !l.readings.is_empty())?;
        let ranges = lookup_ranges(&found, &context.offsets)?;
        Some(LookupPopover::new(found, 0, ranges, context))
    }

    /// The range of the term that the page marks while the popover is open: the reading that
    /// shows. The mark is not a highlight and is not stored.
    pub fn marked(&self) -> Option<Range<u32>> {
        self.ranges.get(self.reading).cloned()
    }

    /// True if the popover shows the readings as tabs: a dictionary is ready, and the text
    /// has two readings or more.
    pub fn has_tabs(&self) -> bool {
        !self.lookup.no_dictionary() && self.lookup.readings.len() >= 2
    }

    /// The word at the top of the popover: the headword of the entry of the reading that
    /// shows, else the text of the reading.
    pub fn headword(&self) -> Option<String> {
        let reading = self.lookup.readings.get(self.reading)?;
        Some(
            reading
                .entry
                .as_ref()
                .map_or(reading.text.clone(), |e| e.headword.clone()),
        )
    }

    /// The text of the page for "Looked up wadded": only if the headword is another form of
    /// the text, and the popover has no tabs.
    pub fn looked_up_from(&self) -> Option<String> {
        let reading = self.lookup.readings.get(self.reading)?;
        let headword = self.headword()?;
        (!self.has_tabs()
            && reading.entry.is_some()
            && word_key(&headword) != word_key(&reading.text))
        .then(|| reading.text.clone())
    }

    /// True if the popover has the save button. A term without an entry cannot be saved.
    /// Without a ready dictionary the word can be saved: My Words shows its entry later. A
    /// saved term keeps its button "In My Words", which removes it. Private reading saves
    /// nothing.
    pub fn can_save(&self, private: bool) -> bool {
        let shown = self.lookup.readings.get(self.reading);
        let entry = shown.is_some_and(|r| r.entry.is_some());
        let saved = shown.is_some_and(|r| r.saved);
        (entry || saved || self.lookup.no_dictionary()) && !private
    }
}

/// The right-click menu of text (`ReaderMenu`): one "Look up" item for each reading of the
/// word under the pointer, then the actions on its target, a selection or a highlight.
#[derive(Debug, Clone, PartialEq)]
pub struct WordMenu {
    /// The readings of the word under the pointer; none without an entry.
    pub lookup: Lookup,
    pub ranges: Vec<Range<u32>>,
    pub context: LookupContext,
    pub target: MenuTarget,
    /// Private reading: the menu has no item that changes a highlight or a note.
    pub private: bool,
}

impl WordMenu {
    /// The menu of a word without a paragraph to look it up in: it has no "Look up" item.
    pub fn without_readings(target: MenuTarget, private: bool) -> WordMenu {
        WordMenu {
            lookup: Lookup::default(),
            ranges: Vec::new(),
            context: LookupContext::default(),
            target,
            private,
        }
    }

    /// The menu of the reply of [`open_menu`], with the readings of [`menu_readings`].
    pub fn from_reply(
        found: Option<Lookup>,
        context: LookupContext,
        target: MenuTarget,
        private: bool,
    ) -> WordMenu {
        let (lookup, ranges) = menu_readings(found, &context.offsets);
        WordMenu {
            lookup,
            ranges,
            context,
            target,
            private,
        }
    }

    /// The range of the term that the page marks while the menu is open. The mark is not a
    /// highlight and is not stored.
    pub fn marked(&self) -> Option<Range<u32>> {
        marked_range(&self.target, &self.ranges)
    }

    /// The lines of the menu; `None` is a hairline.
    pub fn items(&self) -> Vec<Option<MenuItem>> {
        shown_menu_items(&self.target, self.lookup.readings.len(), self.private)
    }

    /// The lookup popover of reading `index`. A menu without that reading has none.
    pub fn into_popover(self, index: usize) -> Option<LookupPopover> {
        (index < self.lookup.readings.len())
            .then(|| LookupPopover::new(self.lookup, index, self.ranges, self.context))
    }
}

/// The origin of an entry: its own, else the origin of the entry that holds it.
pub fn entry_origin(entry: &Entry) -> Option<String> {
    entry
        .origin
        .clone()
        .or_else(|| entry.parent.as_ref().and_then(|p| p.origin.clone()))
}

/// The derivatives of an entry on one line: "waddedly adverb · waddedness noun". `None` if
/// the entry has none.
pub fn derivatives_text(entry: &Entry) -> Option<String> {
    if entry.derivatives.is_empty() {
        return None;
    }
    Some(
        entry
            .derivatives
            .iter()
            .map(|d| format!("{} {}", d.word, d.part_of_speech))
            .collect::<Vec<_>>()
            .join(" · "),
    )
}

/// The button of the popover while no dictionary is ready.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    /// "Download Open English WordNet": the download of Settings › Reading.
    Download,
    /// "Stop": the download goes on.
    Stop,
    /// "Try again": the download failed.
    TryAgain,
}

/// What the popover shows while no dictionary is ready (`LinuxReaderLookup.dc.html`,
/// and the states of the download of `SettingsWordNet.dc.html`): a title, a line,
/// and a button for the dictionary that the app downloads.
#[derive(Debug, Clone, PartialEq)]
pub struct NoDictionary {
    pub title: String,
    pub line: Option<DownloadLine>,
    /// The button, and the name of the dictionary that it acts on.
    pub offer: Option<(Offer, String)>,
    /// The name of the progress bar of the line for a screen reader: what the download does
    /// now ("Downloading Open English WordNet", "Getting Open English WordNet ready"), not only "2 percent".
    /// The second run of the bar starts again at 49 percent, and its name says what it does
    /// too.
    pub progress: Option<String>,
    /// True while the download that the popover offered ends: the app gets the dictionary
    /// ready, or it is ready, and no button shows. The focus stays in the dialog: on the
    /// progress bar, else on the title. Otherwise the Stop button that has the focus goes,
    /// and the focus falls to the page behind the dialog.
    pub waiting: bool,
}

impl NoDictionary {
    pub fn label(&self) -> Option<String> {
        self.offer.as_ref().map(|(offer, name)| match offer {
            Offer::Download => text!("reader-lookup-download", name = name.as_str()),
            Offer::Stop => text!("reader-lookup-stop").to_owned(),
            Offer::TryAgain => text!("reader-lookup-try-again").to_owned(),
        })
    }

    /// The name of the button for a screen reader: "Stop" says what it stops ("Stop
    /// downloading Open English WordNet"), so that the new name of the focused button says that the
    /// download started. The other buttons say their label.
    pub fn spoken_label(&self) -> Option<String> {
        match &self.offer {
            Some((Offer::Stop, name)) => {
                Some(text!("reader-lookup-stop-spoken", name = name.as_str()))
            }
            _ => self.label(),
        }
    }
}

/// The name of the progress bar of a dictionary for a screen reader: what goes on, in each
/// phase of the job ("Downloading Open English WordNet", "Getting Open English WordNet ready"). The popover of
/// Look Up and the row of the dictionary in Settings › Reading give their bars this name.
/// `None` while the dictionary has no progress bar.
pub fn dictionary_progress(info: &DictionaryInfo) -> Option<String> {
    let name = info.name.as_str();
    match &info.state {
        DictionaryState::Downloading { .. } => {
            Some(text!("reader-lookup-downloading", name = name))
        }
        DictionaryState::Finishing { .. } => {
            Some(text!("reader-lookup-getting-ready-spoken", name = name))
        }
        _ => None,
    }
}

/// The popover without a ready dictionary, for the dictionaries of this computer: it
/// offers the first dictionary that the app downloads. `system` is the value of `$system`:
/// "mac", "windows", or "linux". On every system other than macOS, the line says first that
/// the system has no dictionary of its own.
pub fn no_dictionary(
    dictionaries: &[DictionaryInfo],
    system: &str,
    now: Timestamp,
) -> NoDictionary {
    let own = system != "mac";
    let not_ready = text!("reader-lookup-not-ready").to_owned();
    let Some(info) = dictionaries.iter().find(|d| d.downloadable) else {
        return NoDictionary {
            title: not_ready,
            line: own.then(|| {
                DownloadLine::Plain(text!("reader-lookup-no-system-dictionary", system = system))
            }),
            offer: None,
            progress: None,
            waiting: false,
        };
    };
    let name = info.name.clone();
    match &info.state {
        DictionaryState::NotDownloaded => {
            // The offer names what the app downloads, once: the download, not the index that it
            // makes on this computer.
            let size = info.download_size.or(info.disk_size).map(size_label);
            let what = match (&info.language, size) {
                (None, None) => text!("reader-lookup-offer", name = name.as_str()),
                (Some(language), None) => text!(
                    "reader-lookup-offer-language",
                    name = name.as_str(),
                    language = language.as_str()
                ),
                (None, Some(size)) => {
                    text!(
                        "reader-lookup-offer-size",
                        name = name.as_str(),
                        size = size
                    )
                }
                (Some(language), Some(size)) => text!(
                    "reader-lookup-offer-language-size",
                    name = name.as_str(),
                    language = language.as_str(),
                    size = size
                ),
            };
            let line = if own {
                text!(
                    "reader-lookup-no-system-dictionary-offer",
                    offer = what,
                    system = system
                )
            } else {
                what
            };
            NoDictionary {
                title: not_ready,
                line: Some(DownloadLine::Plain(line)),
                offer: Some((Offer::Download, name)),
                progress: None,
                waiting: false,
            }
        }
        DictionaryState::Downloading { .. } => NoDictionary {
            title: text!("reader-lookup-downloading", name = name.as_str()),
            line: Some(dictionary_line(info, now)),
            progress: dictionary_progress(info),
            offer: Some((Offer::Stop, name)),
            waiting: false,
        },
        DictionaryState::Finishing { .. } => NoDictionary {
            title: text!("reader-lookup-downloading", name = name.as_str()),
            line: Some(dictionary_line(info, now)),
            offer: None,
            progress: dictionary_progress(info),
            waiting: true,
        },
        DictionaryState::Failed { .. } => NoDictionary {
            title: not_ready,
            line: Some(dictionary_line(info, now)),
            offer: Some((Offer::TryAgain, name)),
            progress: None,
            waiting: false,
        },
        // Ready: the popover looks the word up again.
        DictionaryState::Ready => NoDictionary {
            title: text!("reader-lookup-ready", name = name.as_str()),
            line: None,
            offer: None,
            progress: None,
            waiting: true,
        },
    }
}

/// The entry for a screen reader as one text, in the order of the drawn entry: each part of
/// speech with its senses, the entry that holds it, the phrases, the derivatives, and the
/// origin ("noun: 1. countable: A fuel oil. 2. Paraffin wax. Origin: From Latin…"). A label
/// of a sense is said once while the next senses have the same label. As loose texts, the
/// drawn lines come in the order of their place: the lines below the scroll are missing,
/// the parts of speech are lost, and the same labels come before each sense.
pub fn spoken_entry(entry: &Entry) -> String {
    let mut out = Vec::new();
    spoken_parts(&entry.parts, &mut out);
    if let Some(parent) = &entry.parent {
        out.push(text!(
            "reader-lookup-spoken-parent",
            headword = parent.headword.as_str()
        ));
        spoken_parts(&parent.parts, &mut out);
    }
    if !entry.phrases.is_empty() {
        let phrases = entry
            .phrases
            .iter()
            .map(|phrase| {
                let senses = phrase
                    .parts
                    .iter()
                    .flat_map(|p| &p.senses)
                    .flat_map(|s| std::iter::once(s).chain(&s.subsenses))
                    .map(|s| with_stop(&s.text))
                    .collect::<Vec<_>>()
                    .join(" ");
                text!(
                    "reader-lookup-spoken-phrase",
                    term = phrase.term.as_str(),
                    text = senses
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        let heading = text!("reader-lookup-phrases");
        out.push(text!(
            "reader-lookup-spoken-section",
            heading = heading,
            text = phrases
        ));
    }
    if !entry.derivatives.is_empty() {
        let words = entry
            .derivatives
            .iter()
            .map(|d| format!("{} {}", d.word, d.part_of_speech).trim().to_owned());
        let words = ryn_text::join_list(words);
        let heading = text!("reader-lookup-derivatives");
        out.push(text!(
            "reader-lookup-spoken-section",
            heading = heading,
            text = with_stop(&words)
        ));
    }
    if let Some(origin) = entry_origin(entry) {
        let heading = text!("reader-lookup-origin");
        out.push(text!(
            "reader-lookup-spoken-section",
            heading = heading,
            text = with_stop(&origin)
        ));
    }
    out.join(" ")
}

/// The parts of speech of an entry for a screen reader ([`spoken_entry`]).
fn spoken_parts(parts: &[PartOfSpeech], out: &mut Vec<String>) {
    for part in parts {
        if !part.name.is_empty() {
            out.push(text!(
                "reader-lookup-spoken-part",
                name = part.name.as_str()
            ));
        }
        let mut said = None;
        for (n, sense) in part.senses.iter().enumerate() {
            let extra = if n == 0 { part.label.as_deref() } else { None };
            let label = sense_label(extra, sense.label.as_deref());
            spoken_sense(sense, label, &mut said, out);
            for sub in &sense.subsenses {
                spoken_sense(sub, sub.label.clone(), &mut said, out);
            }
        }
    }
}

/// One sense for a screen reader: its number, its label `label` unless the sense before it
/// had the same (`said`), its text, and its example.
fn spoken_sense(
    sense: &Sense,
    label: Option<String>,
    said: &mut Option<String>,
    out: &mut Vec<String>,
) {
    let shown = label.clone().filter(|l| said.as_ref() != Some(l));
    *said = label;
    let words = with_stop(&sense.text);
    out.push(match (sense.number, shown) {
        (Some(number), Some(label)) => text!(
            "reader-lookup-spoken-sense-label",
            number = number,
            label = label,
            text = words
        ),
        (Some(number), None) => text!("reader-lookup-spoken-sense", number = number, text = words),
        (None, Some(label)) => text!(
            "reader-lookup-spoken-sense-plain-label",
            label = label,
            text = words
        ),
        (None, None) => words,
    });
    if let Some(example) = &sense.example {
        out.push(text!(
            "reader-lookup-spoken-example",
            example = with_stop(example)
        ));
    }
}

/// The line under "No entry in the dictionaries on this Mac.": where macOS turns on more
/// dictionaries of its own. `mac` is true on macOS. Every other system has no dictionary of
/// its own to turn on, so the popover has no such line there.
pub fn turn_on_more(mac: bool) -> Option<&'static str> {
    mac.then(|| text!("reader-lookup-turn-on-more"))
}

pub fn offer_busy(dictionaries: &[DictionaryInfo]) -> bool {
    dictionaries
        .iter()
        .find(|d| d.downloadable)
        .is_some_and(|d| {
            matches!(
                d.state,
                DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
            )
        })
}

/// The line beside the speak button while it speaks: "Speaking, English (UK)", the
/// voice of the book.
pub fn speaking_text(voice: Option<&str>) -> String {
    match voice {
        Some(tag) => text!(
            "reader-lookup-speaking-voice",
            voice = crate::edit::voice_name(tag)
        ),
        None => text!("reader-lookup-speaking").to_owned(),
    }
}

/// The request of the save button: the term of the reading that shows, as the page has it
/// ("forlornness"), not the headword ("forlorn"), with its book, and if it is saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedWordRequest {
    pub term: String,
    pub saved: bool,
    pub library: LibraryId,
    pub book: BookId,
}

/// The request of a speech. `turn` is the number of this speech: an end that comes after a
/// newer speech changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechRequest {
    pub term: String,
    pub book: Option<WordBook>,
    pub turn: u64,
}

/// The result of a press of the speak button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechStart {
    /// No popover, or no reading that shows: nothing changes.
    Closed,
    /// The term is spoken: the front end stops the speech.
    Stop,
    /// The front end runs this speech.
    Speak(SpeechRequest),
}

/// The result of a choice in the menu of the dictionaries.
#[derive(Debug, Clone, PartialEq)]
pub enum PickStart {
    /// No popover: nothing changes.
    Closed,
    /// The dictionary of the lookup: the menu only closes.
    Same,
    /// The front end looks this text up in the other dictionary.
    LookUp(LookupContext),
}

/// The result of a choice of a tab of the popover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChosenReading {
    /// No popover, or no such reading: nothing changes.
    Missing,
    /// The tab that was on.
    Same,
    /// Another tab: the body starts at its top.
    Other,
}

/// What the download that the popover offers does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferProgress {
    /// No popover offers a download, or the download does not go on: no poll.
    Idle,
    /// The dictionary is ready: the popover looks the word up again.
    Ready,
    /// The download goes on: the front end polls the dictionaries.
    Busy,
}

// These methods span the document, the pages, and the marks.
impl ReaderModel {
    /// The paragraph of the character at canonical offset `offset` of chapter `chapter`, as
    /// a lookup needs it. It is `None` if the chapter is not loaded, or if no paragraph has
    /// the character.
    pub fn lookup_context(&self, chapter: u32, offset: u32) -> Option<LookupContext> {
        let chapter = self.pages.chapters.get(&chapter)?;
        let (paragraph, offsets) = paragraph_at(chapter, offset)?;
        // White space at the start of a chapter has the offset of the first word after it.
        let position = offsets.iter().rposition(|o| *o == offset)? as u32;
        Some(LookupContext {
            paragraph,
            position,
            offsets,
        })
    }

    /// The selection that a right-click on the character at `offset` keeps: a right-click
    /// inside the selection keeps it, unless a press is held (`pressing`).
    pub fn kept_selection(&self, offset: u32, pressing: bool) -> Option<Range<u32>> {
        self.marks
            .selection
            .clone()
            .filter(|s| !pressing && s.contains(&offset))
    }

    /// The offset that "Look up" of the selection popover looks up, as a hold on it does:
    /// the start of a selection of one to [`LOOK_UP_WORDS`] words in one paragraph of
    /// chapter `chapter`. `None` for a longer selection, and without a selection.
    pub fn selection_look_up(&self, chapter: u32) -> Option<u32> {
        let range = self.marks.selection.clone()?;
        let text = self.acted_text(range.clone(), chapter)?;
        let words = text.split_whitespace().count();
        (!text.contains('\n') && (1..=LOOK_UP_WORDS).contains(&words)).then_some(range.start)
    }

    /// What a right-click on the character at `offset` of chapter `chapter` acts on: the
    /// selection that the click keeps, else the highlight under it, else its word. `word`
    /// widens a range to whole words.
    pub fn menu_target(
        &self,
        chapter: u32,
        offset: u32,
        kept: Option<Range<u32>>,
        word: impl FnOnce(Range<u32>) -> Range<u32>,
    ) -> MenuTarget {
        // A new highlight that waits for its store has no menu: the server does not know it.
        let highlight = self.pages.chapters.get(&chapter).and_then(|c| {
            c.highlights
                .iter()
                .find(|h| {
                    h.start <= offset && offset < h.end && !super::highlights::is_pending(&h.id)
                })
                .cloned()
        });
        match (kept, highlight) {
            // A selection inside a highlight is the highlight: its menu edits it. Otherwise
            // the menu of the selection offers "Highlight" again, and makes a second
            // highlight over the first.
            (Some(range), Some(h)) if h.start <= range.start && range.end <= h.end => {
                MenuTarget::Highlight {
                    id: h.id,
                    range: h.start..h.end,
                    has_note: h.note.is_some(),
                }
            }
            (Some(range), _) => MenuTarget::Selection(range),
            (None, Some(h)) => MenuTarget::Highlight {
                id: h.id,
                range: h.start..h.end,
                has_note: h.note.is_some(),
            },
            (None, None) => MenuTarget::Selection(word(offset..offset + 1)),
        }
    }

    /// The request of the save button. It is `None` in private reading, without a reading
    /// that shows, and for a book outside every library.
    pub fn saved_word_request(&self) -> Option<SavedWordRequest> {
        if self.doc.private {
            return None;
        }
        let popover = self.marks.lookup.as_ref()?;
        let reading = popover.lookup.readings.get(popover.reading)?;
        Some(SavedWordRequest {
            term: reading.text.clone(),
            saved: reading.saved,
            library: self.doc.source.library()?.clone(),
            book: self.doc.book.book,
        })
    }

    /// Starts to speak the term of the reading that shows: the speak button is on and the
    /// speech takes a new number. If the term is spoken, nothing changes here.
    pub fn begin_speech(&mut self) -> SpeechStart {
        let Some(popover) = &mut self.marks.lookup else {
            return SpeechStart::Closed;
        };
        if popover.speaking {
            return SpeechStart::Stop;
        }
        let Some(reading) = popover.lookup.readings.get(popover.reading) else {
            return SpeechStart::Closed;
        };
        let term = reading.text.clone();
        popover.speaking = true;
        SpeechStart::Speak(SpeechRequest {
            term,
            book: self.doc.source.library().map(|library| WordBook {
                library: library.clone(),
                book: self.doc.book.book,
            }),
            turn: self.marks.speeches_asked.ask(),
        })
    }

    /// The end of speech `turn`. The speak button goes back to rest and an error shows. It
    /// returns false, and changes nothing, if a newer speech or stop started.
    pub fn apply_speech(&mut self, turn: u64, result: ApiResult<()>) -> bool {
        if !self.marks.speeches_asked.is_latest(turn) {
            return false;
        }
        if let Some(popover) = &mut self.marks.lookup {
            popover.speaking = false;
        }
        if let Err(error) = result {
            self.doc
                .notices
                .show(crate::reader::source::Notice::failure(error.message));
        }
        true
    }

    /// What the download that the popover offers does now.
    pub fn offer_progress(&self) -> OfferProgress {
        let open = self
            .marks
            .lookup
            .as_ref()
            .is_some_and(|p| p.lookup.no_dictionary());
        if !open {
            return OfferProgress::Idle;
        }
        if self
            .doc
            .dictionaries
            .iter()
            .any(|d| d.downloadable && d.state == DictionaryState::Ready)
        {
            return OfferProgress::Ready;
        }
        if !offer_busy(&self.doc.dictionaries) && !self.doc.retry.goes_on() {
            return OfferProgress::Idle;
        }
        OfferProgress::Busy
    }

    /// The popover without a ready dictionary ([`no_dictionary`]). After "Try again", it says
    /// "Trying again…" until a server answers ([`crate::settings::retry`]).
    pub fn no_dictionary(&self, system: &str, now: Timestamp) -> NoDictionary {
        let view = no_dictionary(&self.doc.dictionaries, system, now);
        match self.doc.dictionaries.iter().find(|d| d.downloadable) {
            Some(info) if self.doc.retry.shows(info) => NoDictionary {
                title: text!("settings-state-trying-again").to_owned(),
                line: None,
                offer: Some((Offer::Stop, info.name.clone())),
                progress: None,
                waiting: false,
            },
            _ => view,
        }
    }

    /// The press on the button `offer` of the dictionary `name` went to the core. After "Try
    /// again" a screen reader says "Trying again…".
    pub fn offer_acted(&mut self, offer: Offer, name: &str) {
        self.doc.retry.end();
        if offer == Offer::TryAgain {
            self.doc
                .retry
                .start(name, &self.doc.dictionaries, Timestamp::now());
            self.say(text!("settings-state-trying-again"));
        }
    }
}

impl ReaderMarks {
    /// The selection of a right-click menu: its range for a selection, none for a highlight.
    pub fn select_menu_target(&mut self, target: &MenuTarget) {
        self.selection = match target {
            MenuTarget::Selection(range) => Some(range.clone()),
            MenuTarget::Highlight { .. } => None,
        };
    }

    /// Shows `popover`, and ends the selection. It returns true if the popover offers the
    /// download: the state of the download can have changed in Settings, so the front end
    /// loads the dictionaries.
    pub fn show_lookup(&mut self, popover: LookupPopover) -> bool {
        self.selection = None;
        let none = popover.lookup.no_dictionary();
        self.lookup = Some(popover);
        none
    }

    /// The reply of a new lookup in the popover that the download offered: the popover shows
    /// the entries, on the first reading. It returns true if the popover changed.
    pub fn apply_look_up_again(&mut self, found: Option<Lookup>, context: LookupContext) -> bool {
        let Some(new) = LookupPopover::from_reply(found, context) else {
            return false;
        };
        let Some(popover) = &mut self.lookup else {
            return false;
        };
        if popover.context != new.context {
            return false;
        }
        *popover = new;
        true
    }

    /// Closes the menu of the dictionaries, for a choice of dictionary `source`.
    pub fn begin_pick_dictionary(&mut self, source: &str) -> PickStart {
        let Some(popover) = &mut self.lookup else {
            return PickStart::Closed;
        };
        popover.picking = false;
        if popover.lookup.source == source {
            return PickStart::Same;
        }
        PickStart::LookUp(popover.context.clone())
    }

    /// The reply of a lookup in another dictionary. It returns true if the popover changed.
    pub fn apply_pick_dictionary(&mut self, found: Option<Lookup>, context: LookupContext) -> bool {
        let Some(mut new) = LookupPopover::from_reply(found, context) else {
            return false;
        };
        let Some(popover) = &mut self.lookup else {
            return false;
        };
        if popover.context != new.context {
            return false;
        }
        new.reading = popover.reading.min(new.lookup.readings.len() - 1);
        // The term is the same: its speech goes on.
        new.speaking = popover.speaking;
        *popover = new;
        true
    }

    /// The reply of the save button. Every reading of the term, in any case, shows the new
    /// state.
    pub fn apply_saved_word(&mut self, term: &str, saved: bool) {
        let key = word_key(term);
        if let Some(popover) = &mut self.lookup {
            for reading in &mut popover.lookup.readings {
                if word_key(&reading.text) == key {
                    reading.saved = !saved;
                }
            }
        }
    }

    /// Stops the speech of the popover in the state. It returns true if a speech stopped:
    /// the front end then tells the backend.
    pub fn begin_stop_speech(&mut self) -> bool {
        let Some(popover) = &mut self.lookup else {
            return false;
        };
        if !popover.speaking {
            return false;
        }
        popover.speaking = false;
        self.speeches_asked.end_all();
        true
    }

    /// Opens or closes the menu of the dictionaries. It returns false if no popover is open.
    pub fn toggle_dictionaries(&mut self) -> bool {
        let Some(popover) = &mut self.lookup else {
            return false;
        };
        popover.picking = !popover.picking;
        true
    }

    /// True if a popover is open on another reading than `index`.
    pub fn is_other_reading(&self, index: usize) -> bool {
        self.lookup.as_ref().is_some_and(|p| p.reading != index)
    }

    /// Shows reading `index` of the popover: a tab.
    pub fn choose_reading(&mut self, index: usize) -> ChosenReading {
        let Some(popover) = &mut self.lookup else {
            return ChosenReading::Missing;
        };
        if index >= popover.lookup.readings.len() {
            return ChosenReading::Missing;
        }
        let chosen = if popover.reading == index {
            ChosenReading::Same
        } else {
            ChosenReading::Other
        };
        popover.reading = index;
        popover.picking = false;
        chosen
    }
}

/// The text of a sense: it ends with a full stop, unless it ends with `.`, `!`, or `?`.
pub fn with_stop(text: &str) -> String {
    if text.ends_with(['.', '!', '?']) {
        text.to_owned()
    } else {
        format!("{text}.")
    }
}

/// The mark in the number column of a sense of an entry: a bullet for a sub-sense, the
/// number of a numbered sense, and none for the only sense of a part of speech.
pub fn sense_mark(sub: bool, number: Option<u32>) -> Option<String> {
    match (sub, number) {
        (true, _) => Some("•".to_owned()),
        (false, Some(n)) => Some(n.to_string()),
        (false, None) => None,
    }
}

/// The labels of a sense: `extra` (a label of its part of speech), then its own label.
pub fn sense_label(extra: Option<&str>, label: Option<&str>) -> Option<String> {
    match (extra, label) {
        (Some(a), Some(b)) => Some(format!("{a} {b}")),
        (a, b) => a.or(b).map(str::to_owned),
    }
}

/// The mark before a sense in the paragraph of a phrase: a bullet for a sub-sense, the
/// number of a numbered sense, or a space.
pub fn phrase_mark(sub: bool, number: Option<u32>) -> String {
    match (sub, number) {
        (true, _) => " • ".to_owned(),
        (false, Some(n)) => format!(" {n} "),
        (false, None) => " ".to_owned(),
    }
}

/// The readings of the right-click menu, from the reply of [`open_menu`]: none if the reply
/// has no reading, or if a reading has no place in the paragraph.
pub fn menu_readings(found: Option<Lookup>, offsets: &[u32]) -> (Lookup, Vec<Range<u32>>) {
    found
        .filter(|l| !l.readings.is_empty())
        .and_then(|l| lookup_ranges(&l, offsets).map(|r| (l, r)))
        .unwrap_or_default()
}

pub fn look_up(backend: &dyn Backend, context: &LookupContext) -> ApiResult<Option<Lookup>> {
    backend.look_up(&context.paragraph, context.position)
}

/// Looks up the text of `context` for the right-click menu.
pub fn open_menu(backend: &dyn Backend, context: &LookupContext) -> ApiResult<Option<Lookup>> {
    // A failed lookup still opens the menu, without "Look up".
    Ok(backend
        .look_up(&context.paragraph, context.position)
        .ok()
        .flatten())
}

pub fn pick_dictionary(
    backend: &dyn Backend,
    context: &LookupContext,
    source: &str,
) -> ApiResult<Option<Lookup>> {
    backend.look_up_in(&context.paragraph, context.position, source)
}

/// Saves the term to My Words, with its book, or removes it if it is saved.
pub fn toggle_saved_word(backend: &dyn Backend, request: &SavedWordRequest) -> ApiResult<()> {
    if request.saved {
        backend.remove_words(std::slice::from_ref(&request.term))
    } else {
        backend.save_word(&request.term, &request.library, request.book)
    }
}

/// Speaks the term. The call blocks its thread until the speech ends or stops.
pub fn speak(backend: &dyn Backend, request: &SpeechRequest) -> ApiResult<()> {
    backend.speak(&request.term, request.book.as_ref())
}

pub fn stop_speaking(backend: &dyn Backend) -> ApiResult<()> {
    backend.stop_speaking()
}

/// The button of the popover without a ready dictionary: it starts, stops, or tries the
/// download again, the same download as Settings › Reading › Look up.
pub fn act_on_offer(backend: &dyn Backend, offer: Offer, name: &str) -> ApiResult<()> {
    match offer {
        Offer::Download | Offer::TryAgain => backend.download_dictionary(name),
        Offer::Stop => backend.stop_dictionary_download(name),
    }
}

#[cfg(test)]
#[path = "lookup_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lookup_spoken_tests.rs"]
mod spoken_tests;
