//! The chapters and their pages: the load of a chapter, the layout, the page counts, and
//! the chapters that the reader keeps.

use std::sync::Arc;
use std::time::Instant;

use ryn_api::{ApiResult, Backend, BookId, DictionaryInfo, LibraryId, RenderChapter, Timestamp};

use crate::book::state::BookTarget;

use super::folio;
use super::geometry::Geometry;
use super::layout::{self, ChapterLayout, LayoutConfig, Measure, Need, Page, Paginator};
use super::model::{
    CountedChapter, LayoutKey, ReaderDoc, ReaderModel, ReaderPages, ShownNumbers, SpreadRef,
    read_chapter, remembered,
};
use super::source::Source;

/// What a read of a chapter needs.
#[derive(Clone)]
pub struct ChapterRequest {
    pub source: Source,
    pub book: BookId,
    pub index: u32,
    /// The count of chapter reads. The read takes the next number under its lock.
    pub reads: Arc<parking_lot::Mutex<u64>>,
}

/// Asks the backend for the dictionaries. Without an answer the popover shows no credit:
/// it is no error of the reader.
pub fn load_dictionaries(backend: &dyn Backend) -> ApiResult<Vec<DictionaryInfo>> {
    Ok(backend.dictionaries().unwrap_or_default())
}

