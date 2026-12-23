//! The state of the 3D library that every front end shares: the library of the visit, the
//! tier, the cards, the search, the book that the panel shows, and the covers. The plan of
//! the scene and the player stay with the front end: they serve the renderer.

use std::collections::HashSet;

use ryn_api::{BookId, Level, Library3dSettings, LibraryId};
use ryn_library3d::Tier;
use ryn_library3d::movement::Pose;
use ryn_library3d::search::Results;
use ryn_library3d::tier::TierChange;

use super::state::{self, Card, Failure};
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub struct Library3dScreen {
    pub library_id: LibraryId,
    /// The level of this Mac: a Guest Mac has no reading values.
    pub level: Level,
    pub tier: Option<Tier>,
    pub count: usize,
    pub settings: Library3dSettings,
    /// The stored settings have not read: the load runs, or its read of them failed
    /// ([`super::actions::load`]). `settings` then holds the defaults, which the front end
    /// neither saves nor gives to another window.
    settings_unread: bool,
    /// The cards that wait, the first one shows.
    pub cards: Vec<Card>,
    pub search_open: bool,
    pub search_results: Results,
    pub search_index: usize,
    pub panel_slot: Option<usize>,
    /// The slots whose cover the backend gives now, and the slots without a cover image in
    /// this visit: no cover, a cover that does not decode, or an error.
    pub covers_asked: HashSet<usize>,
    pub covers_none: HashSet<usize>,
    /// The materials of the visit (`materials`).
    pub materials: super::materials::MaterialsView,
    /// The book in front of the user in the shelf navigation (`docs/library/3d.md`, "Shelf
    /// navigation"): a position in the shelf order.
    pub cursor: Option<usize>,
    /// The user moves with the keys of the shelf navigation: the caption and the outline
    /// of the book in front show.
    pub keyboard: bool,
    /// The last words for a screen reader (the live region of the view).
    pub spoken: String,
    /// The same words came again: the label changes, so that a screen reader speaks them.
    spoken_again: bool,
    /// The 3D library could not open: the state "failed" shows in place of the scene
    /// (`docs/library/3d.md`, "When the 3D library cannot open").
    pub failed: Option<Failure>,
}

/// What the front end does after [`Library3dScreen::close_card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardClosed {
    /// The card of the controls closed for the first time: the settings changed. False
    /// while the stored settings have not read.
    pub save_settings: bool,
}

/// The request that opens a book in the background for the read at a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrepareRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub private: bool,
}

/// The result of the start of a prepared reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrepareStart {
    /// No library: nothing changes.
    NoLibrary,
    /// The book is on another Mac and not on this Mac: no reader opens, and the open book
    /// shows its made-up first page.
    Away,
    /// The front end opens this book in the background.
    Open(PrepareRequest),
}

/// What the front end does with the reply of [`super::actions::prepare_reader`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrepareReply {
    /// The front end makes the reader of the book. If `show`, it shows it: the read ended
    /// before the book was open.
    Make { show: bool },
    /// The read stopped while the book opened: the front end releases the book
    /// ([`super::actions::close_reader`]).
    Release,
    /// The book did not open: the front end forgets the prepared reader, and the open book
    /// shows its made-up first page. If `open`, the read ended: the front end opens the
    /// reader, which shows the error.
    Failed { open: bool },
    /// Nothing changes.
    Ignore,
}

impl PrepareRequest {
    /// Decides what the reply of this request does. `waiting` is the prepared reader that
    /// the front end waits for: its book, and true if the read ended before the book was
    /// open. `opened` is true if the book opened.
    pub fn reply_step(&self, waiting: Option<(BookId, bool)>, opened: bool) -> PrepareReply {
        let (wanted, show) = match waiting {
            Some((book, show)) if book == self.book => (true, show),
            _ => (false, false),
        };
        match (opened, wanted) {
            (true, true) => PrepareReply::Make { show },
            (true, false) => PrepareReply::Release,
            (false, true) => PrepareReply::Failed { open: show },
            (false, false) => PrepareReply::Ignore,
        }
    }
}

