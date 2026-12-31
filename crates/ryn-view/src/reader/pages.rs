use std::sync::Arc;
use std::time::Instant;

use ryn_api::language_code::{three_letter, two_letter_of};
use ryn_api::listen::is_voice_id;
use ryn_api::voice::DEFAULT_LANGUAGE_TAG;
use ryn_api::{
    ApiResult, Backend, BookId, BookVoice, DictionaryInfo, LibraryId, RenderChapter, Timestamp,
};

use crate::book::state::BookTarget;
use crate::edit::actions::listening;
use crate::edit::voice_name;

use super::blocks::{Spot, opening, page_changes, place_of_page};
use super::folio;
use super::geometry::Geometry;
use super::held::CaretKeep;
use super::layout::{self, ChapterLayout, LayoutConfig, Measure, Need, Page, Paginator};
use super::model::{
    CountedChapter, LayoutKey, ReaderDoc, ReaderModel, ReaderPages, ShownNumbers, SpreadRef,
    read_chapter, remembered,
};
use super::source::Source;

#[derive(Clone)]
pub struct ChapterRequest {
    pub source: Source,
    pub book: BookId,
    pub index: u32,
    pub reads: Arc<parking_lot::Mutex<u64>>,
}

pub fn load_dictionaries(backend: &dyn Backend) -> Vec<DictionaryInfo> {
    backend.dictionaries().unwrap_or_default()
}

pub struct VoiceRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub language: Option<String>,
    pub term: String,
}

pub fn load_voice(backend: &dyn Backend, request: &VoiceRequest) -> Option<String> {
    backend
        .book_voice(&request.library, request.book)
        .ok()
        .and_then(|voice| speaking_voice(backend, &voice, request))
}

fn speaking_voice(
    backend: &dyn Backend,
    voice: &BookVoice,
    request: &VoiceRequest,
) -> Option<String> {
    let language = request.language.as_deref();
    let chosen = voice.chosen.as_deref();
    let automatic = voice.automatic.as_deref();
    let system = chosen.filter(|tag| !is_voice_id(tag));
    let spoken = language
        .or(automatic)
        .or(chosen.map(|_| DEFAULT_LANGUAGE_TAG));
    if system.is_none()
        && let Some(downloaded) = spoken
            .and_then(|language| listening(backend, language))
            .and_then(|listen| listen.voice_of_book(voice))
            .filter(|downloaded| downloaded.can_say(&request.term))
    {
        return Some(downloaded.name);
    }
    let speaks = |tag: &&str| language.is_none_or(|l| two_letter_of(tag) == two_letter_of(l));
    system
        .or(automatic)
        .filter(speaks)
        .or(language)
        .map(voice_name)
}

pub fn fetch_chapter(
    backend: &dyn Backend,
    request: &ChapterRequest,
) -> ApiResult<(RenderChapter, u64)> {
    read_chapter(&request.reads, || {
        request.source.chapter(backend, request.book, request.index)
    })
}

/// The pages of the next spread too, for a turn.
pub fn spread_need(spread: SpreadRef, per: usize) -> Need {
    match spread.page {
        usize::MAX => Need::All,
        page => Need::Pages(page.saturating_add(per.saturating_mul(2))),
    }
}

impl ReaderDoc {
    pub fn apply_dictionaries(&mut self, dictionaries: Vec<DictionaryInfo>) {
        self.credits = dictionaries
            .iter()
            .filter_map(|d| Some((d.name.clone(), d.attribution.clone()?.text)))
            .collect();
        self.retry.follow(&dictionaries, Timestamp::now());
        self.dictionaries = dictionaries;
    }

    pub fn voice_request(&self, term: &str) -> Option<VoiceRequest> {
        Some(VoiceRequest {
            library: self.source.library()?.clone(),
            book: self.book.book,
            language: self.book.language.as_deref().map(three_letter),
            term: term.to_owned(),
        })
    }
}

impl ReaderPages {
    pub fn kept_chapters(&self) -> (usize, usize) {
        (self.layouts.len(), self.chapters.len())
    }

    pub fn is_loading(&self) -> bool {
        !self.loading.is_empty()
    }

    pub fn pages_per_spread(&self) -> usize {
        self.geometry.map_or(1, |g| g.pages)
    }

