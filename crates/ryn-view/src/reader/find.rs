use std::collections::{HashMap, HashSet};
use std::ops::Range;

use ryn_api::reading_place::{find_query, first_word_start};
use ryn_api::{ApiResult, Backend, BookId, BookMatch, BookSearch, MatchContext};

use ryn_text::text;

use super::blocks::{Spot, is_without_text_at, opening};
use super::footer::BackItem;
use super::held::{Arrival, ReadPlace};
use super::layout::Measure;
use super::model::{KeptFor, ReaderModel, ReaderPlace, SpreadRef};
use super::pages::spread_need;
use super::place::PositionRequest;
use super::source::Source;
use crate::listen::reader::NewPlace;

pub const CHUNK: usize = 32;

pub fn chunks(rows: Range<usize>) -> Range<usize> {
    if rows.is_empty() {
        return 0..0;
    }
    rows.start / CHUNK..(rows.end - 1) / CHUNK + 1
}

pub fn chunk_rows(chunk: usize, n: usize) -> Range<usize> {
    (chunk * CHUNK).min(n)..((chunk + 1) * CHUNK).min(n)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindFromSelection {
    pub query: String,
    pub at: (u32, u32),
}

#[derive(Default)]
pub struct Find {
    pub query: String,
    pub matches: Vec<BookMatch>,
    /// The serial of the search that gave `matches`: a later search can run already.
    pub matches_serial: u64,
    pub contexts: HashMap<usize, MatchContext>,
    pub asked: HashSet<usize>,
    /// The chunks of `asked` whose request failed. They leave both sets after a pause.
    pub failed: HashSet<usize>,
    pub failure_said: bool,
    pub current: Option<usize>,
    pub shown: bool,
    pub list_open: bool,
    pub searching: bool,
    /// `list_open` does not give it: the user can close the list while the search runs.
    pub answer_moves_page: bool,
    pub at: Option<(u32, u32)>,
    pub said: Option<(SaidResult, String)>,
    /// The front end puts it into the key of the status node: a new node makes the screen reader
    /// say the same words again.
    pub said_serial: u64,
    pub next_key: String,
}

pub type SaidResult = (usize, Option<(u32, u32)>, bool, Option<String>);

impl Find {
    pub fn new() -> Find {
        Find::default()
    }

    fn clear_matches(&mut self) {
        self.query = String::new();
        self.matches.clear();
        self.matches_serial = 0;
        self.forget_contexts();
        self.current = None;
        self.searching = false;
    }

    fn forget_contexts(&mut self) {
        self.contexts.clear();
        self.asked.clear();
        self.failed.clear();
        self.failure_said = false;
    }

    pub fn shows_list(&self) -> bool {
        self.list_open && !self.matches.is_empty()
    }

    pub fn position_text(&self) -> Option<String> {
        if self.query.trim().is_empty() {
            return None;
        }
        Some(match (self.matches.len(), self.current) {
            (0, _) => text!("reader-find-no-matches").to_owned(),
            (n, Some(i)) => text!(
                "reader-find-position",
                current = crate::state::grouped(i as u64 + 1),
                count = crate::state::grouped(n as u64)
            ),
            (n, None) => text!(
                "reader-find-matches",
                count = n,
                shown = crate::state::grouped(n as u64)
            ),
        })
    }

    pub fn spoken_position(&self) -> Option<String> {
        if self.query.trim().is_empty() || (self.searching && self.matches.is_empty()) {
            return None;
        }
        let n = self.matches.len();
        let Some(i) = self.current.filter(|_| n > 0) else {
            return self.position_text();
        };
        let current = crate::state::grouped(i as u64 + 1);
        let count = crate::state::grouped(n as u64);
        let keys = !self.shown && !self.next_key.is_empty();
        let next = self.next_key.as_str();
        Some(match self.contexts.get(&i) {
            Some(c) => {
                let context = format!("{}{}{}", c.before, c.text, c.after)
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                if keys && ends_sentence(&context) {
                    text!(
                        "reader-find-spoken-match-keys-ended",
                        total = n,
                        current = current,
                        count = count,
                        context = context,
                        next = next
                    )
                } else if keys {
                    text!(
                        "reader-find-spoken-match-keys",
                        total = n,
                        current = current,
                        count = count,
                        context = context,
                        next = next
                    )
                } else {
                    text!(
                        "reader-find-spoken-match",
                        current = current,
                        count = count,
                        context = context
                    )
                }
            }
            None if keys => text!(
                "reader-find-spoken-position-keys",
                total = n,
                current = current,
                count = count,
                next = next
            ),
            None => text!(
                "reader-find-spoken-position",
                current = current,
                count = count
            ),
        })
    }

    pub fn spoken_current(&self) -> Option<String> {
        let n = self.matches.len();
        let i = self.current.filter(|i| *i < n)?;
        Some(text!(
            "reader-find-spoken-position",
            current = crate::state::grouped(i as u64 + 1),
            count = crate::state::grouped(n as u64)
        ))
    }

    /// The text around the match grows with each letter of the query, so the words alone would say
    /// the same match again.
    pub fn update_status(&mut self, hold: bool) {
        if hold {
            return;
        }
        let Some(words) = self.spoken_position() else {
            self.said = None;
            return;
        };
        let n = self.matches.len();
        let current = self.current.filter(|i| *i < n);
        let key: SaidResult = (
            n,
            current.map(|i| (self.matches[i].chapter, self.matches[i].start)),
            current.is_some_and(|i| self.contexts.contains_key(&i)),
            current.is_none().then(|| self.query.clone()),
        );
        if self.said.as_ref().is_some_and(|(said, _)| *said == key) {
            return;
        }
        self.said = Some((key, words));
        self.said_serial += 1;
    }

    pub fn say_again(&mut self) -> bool {
        if self.said.is_none() {
            return false;
        }
        self.said_serial += 1;
        true
    }

    pub fn status_words(&self) -> Option<&str> {
        self.said.as_ref().map(|(_, words)| words.as_str())
    }

    pub fn count_text(&self) -> String {
        let n = self.matches.len();
        text!(
            "reader-find-count",
            count = n,
            shown = crate::state::grouped(n as u64)
        )
    }

    pub fn in_range(
        &self,
        chapter: u32,
        start: u32,
        end: u32,
    ) -> impl Iterator<Item = (usize, &BookMatch)> {
        let first = self
            .matches
            .partition_point(|m| (m.chapter, m.end) <= (chapter, start));
        self.matches[first..]
            .iter()
            .enumerate()
            .take_while(move |(_, m)| m.chapter == chapter && m.start < end)
            .map(move |(i, m)| (first + i, m))
    }

    pub fn dims_page(&self, chapter: u32, pages: &[Range<u32>], index: usize) -> bool {
        let Some(m) = self
            .current
            .filter(|_| self.list_open)
            .and_then(|i| self.matches.get(i))
            .filter(|m| m.chapter == chapter)
        else {
            return false;
        };
        let holds = |page: &Range<u32>| m.start < page.end && page.start < m.end;
        pages.get(index).is_some_and(|page| !holds(page)) && pages.iter().any(holds)
    }

    pub fn next_match(&self, forward: bool) -> Option<usize> {
        let n = self.matches.len();
        let current = self.current?;
        Some(if !self.shown {
            current
        } else if forward {
            (current + 1) % n
        } else {
            (current + n - 1) % n
        })
    }
}

pub(crate) fn ends_sentence(text: &str) -> bool {
    text.trim_end()
        .trim_end_matches(['”', '’', '"', '\'', ')', ']', '»', '」', '』', '）'])
        .ends_with(['.', '!', '?', '…', '。', '．', '！', '？'])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindStart {
    Closed,
    Cleared,
    Search(FindRequest),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindRequest {
    pub source: Source,
    pub book: BookId,
    pub query: String,
    pub chapter: u32,
    pub offset: u32,
    pub serial: u64,
}

pub struct FindReply {
    pub result: BookSearch,
    pub current: Option<usize>,
    pub chunk: Option<usize>,
    pub contexts: Vec<MatchContext>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FindApplied {
    pub scroll_to: Option<usize>,
    pub show: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextsRequest {
    pub source: Source,
    pub book: BookId,
    pub rows: Range<usize>,
    pub matches: Vec<BookMatch>,
    pub serial: u64,
}

pub fn run_find(backend: &dyn Backend, request: &FindRequest) -> ApiResult<FindReply> {
    let result = request
        .source
        .search(backend, request.book, &request.query)?;
    let current =
        ryn_api::reading_place::first_from(&result.matches, request.chapter, request.offset);
    let chunk = current.map(|i| i / CHUNK);
    let contexts = match chunk {
        Some(chunk) => {
            let rows = chunk_rows(chunk, result.matches.len());
            request
                .source
                .contexts(backend, request.book, &result.matches[rows])?
        }
        None => Vec::new(),
    };
    Ok(FindReply {
        result,
        current,
        chunk,
        contexts,
    })
}

pub fn want_contexts(
    backend: &dyn Backend,
    request: &ContextsRequest,
) -> ApiResult<Vec<MatchContext>> {
    request
        .source
        .contexts(backend, request.book, &request.matches)
}

impl ReaderModel {
    pub fn open_find(&mut self) -> bool {
        let new = self.find.is_none();
        let find = self.find.get_or_insert_with(Find::new);
        find.list_open = !find.matches.is_empty() || (find.searching && find.list_open);
        if find.list_open {
            find.answer_moves_page = false;
        }
        new
    }

    pub fn find_from_selection(
        &mut self,
        chapter: u32,
        range: Range<u32>,
        text: &str,
    ) -> FindFromSelection {
        self.marks.selection = None;
        FindFromSelection {
            query: find_query(text),
            at: (chapter, range.start),
        }
    }

    pub fn start_find(&mut self, at: Option<(u32, u32)>, list: bool) {
        let mut find = Find::new();
        find.at = at;
        find.list_open = list;
        find.answer_moves_page = !list;
        self.find = Some(find);
    }

    pub fn find_done(&self, query: &str) -> bool {
        self.find
            .as_ref()
            .is_some_and(|f| !f.searching && f.query == query)
    }

    pub fn close_find(&mut self) {
        self.find = None;
        self.finds_asked.end_all();
    }

    pub fn escape_find(&mut self) -> bool {
        match &mut self.find {
            Some(find) if find.shows_list() => {
                find.list_open = false;
                true
            }
            Some(_) => {
                self.close_find();
                true
            }
            None => false,
        }
    }

    pub fn find_changed(&mut self) -> bool {
        let Some(find) = &mut self.find else {
            return false;
        };
        find.list_open = true;
        find.answer_moves_page = false;
        true
    }

    pub fn begin_find(&mut self, text: &str, here: (u32, u32)) -> FindStart {
        let serial = self.finds_asked.ask();
        let Some(find) = &mut self.find else {
            return FindStart::Closed;
        };
        if text.trim().is_empty() {
            find.clear_matches();
            return FindStart::Cleared;
        }
        find.searching = true;
        let (chapter, offset) = find.at.take().unwrap_or(here);
        FindStart::Search(FindRequest {
            source: self.doc.source.clone(),
            book: self.doc.book.book,
            query: text.to_owned(),
            chapter,
            offset,
            serial,
        })
    }

    pub fn find_failed(&mut self, serial: u64) -> bool {
        let latest = self.finds_asked.is_latest(serial);
        if let Some(find) = self.find.as_mut().filter(|_| latest) {
            find.clear_matches();
        }
        latest
    }

    pub fn apply_find(&mut self, reply: FindReply, serial: u64) -> FindApplied {
        if !self.finds_asked.is_latest(serial) {
            return FindApplied::default();
        }
        let Some(find) = &mut self.find else {
            return FindApplied::default();
        };
        find.searching = false;
        find.query = reply.result.query;
        find.matches = reply.result.matches;
        find.matches_serial = serial;
        find.forget_contexts();
        if let Some(chunk) = reply.chunk {
            find.asked.insert(chunk);
            find.contexts.extend(
                reply
                    .contexts
                    .into_iter()
                    .enumerate()
                    .map(|(k, c)| (chunk * CHUNK + k, c)),
            );
        }
        find.shown = false;
        find.current = reply.current;
        let mut applied = FindApplied {
            scroll_to: find.current,
            show: None,
        };
        if std::mem::take(&mut find.answer_moves_page)
            && let Some(i) = find.current
        {
            find.shown = true;
            let m = &find.matches[i];
            applied.show = Some((m.chapter, m.start));
        }
        applied
    }

    /// If a search still runs, its answer takes the page to its own match: the user pressed the key
    /// for the text that the field shows.
    pub fn step_match(&mut self, forward: bool) -> Option<usize> {
        let find = self.find.as_mut()?;
        let next = find.next_match(forward)?;
        find.answer_moves_page = find.searching;
        Some(next)
    }

    pub fn show_match(&mut self, index: usize) -> Option<(u32, u32)> {
        let find = self.find.as_mut()?;
        let m = find.matches.get(index)?;
        let place = (m.chapter, m.start);
        find.current = Some(index);
        find.shown = true;
        find.list_open = false;
        Some(place)
    }

    pub fn spread_holds(&self, chapter: u32, offset: u32, pages_per_spread: usize) -> bool {
        if self.scrolls() {
            return self.pages.geometry.is_some_and(|g| {
                self.column()
                    .shows_line(self.column_place(), g.view_height, chapter, offset)
            });
        }
        if self.place.spread.chapter != chapter {
            return false;
        }
        let Some(layout) = self.pages.layouts.get(&chapter) else {
            return false;
        };
        let first = self.place.spread.page;
        let last = first.saturating_add(pages_per_spread - 1);
        let (Some(start), Some(end)) = (
            layout.pages.get(first),
            layout.pages.get(last).or(layout.pages.last()),
        ) else {
            return false;
        };
        // The end of the last page of a chapter belongs to it: a book read to the end keeps that
        // place.
        let at_end = layout.complete && last + 1 >= layout.pages.len();
        start.start <= offset && (offset < end.end || at_end)
    }

    /// In the view Scroll, a jump by a few lines leaves the line of the kept place in the view, so
    /// the place ends only after another move of the column.
    pub fn settle_back(&mut self) {
        let Some(back) = self.place.back_to else {
            return;
        };
        let shows_line =
            self.scrolls() && self.place.kept_jump.is_none() && self.spread_shows(back);
        if shows_line || self.shows_place(back) {
            if self.place.kept_for == KeptFor::Look {
                self.place.held.return_to_kept();
            }
            self.place.end_back();
        }
    }

    /// If the kept place shows together with the target of its jump, the user moves on from both,
    /// also if the move takes its line out of the view.
    pub fn leave_kept_jump(&mut self) {
        if self.place.kept_jump.take().is_some()
            && self.place.target().is_none()
            && self.place.back_to.is_some_and(|at| self.spread_shows(at))
        {
            self.place.end_back();
        }
    }

    pub fn read_over_kept_place(&mut self, chapter: u32, offset: u32) {
        if !self.scrolls() {
            return;
        }
        let kept = self.place.back_to.map(Spot::text_place);
        let (Some(kept), Some(here)) = (kept, self.current_offset()) else {
            return;
        };
        let (here, to) = ((self.place.spread.chapter, here), (chapter, offset));
        let read = if to < here {
            to <= kept && kept <= here
        } else {
            kept <= to
        };
        if read
            && self
                .shown_layout_pages()
                .iter()
                .any(|(shown, page)| *shown == kept.0 && page.start <= kept.1 && kept.1 <= page.end)
        {
            self.place.end_back();
        }
    }

    pub fn voice_read_on(&mut self, new: &NewPlace) {
        let kept = self.place.back_to.map(Spot::text_place);
        let (Some(kept), Some((chapter, previous))) = (kept, &new.previous) else {
            return;
        };
        let to = (new.place.0, new.place.1.start);
        if (*chapter, previous.start) <= kept && kept <= to {
            self.place.kept_heard = true;
        }
    }

    pub fn next_spread_holds(&mut self, chapter: u32, offset: u32, measure: &dyn Measure) -> bool {
        if self.scrolls() {
            return false;
        }
        self.reach_target();
        if self.place.target().is_some() {
            return false;
        }
        let per = self.pages.pages_per_spread();
        let here = self.place.spread;
        self.lay_out(here.chapter, spread_need(here, per), None, measure);
        let Some(next) = self.next_spread().filter(|next| next.chapter == chapter) else {
            return false;
        };
        self.lay_out(chapter, spread_need(next, per), None, measure);
        self.pages.layout(chapter).is_some_and(|layout| {
            let mut pages = layout.pages.iter().skip(next.page).take(per);
            pages.any(|page| page.start <= offset && offset < page.end)
        })
    }

    /// A page of pictures, rules, or empty lines can start at the offset of the text after it: only
    /// the next offset is on the page of the text.
    pub fn voice_offset(&self, chapter: u32, spoken: Range<u32>) -> u32 {
        let Some(render) = self.pages.chapters.get(&chapter) else {
            return spoken.start + u32::from(spoken.start == 0);
        };
        let start = first_word_start(render, spoken.clone()).unwrap_or(spoken.start);
        let after_group = render
            .blocks
            .iter()
            .any(|block| is_without_text_at(block, start));
        start + u32::from(after_group)
    }

    pub fn end_heard_place(&mut self) {
        if self.place.kept_heard {
            self.place.end_back();
        }
    }

    fn shows_voice(&self) -> bool {
        self.place.target().is_none()
            && self.listen.spoken().is_some_and(|(chapter, sentence)| {
                self.shown_layout_pages().iter().any(|(shown, page)| {
                    *shown == chapter && page.start < sentence.end && sentence.start < page.end
                })
            })
    }

    pub fn want_contexts(&mut self, rows: Range<usize>) -> Vec<ContextsRequest> {
        let Some(find) = &mut self.find else {
            return Vec::new();
        };
        let n = find.matches.len();
        let mut wanted = Vec::new();
        for chunk in chunks(rows) {
            if find.asked.insert(chunk) {
                let rows = chunk_rows(chunk, n);
                wanted.push(ContextsRequest {
                    source: self.doc.source.clone(),
                    book: self.doc.book.book,
                    matches: find.matches[rows.clone()].to_vec(),
                    rows,
                    serial: find.matches_serial,
                });
            }
        }
        wanted
    }

    pub fn apply_contexts(&mut self, rows: Range<usize>, contexts: Vec<MatchContext>, serial: u64) {
        if let Some(find) = self.find.as_mut().filter(|f| f.matches_serial == serial) {
            find.failure_said = false;
            find.contexts.extend(rows.zip(contexts));
        }
    }

    pub fn contexts_failed(&mut self, rows: Range<usize>, serial: u64) -> bool {
        let Some(find) = self.find.as_mut().filter(|f| f.matches_serial == serial) else {
            return false;
        };
        find.failed.extend(chunks(rows));
        !std::mem::replace(&mut find.failure_said, true)
    }
}

/// The caller stores `save` at once: until the look ends, no later request gives this place.
#[derive(Debug, Default)]
pub struct Kept {
    pub back: Option<BackItem>,
    pub save: Option<PositionRequest>,
}

impl ReaderModel {
    /// In the view Scroll, the column moves also to a line that is in the view already.
    pub fn keep_place(&mut self, why: KeptFor, chapter: u32, offset: u32) -> Kept {
        self.keep_place_for(why, Spot::text(chapter, offset))
    }

    pub fn keep_place_for(&mut self, why: KeptFor, to: Spot) -> Kept {
        let keeps_first = self.place.keeps_first(why);
        if why == KeptFor::Look && !keeps_first {
            self.finish_turn();
        }
        self.place.kept_jump = Some(to);
        self.place.looks_at_shown = false;
        if keeps_first {
            return Kept::default();
        }
        let here = self.place.kept_place(why, || {
            let chapter = self.place.spread.chapter;
            self.place_to_show().or_else(|| {
                let end = self.end_of_chapter_without_layout()?;
                Some(Spot::text(chapter, end))
            })
        });
        let save = match why {
            KeptFor::Look => self.save_before_look(here),
            KeptFor::Jump => None,
        };
        self.reach_target();
        if self.shows_place(to) {
            self.place.looks_at_shown = why == KeptFor::Look;
            return Kept { back: None, save };
        }
        self.place.kept_heard = self.shows_voice();
        let read = self.reading_position().or_else(|| {
            // While its chapter loads, a look keeps the place of the move before it.
            let at = here?;
            let last = self.doc.chapter_length(at.chapter).saturating_sub(1);
            let offset = at.offset.min(last);
            Some(ReadPlace {
                at: Spot { offset, ..at },
                end: false,
            })
        });
        self.place.held.keep_for_back(read);
        self.place.back_to = here;
        self.place.kept_for = why;
        Kept {
            back: self.back_item(),
            save,
        }
    }

    pub fn go_back(&mut self) -> Option<u32> {
        let back = self.place.back_to.take()?;
        self.place.kept_jump = None;
        self.jump(back, self.place.held.kept());
        Some(back.chapter)
    }

    /// In the view Scroll, `shows_place` is not enough: a picture has the offset of the text after it.
    pub fn stays_at(&self, chapter: u32, offset: u32) -> bool {
        let Some(geometry) = self.pages.geometry.filter(|g| g.scroll) else {
            return self.shows_place(Spot::text(chapter, offset));
        };
        let column = self.column();
        let to = column.place_of(chapter, offset);
        let to = to.map(|place| column.filled(place, geometry.view_height));
        to == Some(self.column_place())
    }

    pub(super) fn shows_place(&self, at: Spot) -> bool {
        if self.scrolls() {
            return self.column_stays(at);
        }
        self.place.target().is_none() && self.spread_shows(at)
    }

    /// The offsets of a spread that starts in a group of blocks do not tell which part of the group
    /// shows.
    fn spread_shows(&self, at: Spot) -> bool {
        if let Some(geometry) = self.pages.geometry.filter(|_| self.scrolls()) {
            let place = self.column_place();
            return self.column().shows_spot(place, geometry.view_height, at);
        }
        let SpreadRef { chapter, page } = self.place.spread;
        let layout = self.pages.layouts.get(&chapter);
        let mark = layout.and_then(|layout| opening(layout.pages.get(page)?));
        match layout {
            Some(layout) if at.block > 0 || mark.is_some() => {
                chapter == at.chapter
                    && layout.reaches_spot(at)
                    && self.pages.spread_start(layout.page_of(at)) == page
            }
            _ => self.spread_holds(at.chapter, at.offset, self.pages.pages_per_spread()),
        }
    }

    /// Without a place to keep, the match would become the stored position.
    fn end_of_chapter_without_layout(&self) -> Option<u32> {
        let SpreadRef { chapter, page } = self.place.spread;
        (page == usize::MAX).then(|| self.doc.chapter_length(chapter))
    }

    fn save_before_look(&mut self, here: Option<Spot>) -> Option<PositionRequest> {
        self.reach_target();
        let end = (
            self.place.spread.chapter,
            self.doc.chapter_length(self.place.spread.chapter),
        );
        let waits_at_end = match self.place.target() {
            Some(target) => (end.0, target) == end,
            // Without `Moved`, a book that just opened would store its start. Below the top of a
            // page in the view Scroll, `here` is not the line that showed.
            None => {
                self.place.scroll_y == 0.0
                    && self.place.held.arrival() == Arrival::Moved
                    && self.current_offset().is_none()
            }
        };
        if !waits_at_end {
            return self.save_kept_place();
        }
        // The end of a chapter is no place in it for `awaited_place`.
        let last = here.map(|at| at.offset.min(end.1.saturating_sub(1)));
        let target = self.place.target_spot();
        self.place.held.wait_for(last);
        let save = self.save_kept_place();
        self.place.held.wait_for(None);
        if let Some(target) = target {
            self.place.held.wait_again(target);
        }
        save
    }

    fn save_kept_place(&mut self) -> Option<PositionRequest> {
        self.place.kept_for_add = None;
        if self.doc.source.library().is_none() {
            self.reach_target();
            self.place.kept_for_add = self.spread_position();
            return None;
        }
        self.save_position_request()
    }
}

impl ReaderPlace {
    /// A search or a link after a jump keeps a new place: the stored position went with the page of
    /// the jump, and a search never moves it.
    fn keeps_first(&self, why: KeptFor) -> bool {
        self.back_to.is_some() && (self.kept_for == KeptFor::Look || why == KeptFor::Jump)
    }

    fn kept_place(&self, why: KeptFor, place_shown: impl FnOnce() -> Option<Spot>) -> Option<Spot> {
        if self.keeps_first(why) {
            return self.back_to;
        }
        let chapter = self.spread.chapter;
        self.target_spot()
            .or_else(place_shown)
            .or((self.spread.page == 0).then_some(Spot::text(chapter, 0)))
    }

    /// Without `settled_page`, the next frame makes the current page the reading position.
    pub fn end_back(&mut self) {
        self.back_to = None;
        self.kept_heard = false;
        self.settled_page = None;
    }

    pub fn stay_here(&mut self) -> bool {
        if self.back_to.is_none() {
            return false;
        }
        self.end_back();
        true
    }
}

impl ReaderModel {
    pub fn place_text(&self, counts: &[Option<usize>], at: Spot, percent: f32) -> String {
        match self.page_of_spot(counts, at) {
            Some(page) => text!("reader-find-place-page", page = page),
            None => ryn_text::percent(percent.floor() as u32),
        }
    }
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "find_keys_tests.rs"]
mod keys_tests;

#[cfg(test)]
#[path = "find_said_again_tests.rs"]
mod said_again_tests;