/// What the front end runs at the end of the read of a book at a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadEnd {
    /// The prepared reader of the book shows.
    ShowPrepared,
    /// The front end opens the selected book in the reader. If `back`, the book is on
    /// another Mac and not on this Mac: it does not open, and the 3D library takes it back
    /// from the table at once.
    OpenReader { back: bool },
}

// These methods span the library, book, and server components.
impl ViewState {
    /// The read of `book` at a table ended: the book is selected. `prepared` is the book of
    /// the prepared reader, if one is open.
    pub fn read_ends_3d(&mut self, book: BookId, prepared: Option<BookId>) -> ReadEnd {
        self.select_book_from_3d(book);
        if prepared == Some(book) {
            return ReadEnd::ShowPrepared;
        }
        ReadEnd::OpenReader {
            back: self.book_away(book),
        }
    }

    /// Starts to open `book` in the background. A private reading saves nothing. On a Guest
    /// Mac every reading is private.
    pub fn prepare_reader_request(&self, book: BookId, private: bool) -> PrepareStart {
        let Some(library) = self.library.current.clone() else {
            return PrepareStart::NoLibrary;
        };
        if self.book_away(book) {
            return PrepareStart::Away;
        }
        PrepareStart::Open(PrepareRequest {
            library,
            book,
            private: private || self.reads_privately(),
        })
    }
}

impl Library3dScreen {
    pub fn new(library_id: LibraryId, level: Level, count: usize) -> Library3dScreen {
        Library3dScreen {
            library_id,
            level,
            tier: None,
            count,
            settings: Library3dSettings::default(),
            settings_unread: true,
            cards: Vec::new(),
            search_open: false,
            search_results: Results::default(),
            search_index: 0,
            panel_slot: None,
            covers_asked: HashSet::new(),
            covers_none: HashSet::new(),
            materials: super::materials::MaterialsView::Unknown,
            cursor: None,
            keyboard: false,
            spoken: String::new(),
            spoken_again: false,
            failed: None,
        }
    }

    pub fn card(&self) -> Option<&Card> {
        self.cards.first()
    }

    /// The books of the visit came. `tier` is the tier of the layout: it is larger than the
    /// tier of the visit if the books do not fit in that tier. `settings_unread` is true if
    /// the stored settings did not read, so that `settings` holds the defaults.
    pub fn apply_loaded(
        &mut self,
        count: usize,
        tier: Tier,
        change: Option<TierChange>,
        settings: Library3dSettings,
        settings_unread: bool,
    ) {
        self.count = count;
        self.tier = Some(tier);
        self.cards = state::cards(settings.controls_shown, change, self.count);
        self.settings = settings;
        self.settings_unread = settings_unread;
    }

    /// The books of the visit did not come: the state "failed" shows. The tier is the
    /// smallest tier.
    pub fn apply_load_failed(&mut self) {
        self.tier = Some(Tier::Nook);
        self.fail(Failure::Load);
    }

    /// The renderer gave an error: it cannot draw the scene, and the state "failed" shows.
    /// The error itself goes to the log, not to the user. Returns true if the state
    /// changed: the first failure counts, a later one changes nothing.
    pub fn apply_renderer_error(&mut self) -> bool {
        self.fail(Failure::Renderer)
    }

    fn fail(&mut self, failure: Failure) -> bool {
        if self.failed.is_some() {
            return false;
        }
        self.failed = Some(failure);
        // What shows over the scene goes with it.
        self.cards.clear();
        self.search_open = false;
        self.panel_slot = None;
        self.free_walk();
        true
    }

    /// True while "Opening your library…" shows: the scene has not shown (`shown`), and
    /// the 3D library has not failed.
    pub fn shows_opening(&self, shown: bool) -> bool {
        !shown && self.failed.is_none()
    }

    /// Closes the card that shows, if a card shows. The card of the controls never shows
    /// again by itself.
    pub fn close_card(&mut self) -> Option<CardClosed> {
        if self.cards.is_empty() {
            return None;
        }
        let card = self.cards.remove(0);
        let first_time = card == Card::Controls && !self.settings.controls_shown;
        if first_time {
            self.settings.controls_shown = true;
        }
        Some(CardClosed {
            save_settings: first_time && !self.settings_unread,
        })
    }