    pub fn layout(&self, chapter: u32) -> Option<Arc<ChapterLayout>> {
        self.layouts.get(&chapter).cloned()
    }

    pub fn spread_start(&self, page: usize) -> usize {
        let per = self.pages_per_spread();
        page - page % per
    }

    pub fn page_count(&self, chapter: u32) -> Option<usize> {
        self.counts.get(&chapter).copied().or_else(|| {
            self.layouts
                .get(&chapter)
                .filter(|l| l.complete)
                .map(|l| l.pages.len())
        })
    }

    pub fn page_start(&self, chapter: u32, index: usize) -> Option<u32> {
        self.page_spot(chapter, index).map(|at| at.offset)
    }

    pub(super) fn page_spot(&self, chapter: u32, index: usize) -> Option<Spot> {
        match self.layouts.get(&chapter) {
            Some(layout) if index < layout.pages.len() => {
                layout.pages.get(index).map(|page| page.spot(chapter))
            }
            _ => self.counted.get(&chapter)?.spot(chapter, index),
        }
    }

    pub fn page_index(&self, at: Spot) -> Option<usize> {
        match self.layouts.get(&at.chapter).filter(|l| l.complete) {
            Some(layout) => Some(layout.page_of(at)),
            None => Some(self.counted.get(&at.chapter)?.page_of(at)),
        }
    }

    pub fn forget_failure(&mut self, chapter: u32) {
        self.paused.remove(&chapter);
        self.failed.remove(&chapter);
    }

    pub fn forget_count(&mut self, chapter: u32) {
        self.counts.remove(&chapter);
        self.counted.remove(&chapter);
        self.unchecked.remove(&chapter);
    }

    pub fn forget_counts(&mut self) {
        self.counts.clear();
        self.counted.clear();
        self.unchecked.clear();
    }
}

impl ReaderModel {
    pub fn begin_chapter(&mut self, index: u32) -> Option<ChapterRequest> {
        if index as usize >= self.doc.book.chapters.len()
            || self.pages.chapters.contains_key(&index)
            || self.pages.paused.contains(&index)
            || !self.pages.loading.insert(index)
        {
            return None;
        }
        Some(self.chapter_request(index))
    }

    pub fn holds_chapter(&self, index: u32) -> bool {
        self.pages.chapters.contains_key(&index) || self.pages.loading.contains(&index)
    }

    pub fn chapter_request(&self, index: u32) -> ChapterRequest {
        ChapterRequest {
            source: self.doc.source.clone(),
            book: self.doc.book.book,
            index,
            reads: self.pages.reads.clone(),
        }
    }

    pub fn keep_first_chapter(&mut self, first: super::open::FirstChapter) {
        if first.index != self.place.spread.chapter {
            return;
        }
        let Some(request) = self.begin_chapter(first.index) else {
            return;
        };
        let read = {
            let mut reads = request.reads.lock();
            *reads += 1;
            *reads
        };
        self.apply_chapter(first.index, false, first.chapter, read);
    }

    pub fn apply_chapter(
        &mut self,
        index: u32,
        quiet: bool,
        chapter: RenderChapter,
        read: u64,
    ) -> bool {
        self.pages.loading.remove(&index);
        self.pages.forget_failure(index);
        self.keep_chapter(index, read, chapter);
        !quiet || self.is_near(index)
    }

    pub fn chapter_failed(&mut self, index: u32, quiet: bool) -> bool {
        self.pages.loading.remove(&index);
        self.pages.paused.insert(index);
        let first = self.pages.failed.is_empty();
        let new = self.pages.failed.insert(index);
        new && (first || !quiet || self.is_near(index))
    }

    pub fn end_load_pause(&mut self) {
        self.pages.paused.clear();
        if let Some(find) = &mut self.find {
            for chunk in find.failed.drain() {
                find.asked.remove(&chunk);
            }
        }
    }

