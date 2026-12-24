use std::collections::HashSet;

use ryn_api::{BookId, Level, Library3dSettings, Library3dState, LibraryId};
use ryn_library3d::Tier;
use ryn_library3d::movement::Pose;
use ryn_library3d::search::Results;
use ryn_library3d::tier::TierChange;

use super::materials::MaterialsView;
use super::state::{self, Card, Failure};
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub struct Library3dScreen {
    pub library_id: LibraryId,
    pub level: Level,
    pub tier: Option<Tier>,
    pub count: usize,
    pub settings: Library3dSettings,
    settings_unread: bool,
    pub cards: Vec<Card>,
    pub search_open: bool,
    pub search_results: Results,
    pub search_index: usize,
    pub panel_slot: Option<usize>,
    pub covers_asked: HashSet<usize>,
    pub covers_none: HashSet<usize>,
    pub materials: MaterialsView,
    pub cursor: Option<usize>,
    pub keyboard: bool,
    pub spoken: String,
    spoken_again: bool,
    pub failed: Option<Failure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardClosed {
    pub save_settings: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrepareRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub private: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrepareStart {
    NoLibrary,
    Away,
    Open(PrepareRequest),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrepareReply {
    Make { show: bool },
    Release,
    Failed { open: bool },
    Ignore,
}

impl PrepareRequest {
    /// `waiting` is the book of the prepared reader, and true if the read ended before the book was
    /// open.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadEnd {
    ShowPrepared,
    OpenReader { back: bool },
}

impl ViewState {
    pub fn read_ends_3d(&mut self, book: BookId, prepared: Option<BookId>) -> ReadEnd {
        self.select_book_from_3d(book);
        if prepared == Some(book) {
            return ReadEnd::ShowPrepared;
        }
        ReadEnd::OpenReader {
            back: self.book_away(book),
        }
    }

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
            materials: MaterialsView::Unknown,
            cursor: None,
            keyboard: false,
            spoken: String::new(),
            spoken_again: false,
            failed: None,
        }
    }

    pub fn card(&self) -> Option<&Card> {
        self.cards.first().filter(|_| !self.asks_for_materials())
    }

    pub fn asks_for_materials(&self) -> bool {
        matches!(self.materials, MaterialsView::Ask { .. })
    }

    pub fn greeting(&self) -> Option<String> {
        let tier = self.tier?;
        Some(if self.asks_for_materials() {
            state::entered_with_question(tier, self.count)
        } else if self.card().is_some() {
            state::entered_with_card(tier, self.count)
        } else {
            state::entered(tier, self.count)
        })
    }

    /// `tier` is the tier of the layout: it is larger than the tier of the visit if the books do
    /// not fit in that tier.
    pub fn apply_loaded(
        &mut self,
        count: usize,
        tier: Tier,
        change: Option<TierChange>,
        mut settings: Library3dSettings,
        settings_unread: bool,
    ) {
        // Settings sent these during the load: they are newer than what the load read.
        let sent = self.settings_to_share();
        self.settings_unread = settings_unread && sent.is_none();
        if let Some(sent) = sent {
            let visit = settings.library(&self.library_id);
            let chosen = sent.library(&self.library_id).chosen;
            settings = sent;
            settings.set_library(&self.library_id, Library3dState { chosen, ..visit });
        }
        self.count = count;
        self.tier = Some(tier);
        self.cards = state::cards(settings.controls_shown, change, self.count);
        self.settings = settings;
    }

    pub fn apply_load_failed(&mut self) {
        self.tier = Some(Tier::Nook);
        self.fail(Failure::Load);
    }

    pub fn apply_renderer_error(&mut self) -> bool {
        self.fail(Failure::Renderer)
    }

    fn fail(&mut self, failure: Failure) -> bool {
        if self.failed.is_some() {
            return false;
        }
        self.failed = Some(failure);
        self.cards.clear();
        self.search_open = false;
        self.panel_slot = None;
        self.free_walk();
        true
    }

    pub fn shows_opening(&self, shown: bool) -> bool {
        !shown && self.failed.is_none()
    }

    pub fn close_card(&mut self) -> Option<CardClosed> {
        self.card()?;
        let card = self.cards.remove(0);
        let first_time = card == Card::Controls && !self.settings.controls_shown;
        if first_time {
            self.settings.controls_shown = true;
        }
        Some(CardClosed {
            save_settings: first_time && !self.settings_unread,
        })
    }

    pub fn take_settings(&mut self, settings: Library3dSettings) {
        self.settings = settings;
        self.settings_unread = false;
    }

    pub fn settings_to_share(&self) -> Option<Library3dSettings> {
        (!self.settings_unread).then(|| self.settings.clone())
    }

    pub fn show_controls(&mut self) {
        if self.cards.first() != Some(&Card::Controls) {
            self.cards.retain(|c| *c != Card::Controls);
            self.cards.insert(0, Card::Controls);
        }
    }

    pub fn open_search(&mut self) {
        self.search_open = true;
        self.search_results = Results::default();
        self.search_index = 0;
    }

    pub fn apply_search(&mut self, results: Results) {
        self.search_results = results;
        self.search_index = 0;
    }

    pub fn move_search(&mut self, step: isize) -> bool {
        let count = self.search_results.matches.len();
        if count == 0 {
            return false;
        }
        self.search_index =
            (self.search_index as isize + step).clamp(0, count as isize - 1) as usize;
        true
    }

    pub fn go_to_match(&mut self, index: Option<usize>) -> Option<usize> {
        let index = index.unwrap_or(self.search_index);
        let slot = self.search_results.matches.get(index)?.position;
        self.search_open = false;
        Some(slot)
    }

    pub fn walk_to(&mut self, slot: usize) {
        self.cursor = Some(slot);
        self.keyboard = true;
    }

    pub fn free_walk(&mut self) {
        self.cursor = None;
        self.keyboard = false;
    }

    pub fn say(&mut self, text: String) {
        if text == self.spoken {
            self.spoken_again = !self.spoken_again;
        } else {
            self.spoken = text;
            self.spoken_again = false;
        }
    }

    /// A screen reader speaks the label only if it changes: a no-break space marks each second time
    /// of the same words.
    pub fn spoken_label(&self) -> String {
        if self.spoken_again {
            format!("{}\u{a0}", self.spoken)
        } else {
            self.spoken.clone()
        }
    }

    pub fn wants_cover(&self, slot: usize, has_cover: bool) -> bool {
        has_cover && !self.covers_asked.contains(&slot) && !self.covers_none.contains(&slot)
    }

    pub fn begin_cover(&mut self, slot: usize) {
        self.covers_asked.insert(slot);
    }

    pub fn apply_cover(&mut self, slot: usize, image: bool) {
        self.covers_asked.remove(&slot);
        if !image {
            self.covers_none.insert(slot);
        }
    }
}

pub fn restored_pose(saved: Option<(Tier, Pose)>, tier: Tier) -> Option<Pose> {
    match saved {
        Some((saved_tier, pose)) if saved_tier == tier => Some(pose),
        _ => None,
    }
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
