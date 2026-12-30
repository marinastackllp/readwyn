use std::ops::Range;

use ryn_api::reading_place::{first_word_start, lookup_ranges, paragraph_at};
use ryn_api::server::size_label;
use ryn_api::{
    ApiError, ApiResult, Backend, BookId, DictionaryInfo, DictionaryState, Entry, LibraryId,
    Lookup, PartOfSpeech, Sense, Timestamp, WordBook, word_key,
};

use ryn_text::text;

use super::model::{ReaderMarks, ReaderModel};
use super::selection::{MenuItem, MenuTarget, marked_range, shown_menu_items};
use crate::download_line::DownloadLine;
use crate::failure::not_done;
use crate::open_stores::{OpenStore, OpenStores, Touched};
use crate::settings::state::dictionary_line;

/// A lookup tries a phrase of two to four words.
pub const LOOK_UP_WORDS: usize = 4;

/// `offsets` has the canonical offset of each character of `paragraph`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LookupContext {
    pub paragraph: String,
    pub position: u32,
    pub offsets: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LookupPopover {
    pub lookup: Lookup,
    pub reading: usize,
    pub ranges: Vec<Range<u32>>,
    pub context: LookupContext,
    pub picking: bool,
    pub speaking: bool,
}

impl LookupPopover {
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

    pub fn from_reply(found: Option<Lookup>, context: LookupContext) -> Option<LookupPopover> {
        let found = found.filter(|l| !l.readings.is_empty())?;
        let ranges = lookup_ranges(&found, &context.offsets)?;
        Some(LookupPopover::new(found, 0, ranges, context))
    }

    pub fn marked(&self) -> Option<Range<u32>> {
        self.ranges.get(self.reading).cloned()
    }

    pub fn has_tabs(&self) -> bool {
        !self.lookup.no_dictionary() && self.lookup.readings.len() >= 2
    }

    pub fn headword(&self) -> Option<String> {
        let reading = self.lookup.readings.get(self.reading)?;
        Some(
            reading
                .entry
                .as_ref()
                .map_or(reading.text.clone(), |e| e.headword.clone()),
        )
    }

    pub fn looked_up_from(&self) -> Option<String> {
        let reading = self.lookup.readings.get(self.reading)?;
        let headword = self.headword()?;
        (!self.has_tabs()
            && reading.entry.is_some()
            && word_key(&headword) != word_key(&reading.text))
        .then(|| reading.text.clone())
    }