    pub fn use_layout_key(&mut self, key: LayoutKey) {
        if self.pages.layout_key != Some(key) {
            if self.pages.layout_key.is_some() {
                self.finish_turn_in_old_layout();
            }
            if let (Some(old), None) = (self.pages.layout_key, self.place.target()) {
                let place = self.place_to_show();
                // A font that loads is no change of the user: it moves no caret.
                let by_user = LayoutKey {
                    fonts: key.fonts,
                    ..old
                } != key;
                if by_user && !self.scrolls() {
                    self.leave_old_caret();
                    self.place.held.keep_caret(CaretKeep::MustShow);
                }
                self.show_again(place);
                if let Some(place) = place.filter(|_| !self.scrolls()) {
                    self.place.held.relay(place);
                }
            }
            self.pages.layouts.clear();
            self.pages.paginators.clear();
            self.pages.layout_key = Some(key);
            let remembered_key = self.remembered_key(key);
            let counted = remembered::get(&remembered_key);
            // Also without a count, this layout becomes the last layout of the book: the pages of
            // the highlights on the book page come from it.
            remembered::put(remembered_key, &counted);
            self.pages.counts = counted.iter().map(|(&c, k)| (c, k.starts.len())).collect();
            self.pages.unchecked = counted.keys().copied().collect();
            self.pages.counted = counted;
            let held: Vec<(u32, Vec<u32>)> = self
                .pages
                .chapters
                .iter()
                .map(|(&c, render)| (c, layout::note_ends(render)))
                .collect();
            for (chapter, ends) in held {
                self.check_count(chapter, &ends);
            }
        }
    }

    /// `pages.geometry` is already the one of the new layout.
    fn finish_turn_in_old_layout(&mut self) {
        let new = self.pages.geometry;
        if let (Some(geometry), Some(pages)) = (&mut self.pages.geometry, self.pages.spread_pages) {
            geometry.pages = pages;
        }
        self.finish_turn();
        self.pages.geometry = new;
    }

    fn check_count(&mut self, chapter: u32, ends: &[u32]) {
        self.pages.unchecked.remove(&chapter);
        let moved = self
            .pages
            .counted
            .get(&chapter)
            .is_some_and(|counted| counted.notes != ends);
        if moved {
            self.pages.forget_count(chapter);
        }
    }