    /// Settings › 3D library changed the settings: these are the stored ones.
    pub fn take_settings(&mut self, settings: Library3dSettings) {
        self.settings = settings;
        self.settings_unread = false;
    }

    /// The settings of the visit for the Settings window, which saves its copy as a whole.
    /// `None` while the stored settings have not read.
    pub fn settings_to_share(&self) -> Option<Library3dSettings> {
        (!self.settings_unread).then(|| self.settings.clone())
    }

    /// Shows the card of the controls first, and the card that showed after it.
    pub fn show_controls(&mut self) {
        if self.cards.first() != Some(&Card::Controls) {
            self.cards.retain(|c| *c != Card::Controls);
            self.cards.insert(0, Card::Controls);
        }
    }

    /// Opens the search, with no matches.
    pub fn open_search(&mut self) {
        self.search_open = true;
        self.search_results = Results::default();
        self.search_index = 0;
    }

    /// The matches of the text in the field. The first match is the current one.
    pub fn apply_search(&mut self, results: Results) {
        self.search_results = results;
        self.search_index = 0;
    }

    /// Moves the current match by `step`, inside the matches. False if there is no match.
    pub fn move_search(&mut self, step: isize) -> bool {
        let count = self.search_results.matches.len();
        if count == 0 {
            return false;
        }
        self.search_index =
            (self.search_index as isize + step).clamp(0, count as isize - 1) as usize;
        true
    }

    /// Closes the search for match `index`, or for the current match. Returns the slot of
    /// its book, or `None` if there is no such match: then the search stays open.
    pub fn go_to_match(&mut self, index: Option<usize>) -> Option<usize> {
        let index = index.unwrap_or(self.search_index);
        let slot = self.search_results.matches.get(index)?.position;
        self.search_open = false;
        Some(slot)
    }

    /// The shelf navigation moved to the book at `slot`: the caption and the outline show.
    pub fn walk_to(&mut self, slot: usize) {
        self.cursor = Some(slot);
        self.keyboard = true;
    }

    /// The user walks or looks freely: the shelf navigation lets go of its book.
    pub fn free_walk(&mut self) {
        self.cursor = None;
        self.keyboard = false;
    }

    /// Gives a screen reader `text` to speak.
    pub fn say(&mut self, text: String) {
        if text == self.spoken {
            self.spoken_again = !self.spoken_again;
        } else {
            self.spoken = text;
            self.spoken_again = false;
        }
    }

    /// The label of the live region: the last words, with a no-break space at the end
    /// every second time that the same words come, so that the label changes.
    pub fn spoken_label(&self) -> String {
        if self.spoken_again {
            format!("{}\u{a0}", self.spoken)
        } else {
            self.spoken.clone()
        }
    }

    /// True if the front end asks the backend for the cover of the book at `slot`. The book
    /// must have a cover, and the view asks once in a visit.
    pub fn wants_cover(&self, slot: usize, has_cover: bool) -> bool {
        has_cover && !self.covers_asked.contains(&slot) && !self.covers_none.contains(&slot)
    }

    pub fn begin_cover(&mut self, slot: usize) {
        self.covers_asked.insert(slot);
    }

    /// The answer for the cover of the book at `slot` came. Without an image (no cover, a
    /// cover that does not decode, or an error) the view does not ask again in this visit.
    pub fn apply_cover(&mut self, slot: usize, image: bool) {
        self.covers_asked.remove(&slot);
        if !image {
            self.covers_none.insert(slot);
        }
    }
}

/// The position to start a visit at: the position that the last visit of the library left,
/// if the layout of this visit has the tier of that visit. `None` starts at the entrance.
pub fn restored_pose(saved: Option<(Tier, Pose)>, tier: Tier) -> Option<Pose> {
    match saved {
        Some((saved_tier, pose)) if saved_tier == tier => Some(pose),
        _ => None,
    }
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