    /// Without a ready dictionary the word can be saved: My Words shows its entry later. A saved
    /// term keeps the button, because the button also removes it.
    pub fn can_save(&self, private: bool) -> bool {
        let shown = self.lookup.readings.get(self.reading);
        let entry = shown.is_some_and(|r| r.entry.is_some());
        let saved = shown.is_some_and(|r| r.saved);
        (entry || saved || self.lookup.no_dictionary()) && !private
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WordMenu {
    pub lookup: Lookup,
    pub ranges: Vec<Range<u32>>,
    pub context: LookupContext,
    pub target: MenuTarget,
    pub private: bool,
}

impl WordMenu {
    pub fn without_readings(target: MenuTarget, private: bool) -> WordMenu {
        WordMenu {
            lookup: Lookup::default(),
            ranges: Vec::new(),
            context: LookupContext::default(),
            target,
            private,
        }
    }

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

    pub fn marked(&self) -> Option<Range<u32>> {
        marked_range(&self.target, &self.ranges)
    }

    fn dictionary_word(&self) -> Option<Range<u32>> {
        let at = self.context.position as usize;
        let pointed = self.context.paragraph.chars().nth(at)?;
        let offset = self.context.offsets.get(at)?;
        let found = self.lookup.readings.last()?.entry.is_some();
        self.ranges.last().cloned().filter(|word| {
            found
                && word.contains(offset)
                && ryn_text::line_break::breaks_between_characters(pointed)
        })
    }

    /// `None` is a hairline.
    pub fn items(&self) -> Vec<Option<MenuItem>> {
        shown_menu_items(&self.target, self.lookup.readings.len(), self.private)
    }

    pub fn into_popover(self, index: usize) -> Option<LookupPopover> {
        (index < self.lookup.readings.len())
            .then(|| LookupPopover::new(self.lookup, index, self.ranges, self.context))
    }
}

pub fn entry_origin(entry: &Entry) -> Option<String> {
    entry
        .origin
        .clone()
        .or_else(|| entry.parent.as_ref().and_then(|p| p.origin.clone()))
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    Download,
    Stop,
    TryAgain,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NoDictionary {
    pub title: String,
    pub line: Option<DownloadLine>,
    pub offer: Option<(Offer, String)>,
    pub progress: Option<String>,
    /// True while the app gets the dictionary ready, or it is ready. The Stop button that had the
    /// focus is gone, so the focus must go to the progress bar or the title: else it falls to the
    /// page behind the dialog.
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

    /// "Stop" says what it stops: the new name of the focused button tells a screen reader that the
    /// download started.
    pub fn spoken_label(&self) -> Option<String> {
        match &self.offer {
            Some((Offer::Stop, name)) => {
                Some(text!("reader-lookup-stop-spoken", name = name.as_str()))
            }
            _ => self.label(),
        }
    }
}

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
        DictionaryState::Ready => NoDictionary {
            title: text!("reader-lookup-ready", name = name.as_str()),
            line: None,
            offer: None,
            progress: None,
            waiting: true,
        },
    }
}

/// One text, because a screen reader gets loose lines in the order of their place: the lines below
/// the scroll are missing, and the parts of speech are lost.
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
                let mut senses = Vec::new();
                let mut said = None;
                for part in &phrase.parts {
                    for (sense, label) in labelled_senses(part) {
                        senses.push(spoken_words(None, &sense.text, label, &mut said));
                    }
                }
                text!(
                    "reader-lookup-spoken-phrase",
                    term = phrase.term.as_str(),
                    text = senses.join(" ")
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

fn spoken_parts(parts: &[PartOfSpeech], out: &mut Vec<String>) {
    for part in parts {
        if !part.name.is_empty() {
            out.push(text!(
                "reader-lookup-spoken-part",
                name = part.name.as_str()
            ));
        }
        let mut said = None;
        for (sense, label) in labelled_senses(part) {
            out.push(spoken_words(sense.number, &sense.text, label, &mut said));
            if let Some(example) = &sense.example {
                out.push(text!(
                    "reader-lookup-spoken-example",
                    example = with_stop(example)
                ));
            }
        }
    }
}

fn labelled_senses(part: &PartOfSpeech) -> impl Iterator<Item = (&Sense, Option<String>)> {
    part.senses.iter().enumerate().flat_map(|(n, sense)| {
        let extra = part.label.as_deref().filter(|_| n == 0);
        let label = sense_label(extra, sense.label.as_deref());
        std::iter::once((sense, label))
            .chain(sense.subsenses.iter().map(|sub| (sub, sub.label.clone())))
    })
}

fn spoken_words(
    number: Option<u32>,
    text: &str,
    label: Option<String>,
    said: &mut Option<String>,
) -> String {
    let shown = label.clone().filter(|l| said.as_ref() != Some(l));
    *said = label;
    let words = with_stop(text);
    match (number, shown) {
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
    }
}

pub fn turn_on_more(mac: bool) -> Option<&'static str> {
    mac.then(|| text!("reader-lookup-turn-on-more"))
}

pub fn speaking_text(voice: Option<&str>) -> String {
    match voice {
        Some(name) => text!("reader-lookup-speaking-voice", voice = name),
        None => text!("reader-lookup-speaking").to_owned(),
    }
}

/// `term` is the word as the page has it ("forlornness"), not the headword ("forlorn").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedWordRequest {
    pub term: String,
    pub saved: bool,
    pub library: LibraryId,
    pub book: BookId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechRequest {
    pub term: String,
    pub book: Option<WordBook>,
    pub turn: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechStart {
    Closed,
    Stop,
    Speak(SpeechRequest),
}

#[derive(Debug, Clone, PartialEq)]
pub enum PickStart {
    Closed,
    Same,
    LookUp(LookupContext),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChosenReading {
    Missing,
    Same,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferProgress {
    Idle,
    Ready,
    Waits,
}

impl ReaderModel {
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

    pub fn kept_selection(&self, offset: u32, pressing: bool) -> Option<Range<u32>> {
        self.marks
            .selection
            .clone()
            .filter(|s| !pressing && s.contains(&offset))
    }

    pub fn selection_look_up(&self, chapter: u32) -> Option<u32> {
        let range = self.marks.selection.clone()?;
        let text = self.acted_text(range.clone(), chapter)?;
        let words = text.split_whitespace().count();
        if text.contains('\n') || !(1..=LOOK_UP_WORDS).contains(&words) {
            return None;
        }
        self.first_word_start(range, chapter)
    }

    pub fn first_word_start(&self, range: Range<u32>, chapter: u32) -> Option<u32> {
        first_word_start(self.pages.chapters.get(&chapter)?, range)
    }

    pub fn menu_target(
        &self,
        chapter: u32,
        offset: u32,
        kept: Option<Range<u32>>,
        word: impl FnOnce(Range<u32>) -> Range<u32>,
    ) -> MenuTarget {
        // The server does not know a pending highlight.
        let highlight = self.pages.chapters.get(&chapter).and_then(|c| {
            c.highlights
                .iter()
                .find(|h| {
                    h.start <= offset && offset < h.end && !super::highlights::is_pending(&h.id)
                })
                .cloned()
        });
        match (kept, highlight) {
            // Else the menu of the selection offers "Highlight" again, and makes a second highlight
            // over the first.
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

    /// Japanese and Chinese have no spaces between the words, so only the dictionary knows the word
    /// under the pointer. `kept` is true if the menu acts on a selection of the user.
    pub fn word_menu(
        &mut self,
        found: Option<Lookup>,
        context: LookupContext,
        target: MenuTarget,
        kept: bool,
    ) -> WordMenu {
        let mut menu = WordMenu::from_reply(found, context, target, self.doc.private);
        if !kept
            && matches!(menu.target, MenuTarget::Selection(_))
            && let Some(word) = menu.dictionary_word()
        {
            self.marks.selection = Some(word.clone());
            menu.target = MenuTarget::Selection(word);
        }
        menu
    }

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
        self.doc.voice = None;
        SpeechStart::Speak(SpeechRequest {
            term,
            book: self.doc.source.library().map(|library| WordBook {
                library: library.clone(),
                book: self.doc.book.book,
            }),
            turn: self.marks.speeches_asked.ask(),
        })
    }

    pub fn apply_voice(&mut self, turn: u64, voice: Option<String>) {
        if self.marks.speeches_asked.is_latest(turn) {
            self.doc.voice = voice;
        }
    }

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
        OfferProgress::Waits
    }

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
    pub fn select_menu_target(&mut self, target: &MenuTarget) {
        self.selection = match target {
            MenuTarget::Selection(range) => Some(range.clone()),
            MenuTarget::Highlight { .. } => {
                // The reply of a new highlight that still waits is stale: it opens no popover.
                self.highlight_serial += 1;
                None
            }
        };
    }

    /// True if the popover offers the download: its state can have changed in Settings, so the
    /// front end loads the dictionaries.
    pub fn show_lookup(&mut self, popover: LookupPopover) -> bool {
        self.selection = None;
        let none = popover.lookup.no_dictionary();
        self.lookup = Some(popover);
        none
    }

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
        new.speaking = popover.speaking;
        *popover = new;
        true
    }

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

    pub fn toggle_dictionaries(&mut self) -> bool {
        let Some(popover) = &mut self.lookup else {
            return false;
        };
        popover.picking = !popover.picking;
        true
    }

    pub fn is_other_reading(&self, index: usize) -> bool {
        self.lookup.as_ref().is_some_and(|p| p.reading != index)
    }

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

pub fn with_stop(text: &str) -> String {
    if text.ends_with(['.', '!', '?']) {
        text.to_owned()
    } else {
        format!("{text}.")
    }
}

pub fn sense_mark(sub: bool, number: Option<u32>) -> Option<String> {
    match (sub, number) {
        (true, _) => Some("•".to_owned()),
        (false, Some(n)) => Some(n.to_string()),
        (false, None) => None,
    }
}

pub fn sense_label(extra: Option<&str>, label: Option<&str>) -> Option<String> {
    match (extra, label) {
        (Some(a), Some(b)) => Some(format!("{a} {b}")),
        (a, b) => a.or(b).map(str::to_owned),
    }
}

pub fn phrase_mark(sub: bool, number: Option<u32>) -> String {
    match (sub, number) {
        (true, _) => " • ".to_owned(),
        (false, Some(n)) => format!(" {n} "),
        (false, None) => " ".to_owned(),
    }
}

pub fn menu_readings(found: Option<Lookup>, offsets: &[u32]) -> (Lookup, Vec<Range<u32>>) {
    found
        .filter(|l| !l.readings.is_empty())
        .and_then(|l| lookup_ranges(&l, offsets).map(|r| (l, r)))
        .unwrap_or_default()
}

pub fn look_up(backend: &dyn Backend, context: &LookupContext) -> ApiResult<Option<Lookup>> {
    backend.look_up(&context.paragraph, context.position)
}

pub fn open_menu(backend: &dyn Backend, context: &LookupContext) -> Option<Lookup> {
    // A failed lookup still opens the menu, without "Look up".
    backend
        .look_up(&context.paragraph, context.position)
        .ok()
        .flatten()
}

pub fn pick_dictionary(
    backend: &dyn Backend,
    context: &LookupContext,
    source: &str,
) -> ApiResult<Option<Lookup>> {
    backend.look_up_in(&context.paragraph, context.position, source)
}

pub fn begin_toggle_saved_word(
    stores: &OpenStores,
    request: SavedWordRequest,
) -> OpenStore<ApiResult<()>> {
    let touched = Touched::words(std::slice::from_ref(&request.term));
    stores.begin_change(touched, move |backend| toggle_saved_word(backend, &request))
}

fn toggle_saved_word(backend: &dyn Backend, request: &SavedWordRequest) -> ApiResult<()> {
    let stored = if request.saved {
        backend.remove_words(std::slice::from_ref(&request.term))
    } else {
        backend.save_word(&request.term, &request.library, request.book)
    };
    stored.map_err(|error| {
        let reason = error.message.as_str();
        let message = if request.saved {
            text!("reader-word-not-removed", reason = reason)
        } else {
            text!("reader-word-not-saved", reason = reason)
        };
        ApiError { message, ..error }
    })
}

/// Blocks its thread until the speech ends or stops.
pub fn speak(backend: &dyn Backend, request: &SpeechRequest) -> ApiResult<()> {
    backend
        .speak(&request.term, request.book.as_ref())
        .map_err(not_done(|reason| {
            ryn_text::text!("notebook-word-not-spoken", reason = reason)
        }))
}

pub fn stop_speaking(backend: &dyn Backend) -> ApiResult<()> {
    backend.stop_speaking()
}

pub fn act_on_offer(backend: &dyn Backend, offer: Offer, name: &str) -> ApiResult<()> {
    match offer {
        Offer::Download | Offer::TryAgain => {
            backend
                .download_dictionary(name)
                .map_err(not_done(|reason| {
                    ryn_text::text!("shared-download-not-started", reason = reason)
                }))
        }
        Offer::Stop => backend
            .stop_dictionary_download(name)
            .map_err(not_done(|reason| {
                ryn_text::text!("shared-download-not-stopped", reason = reason)
            })),
    }
}

#[cfg(test)]
#[path = "lookup_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lookup_spoken_tests.rs"]
mod spoken_tests;