    pub fn update_spread_layouts(&mut self, geometry: Geometry, measure: &dyn Measure) {
        let per = geometry.pages;
        let need = |spread: SpreadRef| spread_need(spread, per);
        let new_pages = self.follow_spread_pages(per);
        if let Some(target) = self.place.target_spot() {
            self.lay_out(target.chapter, Need::of(target), None, measure);
            self.reach_in_spread(per);
        }
        if self.place.target().is_none() {
            self.lay_out(
                self.place.spread.chapter,
                need(self.place.spread),
                None,
                measure,
            );
        }
        if let Some(turn) = self.place.turn {
            self.lay_out(turn.from.chapter, need(turn.from), None, measure);
            self.lay_out(turn.to.chapter, need(turn.to), None, measure);
        }
        self.resolve_last_spread();
        if let Some(turn) = &mut self.place.turn
            && turn.to.page == usize::MAX
            && let Some(layout) = self.pages.layouts.get(&turn.to.chapter)
            && layout.complete
        {
            let last = layout.pages.len().saturating_sub(1);
            turn.to.page = last - last % geometry.pages;
        }
        self.forget_far_chapters();
        if let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter)
            && layout.complete
        {
            let last = layout.pages.len().saturating_sub(1);
            self.place.spread.page = self.place.spread.page.min(last - last % geometry.pages);
            self.place.spread.page -= self.place.spread.page % geometry.pages;
        }
        if new_pages && self.place.target().is_none() {
            self.keep_caret_on_spread(per);
        }
        self.follow_caret(per);
        self.keep_reading_position();
    }

    pub(super) fn follow_caret(&mut self, per: usize) {
        if self.place.held.caret() != CaretKeep::CanBeOld || self.place.target().is_some() {
            return;
        }
        let caret = self.place.a11y_caret;
        if caret.is_none_or(|(chapter, offset)| self.spread_holds(chapter, offset, per)) {
            self.place.held.keep_caret(CaretKeep::Showed);
        }
    }

    /// Call it while the old layout still gives the place.
    pub(super) fn leave_old_caret(&mut self) {
        let by_reader = self.place.placed_caret().is_some();
        if (by_reader || self.place.held.caret() == CaretKeep::CanBeOld)
            && self.place.a11y_caret.is_some()
            && let Some(place) = self.place_to_show()
        {
            self.place.place_caret(Some(place.text_place()));
        }
    }

    /// The caret comes to the place, not to the start of its page, which can be before the place.
    fn keep_caret_on_spread(&mut self, per: usize) {
        self.place.held.keep_caret(CaretKeep::Showed);
        let SpreadRef { chapter, page } = self.place.spread;
        if let Some((caret_chapter, caret)) = self.place.a11y_caret
            && caret_chapter == chapter
            && let Some(layout) = self.pages.layouts.get(&chapter)
            && !(page..page.saturating_add(per)).contains(&layout.page_for_offset(caret))
        {
            let place = self.place_to_show().map(Spot::text_place);
            self.place.place_caret(place);
        }
    }

    /// Until the next frame, the spread of a jump is the first page of its chapter. An action that
    /// uses or stores the place of now calls this first. If `target` stays, no layout holds it.
    pub(super) fn reach_target(&mut self) {
        if !self.scrolls() {
            self.reach_in_spread(self.pages.pages_per_spread());
        } else if self.place.target().is_some() {
            self.reach_in_column();
            if let Some(geometry) = self.pages.geometry
                && self.place.target().is_none()
            {
                self.fill_view(geometry.view_height);
            }
        }
    }

    fn reach_in_spread(&mut self, per: usize) {
        let Some(target) = self.place.target_spot() else {
            return;
        };
        let Some(layout) = self.pages.layouts.get(&target.chapter) else {
            return;
        };
        if !layout.reaches_spot(target) {
            return;
        }
        let page = layout.page_of(target);
        self.place.spread.page = page - page % per;
        self.place.held.reach(target.chapter, target.offset);
        // A new layout can leave the caret outside the pages that show. After a jump the caret
        // stays: Say All reads on from there.
        if self.place.held.caret() == CaretKeep::MustShow {
            self.keep_caret_on_spread(per);
        }
    }

    /// The contents panel can make one page of a spread of two and keep the layout key. The page
    /// of the old spread is still the one of the place here. `true`: another number of pages shows.
    /// A turn that runs ends first: else its page counts in a spread that never showed it.
    fn follow_spread_pages(&mut self, per: usize) -> bool {
        let Some(before) = self.pages.spread_pages.filter(|&before| before != per) else {
            self.pages.spread_pages = Some(per);
            return false;
        };
        if self.place.turn.is_some() {
            self.finish_turn_in_old_layout();
            self.follow_caret(before);
        }
        self.pages.spread_pages = Some(per);
        if self.place.target().is_none()
            && let Some(place) = self.place_to_show()
            && let Some(layout) = self.pages.layouts.get(&place.chapter).cloned()
        {
            self.leave_old_caret();
            self.place.held.relay(place);
            let page = layout.page_of(place);
            self.place.spread.page = page - page % per;
        }
        true
    }

    pub fn lay_out(
        &mut self,
        chapter: u32,
        need: Need,
        deadline: Option<Instant>,
        measure: &dyn Measure,
    ) {
        let Some(key) = self.pages.layout_key else {
            return;
        };
        if let Some(layout) = self.pages.layouts.get(&chapter)
            && (layout.complete || (deadline.is_none() && layout.has(need)))
        {
            return;
        }
        let Some(render) = self.pages.chapters.get(&chapter).cloned() else {
            return;
        };
        let hyphenate = layout::hyphenates(self.doc.book.language.as_deref());
        let paginator = self.pages.paginators.entry(chapter).or_insert_with(|| {
            Paginator::new(
                render,
                LayoutConfig {
                    width: key.width,
                    height: key.height,
                    font_size: key.font_size,
                    line_spacing: key.line_spacing,
                    hyphenate,
                    scroll: key.scroll,
                },
            )
        });
        if !paginator.has(need) {
            paginator.advance(measure, need, deadline);
        }
        let complete = paginator.is_complete();
        if complete || deadline.is_none() {
            let layout = paginator.layout();
            if complete {
                self.pages.paginators.remove(&chapter);
                self.pages.counts.insert(chapter, layout.pages.len());
                let notes = self
                    .pages
                    .chapters
                    .get(&chapter)
                    .map(|render| layout::note_ends(render))
                    .unwrap_or_default();
                self.pages.counted.insert(
                    chapter,
                    CountedChapter {
                        starts: layout.pages.iter().map(|p| p.start).collect(),
                        marks: page_changes(&layout.pages),
                        openings: (0..)
                            .zip(&layout.pages)
                            .filter(|(_, page)| opening(page).is_some())
                            .map(|(index, page)| (index, place_of_page(page)))
                            .collect(),
                        notes,
                    },
                );
                remembered::put(self.remembered_key(key), &self.pages.counted);
            }
            if self.is_near(chapter) || deadline.is_none() {
                self.pages.layouts.insert(chapter, Arc::new(layout));
            } else {
                self.pages.chapters.remove(&chapter);
                self.pages.chapter_reads.remove(&chapter);
            }
        }
    }

    fn remembered_key(&self, key: LayoutKey) -> remembered::Key {
        remembered::Key {
            source: match &self.doc.source {
                Source::Library(library) => library.0.clone(),
                // Not UI text: a key of the page-count cache.
                Source::File(file) => format!("file:{}", file.0),
            },
            book: self.doc.book.book.0,
            paths: self.doc.book.chapters.clone(),
            lengths: self.doc.book.chapter_lengths.clone(),
            sizes: [
                key.width.to_bits(),
                key.height.to_bits(),
                key.font_size.to_bits(),
                key.line_spacing.to_bits(),
                key.spacing.letter.to_bits(),
                key.spacing.word.to_bits(),
            ],
            family: key.family,
            hyphenate: layout::hyphenates(self.doc.book.language.as_deref()),
            fonts: key.fonts,
            private: self.doc.private,
            scroll: key.scroll,
        }
    }

    pub fn column_loads(&self) -> std::ops::RangeInclusive<u32> {
        let (first, last) = self.place.column_chapters;
        first.saturating_sub(1)..=last + 1
    }

    pub fn is_near(&self, chapter: u32) -> bool {
        if self.scrolls() {
            let (first, last) = self.place.column_chapters;
            return chapter + 1 >= first && chapter <= last + 1;
        }
        chapter.abs_diff(self.place.spread.chapter) <= 1
            || self
                .place
                .turn
                .is_some_and(|t| t.from.chapter == chapter || t.to.chapter == chapter)
    }

    pub fn forget_far_chapters(&mut self) {
        let near: Vec<u32> = (0..self.doc.book.chapters.len() as u32)
            .filter(|&c| self.is_near(c))
            .collect();
        let counts = &self.pages.counts;
        self.pages.layouts.retain(|c, _| near.contains(c));
        self.pages
            .paginators
            .retain(|c, _| near.contains(c) || !counts.contains_key(c));
        self.pages
            .chapters
            .retain(|c, _| near.contains(c) || !counts.contains_key(c));
    }

    pub fn page_counts(&self) -> Vec<Option<usize>> {
        (0..self.doc.book.chapters.len() as u32)
            .map(|c| self.pages.page_count(c))
            .collect()
    }

    pub fn page_starts_to_keep(&mut self) -> Option<(BookTarget, ryn_api::PageStarts)> {
        let Source::Library(library) = &self.doc.source else {
            return None;
        };
        if self.doc.private || self.counts_missing() {
            return None;
        }
        let book = self.doc.book.book;
        let starts = crate::book::highlights::session_page_starts(library, book)?;
        if self.pages.kept_starts.as_ref() == Some(&starts) {
            return None;
        }
        self.pages.kept_starts = Some(starts.clone());
        Some((
            BookTarget {
                library: library.clone(),
                book,
            },
            starts,
        ))
    }

    pub fn counts_missing(&self) -> bool {
        !self.pages.unchecked.is_empty()
            || (0..self.doc.book.chapters.len() as u32).any(|c| !self.pages.counts.contains_key(&c))
    }

    pub fn chapters_to_count(&self, ahead: usize, moving: bool) -> Vec<u32> {
        let count = self.doc.book.chapters.len() as u32;
        let (failed, other): (Vec<u32>, Vec<u32>) = (0..count)
            .filter(|c| {
                (!self.pages.counts.contains_key(c) || self.pages.unchecked.contains(c))
                    && !self.pages.chapters.contains_key(c)
                    && !self.pages.loading.contains(c)
                    && !self.pages.paused.contains(c)
            })
            .partition(|c| self.pages.failed.contains(c));
        let busy = self.pages.loading.len() + self.pages.paused.len();
        // Else a few chapters that never load stop the count of all others.
        other
            .into_iter()
            .chain(failed)
            .take(ahead.saturating_sub(busy))
            .filter(|_| !moving)
            .collect()
    }

    /// The counting has nothing to load or to lay out until the pause of a failed load ends.
    pub fn counting_waits(&self, ahead: usize) -> bool {
        !self.pages.paused.is_empty()
            && self.pages.loading.is_empty()
            && self.next_count_chapter(false).is_none()
            && self.chapters_to_count(ahead, false).is_empty()
    }

    pub fn next_count_chapter(&self, moving: bool) -> Option<u32> {
        let count = self.doc.book.chapters.len() as u32;
        let far = || {
            (0..count)
                .find(|c| !self.pages.counts.contains_key(c) && self.pages.chapters.contains_key(c))
        };
        self.near_chapter().or_else(|| far().filter(|_| !moving))
    }

    pub fn shown_numbers(&self, contents_open: bool) -> ShownNumbers {
        let counts = self.page_counts();
        let page = match self.place.spread.page {
            usize::MAX => None,
            page => folio::book_page(&counts, self.place.spread.chapter as usize, page),
        };
        let total = folio::total_pages(&counts);
        let others = contents_open
            || self.find.is_some()
            || self.place.back_to.is_some()
            || self.doc.private;
        ShownNumbers {
            page,
            total,
            counts: others.then_some(counts),
        }
    }

    pub fn folio_of(
        &self,
        chapter: u32,
        index: usize,
        page: &Page,
        counts: &[Option<usize>],
    ) -> (Option<String>, Option<usize>) {
        let side = match (self.pages.pages_per_spread(), index % 2) {
            (1, _) => folio::PageSide::Single,
            (_, 0) => folio::PageSide::Left,
            _ => folio::PageSide::Right,
        };
        (
            folio::running_head(
                &self.doc.book.toc,
                &self.doc.book.title,
                side,
                chapter,
                page.start,
                page.end,
            ),
            folio::book_page(counts, chapter as usize, index),
        )
    }

    pub fn keep_chapter(&mut self, index: u32, read: u64, chapter: RenderChapter) {
        if self
            .pages
            .chapter_reads
            .get(&index)
            .is_some_and(|&kept| kept > read)
        {
            return;
        }
        self.pages.chapter_reads.insert(index, read);
        let chapter = self.marks.with_pending(index, chapter);
        let chapter = self.follow_cards(index, chapter);
        self.show_chapter(index, chapter);
        self.place_awaited_highlight(index);
    }

    pub(super) fn show_chapter(&mut self, index: u32, chapter: RenderChapter) {
        let ends = layout::note_ends(&chapter);
        let marks_moved = self
            .pages
            .chapters
            .get(&index)
            .is_some_and(|old| layout::note_ends(old) != ends);
        self.check_count(index, &ends);
        if marks_moved {
            if index == self.place.spread.chapter && self.place.target().is_none() {
                // The view Scroll keeps its page and its distance: the note moves a few words.
                if self.scrolls() {
                    self.leave_view();
                } else {
                    self.show_again(self.place_to_show());
                }
            }
            self.pages.layouts.remove(&index);
            self.pages.paginators.remove(&index);
            self.pages.forget_count(index);
        }
        self.pages.chapters.insert(index, Arc::new(chapter));
    }
}

#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "pages_remembered_notes_tests.rs"]
mod remembered_notes_tests;

#[cfg(test)]
#[path = "pages_keep_starts_tests.rs"]
mod keep_starts_tests;

#[cfg(test)]
#[path = "pages_last_layout_tests.rs"]
mod last_layout_tests;

#[cfg(test)]
#[path = "pages_new_layout_in_a_turn_tests.rs"]
mod new_layout_in_a_turn_tests;

#[cfg(test)]
#[path = "pages_look_beyond_the_layout_tests.rs"]
mod look_beyond_the_layout_tests;