/// Asks the backend for the voice of the book, as a BCP 47 tag.
pub fn load_voice(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<Option<String>> {
    Ok(backend
        .book_voice(library, book)
        .ok()
        .and_then(|v| v.effective().map(str::to_owned)))
}

/// Reads a chapter, and gives it with the number of the read.
pub fn fetch_chapter(
    backend: &dyn Backend,
    request: &ChapterRequest,
) -> ApiResult<(RenderChapter, u64)> {
    read_chapter(&request.reads, || {
        request.source.chapter(backend, request.book, request.index)
    })
}

/// What the layout of `spread` needs, with `per` pages in a spread: its pages and the pages
/// of the next spread, for a turn. "The last spread" of a chapter needs the whole chapter.
pub fn spread_need(spread: SpreadRef, per: usize) -> Need {
    match spread.page {
        usize::MAX => Need::All,
        page => Need::Pages(page.saturating_add(per.saturating_mul(2))),
    }
}

impl ReaderDoc {
    /// Keeps the dictionaries of the backend, and the credit of each one that asks for one.
    pub fn apply_dictionaries(&mut self, dictionaries: Vec<DictionaryInfo>) {
        self.credits = dictionaries
            .iter()
            .filter_map(|d| Some((d.name.clone(), d.attribution.clone()?.text)))
            .collect();
        self.retry.follow(&dictionaries, Timestamp::now());
        self.dictionaries = dictionaries;
    }

    /// The request of the voice of the book. Only the first call asks; a file has no
    /// library, and asks for none.
    pub fn voice_request(&mut self) -> Option<(LibraryId, BookId)> {
        if std::mem::replace(&mut self.voice_asked, true) {
            return None;
        }
        Some((self.source.library()?.clone(), self.book.book))
    }
}

impl ReaderPages {
    /// The chapters whose pages and whose render trees the reader keeps.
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

    /// The first page of the spread that holds `page`.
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

    /// The start of page `index` of `chapter`, from its kept pages, else from the layout
    /// of its count.
    pub fn page_start(&self, chapter: u32, index: usize) -> Option<u32> {
        match self.layouts.get(&chapter) {
            Some(layout) if index < layout.pages.len() => layout.pages.get(index).map(|p| p.start),
            _ => self.counted.get(&chapter)?.starts.get(index).copied(),
        }
    }

    /// The index of the page that holds `offset` of `chapter`, if its pages are known: the
    /// chapter is laid out in full, or its count keeps the starts of its pages.
    pub fn page_index(&self, chapter: u32, offset: u32) -> Option<usize> {
        match self.layouts.get(&chapter).filter(|l| l.complete) {
            Some(layout) => Some(layout.page_for_offset(offset)),
            None => Some(self.counted.get(&chapter)?.page_for_offset(offset)),
        }
    }

    /// Drops the page count of `chapter`: the counting counts it again.
    pub fn forget_count(&mut self, chapter: u32) {
        self.counts.remove(&chapter);
        self.counted.remove(&chapter);
        self.unchecked.remove(&chapter);
    }

    /// Drops every page count.
    pub fn forget_counts(&mut self) {
        self.counts.clear();
        self.counted.clear();
        self.unchecked.clear();
    }
}

impl ReaderModel {
    /// The request of a chapter that the reader has not and does not wait for. It marks the
    /// chapter as loading. `None` if there is nothing to read.
    pub fn begin_chapter(&mut self, index: u32) -> Option<ChapterRequest> {
        if index as usize >= self.doc.book.chapters.len()
            || self.pages.chapters.contains_key(&index)
            || !self.pages.loading.insert(index)
        {
            return None;
        }
        Some(self.chapter_request(index))
    }

    /// The request of a chapter, whether or not the reader has it.
    pub fn chapter_request(&self, index: u32) -> ChapterRequest {
        ChapterRequest {
            source: self.doc.source.clone(),
            book: self.doc.book.book,
            index,
            reads: self.pages.reads.clone(),
        }
    }

    /// Keeps the chapter that the open of the book read with the book
    /// ([`super::open::open_reader_with`]). A chapter other than the first chapter of the
    /// place changes nothing: the reader then reads its first chapter itself.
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

    /// Keeps a chapter that [`Self::begin_chapter`] asked for. The return value is true if
    /// the reader draws again: always, or with `quiet` only if the chapter is near the
    /// spread now.
    pub fn apply_chapter(
        &mut self,
        index: u32,
        quiet: bool,
        chapter: RenderChapter,
        read: u64,
    ) -> bool {
        self.pages.loading.remove(&index);
        self.keep_chapter(index, read, chapter);
        !quiet || self.is_near(index)
    }

    /// Takes the layouts of `key`: a new size or new settings drop the layouts that do not
    /// fit, and keep the place.
    pub fn use_layout_key(&mut self, key: LayoutKey) {
        if self.pages.layout_key != Some(key) {
            if let (Some(_), None) = (self.pages.layout_key, self.place.target) {
                // The view Pages keeps the offset of the last new layout until a turn or a
                // jump (`ReaderPlace::relaid`), else the offset of the last jump
                // (`kept_offset`): the start of the spread of a narrower layout is before
                // it, and each new layout moved the place back.
                if self.scrolls() {
                    self.place.target = self.kept_offset();
                } else {
                    // The place where the book opened stays too (`ReaderPlace::opening`).
                    let opening = self
                        .place
                        .opening
                        .filter(|(chapter, _)| *chapter == self.place.spread.chapter)
                        .map(|(_, offset)| offset);
                    self.place.target =
                        self.place.relaid.or(opening).or_else(|| self.kept_offset());
                    self.place.relaid = self.place.target;
                }
            }
            self.pages.layouts.clear();
            self.pages.paginators.clear();
            self.pages.layout_key = Some(key);
            // The remembered counts show at once. The counting loads each of their
            // chapters once, and counts again a chapter whose notes changed since.
            let remembered_key = self.remembered_key(key);
            let counted = remembered::get(&remembered_key);
            // This layout becomes the last layout of the book, also before it has a count:
            // the pages of the highlights of the book page come from it
            // (`book::highlights::ReaderLayoutPages`).
            remembered::put(remembered_key, &counted);
            self.pages.counts = counted.iter().map(|(&c, k)| (c, k.starts.len())).collect();
            self.pages.unchecked = counted.keys().copied().collect();
            self.pages.counted = counted;
            // The chapters that the reader holds need no load.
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

    /// Checks the count of `chapter` against the note ends of its render: a count of other
    /// note ends goes, and the counting counts the chapter again.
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

    /// The layouts of the view Pages. Only the pages that show are laid out now, with the
    /// next spread for a turn; the counting lays out the rest between frames. The last
    /// spread of a chapter needs the whole chapter.
    ///
    /// In the view Pages, the stored reading position is the start of the first page of the
    /// spread. A place that opens in the middle of a page (a stored position from a device
    /// or from the view Scroll, or "Show in book" of a highlight) shows its page, and the
    /// start of that page counts as stored: the reader stores no new position before the
    /// user moves. So "Show in book" keeps the place of the reading until the user turns a
    /// page.
    pub fn update_spread_layouts(&mut self, geometry: Geometry, measure: &dyn Measure) {
        let per = geometry.pages;
        let need = |spread: SpreadRef| spread_need(spread, per);
        if let Some(offset) = self.place.target {
            self.lay_out(
                self.place.spread.chapter,
                Need::Offset(offset),
                None,
                measure,
            );
            if let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter)
                && (layout.complete
                    || layout.page_for_offset(offset) + 1 < layout.pages.len()
                    || layout.pages.last().is_some_and(|p| p.end > offset))
            {
                let page = layout.page_for_offset(offset);
                self.place.spread.page = page - page % per;
                self.place.target = None;
                // A caret of the screen reader that a new layout left outside the pages
                // that show goes to the start of the spread: otherwise, after the contents
                // panel narrowed the reader to page 12, the focus on the page reads a line
                // of page 13. A jump keeps the caret that it put: Say All reads on from
                // there.
                let spread = self.place.spread.page;
                if self.place.relaid.is_some()
                    && let Some((chapter, caret)) = self.place.a11y_caret
                    && chapter == self.place.spread.chapter
                    && !(spread..spread.saturating_add(per))
                        .contains(&layout.page_for_offset(caret))
                {
                    self.place.a11y_caret =
                        layout.pages.get(spread).map(|first| (chapter, first.start));
                }
                // The place of the view Pages until the next turn: a new layout shows the
                // spread that holds this offset, not the start of the left page.
                self.place.anchor = Some(offset);
                // The spread of the stored place shows it: its start counts as stored, so
                // the reader stores no new place before a move. "Show in book" opens at a
                // highlight in the middle of a page and keeps the place of the reading.
                let chapter = self
                    .doc
                    .book
                    .chapters
                    .get(self.place.spread.chapter as usize);
                let stored = self
                    .place
                    .saved
                    .as_ref()
                    .is_some_and(|s| Some(&s.chapter) == chapter && s.offset == offset);
                if stored {
                    self.place.saved = self.spread_position();
                }
            }
        }
        if self.place.target.is_none() {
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
        // A spread past the end (after the window got wider) moves back.
        if let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter)
            && layout.complete
        {
            let last = layout.pages.len().saturating_sub(1);
            self.place.spread.page = self.place.spread.page.min(last - last % geometry.pages);
            self.place.spread.page -= self.place.spread.page % geometry.pages;
        }
        self.follow_spread_pages(per);
    }

    /// A new count of the pages of a spread that keeps the layout (the contents panel
    /// beside a page that keeps its column) is a new layout of the place: the place is no
    /// news of the footer until a turn or a jump (`ReaderPlace::relaid`), and a caret of
    /// the screen reader that is not on the pages that show goes to the start of the spread
    /// (`docs/ui/accessibility.md`, "The robots").
    fn follow_spread_pages(&mut self, per: usize) {
        let before = self.pages.spread_pages.replace(per);
        if before.is_none_or(|before| before == per)
            || self.place.target.is_some()
            || self.place.turn.is_some()
        {
            return;
        }
        let chapter = self.place.spread.chapter;
        let Some(layout) = self.pages.layouts.get(&chapter).cloned() else {
            return;
        };
        let spread = self.place.spread.page;
        if self.place.relaid.is_none() {
            self.place.relaid = self.kept_offset();
        }
        if let Some((caret_chapter, caret)) = self.place.a11y_caret
            && caret_chapter == chapter
            && !(spread..spread.saturating_add(per)).contains(&layout.page_for_offset(caret))
        {
            self.place.a11y_caret = layout.pages.get(spread).map(|first| (chapter, first.start));
        }
    }

    /// Lays out `chapter` until it has `need`, if it is loaded and the reader has a layout
    /// key. A layout in part goes to `layouts` only when the pages there do not have
    /// `need`: with a `deadline` (the background work), only when it is complete.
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
                        notes,
                    },
                );
                remembered::put(self.remembered_key(key), &self.pages.counted);
            }
            if self.is_near(chapter) || deadline.is_none() {
                self.pages.layouts.insert(chapter, Arc::new(layout));
            } else {
                // A far chapter was laid out for its page count only.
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
        }
    }

    /// The chapters that the view Scroll loads: the chapters of the column, and the chapter
    /// before and after them. They are the chapters that [`Self::is_near`] keeps.
    pub fn column_loads(&self) -> std::ops::RangeInclusive<u32> {
        let (first, last) = self.place.column_chapters;
        first.saturating_sub(1)..=last + 1
    }

    /// True for the chapters whose pages the reader keeps: the chapter of the spread, the
    /// chapters before and after it, and the chapters of a turn.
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

    /// Drops the pages and the render trees of the far chapters. A far chapter keeps its
    /// page count; it loads and is laid out again when it is near.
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

    /// The page starts of the whole book for a later session, once the count of the whole
    /// book ended: the book of `target`, and the starts of the last layout of the reader
    /// (`book::highlights::session_page_starts`), for `book::actions::keep_page_starts`.
    /// The Highlights tab of a later session gives the page of a highlight from them, also
    /// when the session quits from the reader (`docs/ui/accessibility.md`, "The decisions of
    /// the owner"). `None` while a chapter has no count, for a private reading and a book
    /// file, and for the starts that the reader gave last: the call goes once for each
    /// layout.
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

    /// True while a chapter has no page count, or has a remembered count that is not
    /// checked yet.
    pub fn counts_missing(&self) -> bool {
        !self.pages.unchecked.is_empty()
            || (0..self.doc.book.chapters.len() as u32).any(|c| !self.pages.counts.contains_key(&c))
    }

    /// The chapters that the counting of the pages loads now: the first chapters without a
    /// page count or with an unchecked remembered count that the reader neither holds nor
    /// loads, so that at most `ahead` loads run. None while the column of the view Scroll
    /// moves (`moving`).
    pub fn chapters_to_count(&self, ahead: usize, moving: bool) -> Vec<u32> {
        let count = self.doc.book.chapters.len() as u32;
        (0..count)
            .filter(|c| {
                (!self.pages.counts.contains_key(c) || self.pages.unchecked.contains(c))
                    && !self.pages.chapters.contains_key(c)
                    && !self.pages.loading.contains(c)
            })
            .take(ahead.saturating_sub(self.pages.loading.len()))
            .filter(|_| !moving)
            .collect()
    }

    /// The chapter that the counting of the pages lays out next: the chapter near the view
    /// that is not laid out in full, else the first loaded chapter without a page count.
    /// While the column of the view Scroll moves (`moving`), only the chapter near the
    /// view.
    pub fn next_count_chapter(&self, moving: bool) -> Option<u32> {
        let count = self.doc.book.chapters.len() as u32;
        let far = || {
            (0..count)
                .find(|c| !self.pages.counts.contains_key(c) && self.pages.chapters.contains_key(c))
        };
        self.near_chapter().or_else(|| far().filter(|_| !moving))
    }

    /// What the page counts change on the screen now. `contents_open` is true while the
    /// contents panel shows.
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

    /// The running head and the number in the book of page `index` of `chapter`.
    pub fn folio_of(
        &self,
        chapter: u32,
        index: usize,
        page: &Page,
        counts: &[Option<usize>],
    ) -> (Option<String>, Option<usize>) {
        // A spread of two pages starts at an even page.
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

    /// Keeps `chapter` as chapter `index`, from read `read` of the backend, unless the
    /// reader has the chapter from a later read.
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
        // A note mark takes room in the line: a new or removed note lays the chapter out
        // again, at the same place.
        let ends = layout::note_ends(&chapter);
        let marks_moved = self
            .pages
            .chapters
            .get(&index)
            .is_some_and(|old| layout::note_ends(old) != ends);
        // A count, also a remembered one, belongs to the note ends of its layout.
        self.check_count(index, &ends);
        if marks_moved {
            // The view Scroll keeps its page and its distance: the note moves a few words.
            if index == self.place.spread.chapter && self.place.target.is_none() && !self.scrolls()
            {
                self.place.target = self.current_offset();
            }
            self.pages.layouts.remove(&index);
            self.pages.paginators.remove(&index);
            self.pages.forget_count(index);
        }
        // A new highlight that waits for its store stays on the page.
        let chapter = self.marks.with_pending(index, chapter);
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
