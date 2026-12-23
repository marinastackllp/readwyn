//! The state and the actions of find in the book (`ReaderFind.dc.html`).

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use ryn_api::reading_place::find_query;
use ryn_api::{ApiResult, Backend, BookId, BookMatch, BookSearch, MatchContext};

use ryn_text::text;

use super::footer::BackItem;
use super::model::{KeptFor, ReaderModel, ReaderPlace};
use super::source::Source;
use crate::listen::reader::NewPlace;

/// The rows of the result list whose context the find bar asks for at once. The first
/// answer of a search brings the chunk of the first match to show ([`run_find`]), so the
/// list shows its rows in the first frame. When the list scrolls to rows without their
/// context, the find bar asks for their chunks ([`ReaderModel::want_contexts`]). A row
/// without its context keeps its place and shows nothing until the context comes.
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

/// The find that Find of the selection starts: the query, and the place of the text, whose
/// match shows first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindFromSelection {
    pub query: String,
    pub at: (u32, u32),
}

#[derive(Default)]
pub struct Find {
    /// The query of `matches`.
    pub query: String,
    /// The matches in reading order.
    pub matches: Vec<BookMatch>,
    /// The context of the rows of the list that the backend gave, by row.
    pub contexts: HashMap<usize, MatchContext>,
    /// The chunks of rows whose context the find bar asked for.
    pub asked: HashSet<usize>,
    pub current: Option<usize>,
    /// True once the page shows the current match: Return then goes to the next one.
    pub shown: bool,
    pub list_open: bool,
    pub searching: bool,
    /// The match to show when the answer comes: a chapter and an offset.
    pub at: Option<(u32, u32)>,
    /// The result that the live status said last, and its words ([`Find::update_status`]).
    pub said: Option<(SaidResult, String)>,
    /// The number of the words of the live status: it grows with each result that the
    /// status says, and when a key says the result again ([`Find::say_again`]). The front
    /// end gives it to the key of the status node, so that each of them is a new node, and
    /// the screen reader says it also with the same words ("No matches" for a new query).
    pub said_serial: u64,
    /// The key of the next match as the front end names it ("Ctrl+G"). A current match that
    /// the page does not show yet says it, with Return ([`Find::spoken_position`]). Empty:
    /// the status names no key.
    pub next_key: String,
}

/// What a result of the find bar names for a screen reader: the count of the matches, the
/// current match (a chapter and an offset), whether the status has its text around it, and
/// the query of a result without a current match. A new query that also has no match is a
/// new result: otherwise a reader who types a second query hears nothing and does not know
/// that it has no match either.
pub type SaidResult = (usize, Option<(u32, u32)>, bool, Option<String>);

impl Find {
    pub fn new() -> Find {
        Find::default()
    }

    /// "62 of 284", "284 matches", or "No matches".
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

    /// What a screen reader hears of the search after each change: the current match with
    /// the text around it ("Match 2 of 41: …the keeper wound the lamp…"), else the count of
    /// the field ("No matches", "41 matches"). `None` without a query, and while the first
    /// answer of a query has not come: "No matches" would be wrong then. The find bar gives
    /// it as a live status, so that a search, Return, and ⌘G say their result
    /// (`docs/ui/accessibility.md`).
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
        // A match that the page does not show yet says the keys: Return shows it, and
        // Return again or the key of the next match goes on. Otherwise the reader hears the
        // first match and no way to the next one.
        let keys = !self.shown && !self.next_key.is_empty();
        let next = self.next_key.as_str();
        Some(match self.contexts.get(&i) {
            Some(c) => {
                let context = format!("{}{}{}", c.before, c.text, c.after)
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                // A text that ends a sentence gets no second full stop before the keys ("…a
                // winter night.. Return shows it").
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

    /// The current match for a screen reader without its text: "Match 2 of 41". `None`
    /// without a current match.
    pub fn spoken_current(&self) -> Option<String> {
        let n = self.matches.len();
        let i = self.current.filter(|i| *i < n)?;
        Some(text!(
            "reader-find-spoken-position",
            current = crate::state::grouped(i as u64 + 1),
            count = crate::state::grouped(n as u64)
        ))
    }

    /// Takes the words of the live status for the state now ([`Self::spoken_position`]).
    /// The words stay while `hold` (the user types: the status says the result once the
    /// typing pauses), and for a result that names the same match with the same count: the
    /// text around the match grows by a word with each letter of the query, and the same
    /// match would be heard two or three times.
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

    /// Return, ⌘G, or ⇧⌘G without a match to go to: the live status says its result again,
    /// so that ⌘G after "No matches" is not silent. False if the status says nothing.
    pub fn say_again(&mut self) -> bool {
        if self.said.is_none() {
            return false;
        }
        self.said_serial += 1;
        true
    }

    /// The words of the live status ([`Self::update_status`]).
    pub fn status_words(&self) -> Option<&str> {
        self.said.as_ref().map(|(_, words)| words.as_str())
    }

    /// The head of the result list: "1 match · in any case, also inside words", or
    /// "284 matches · …".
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

    /// True if page `index` of a spread of `chapter` draws dimmed: the result list is
    /// open, and the current match is on another page of the spread (`pages`: the range
    /// of the offsets of each page). So the eye finds the page of the match
    /// (`ReaderFind.dc.html`, the `.prose` at 55 %).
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

    /// The match that Return, ⌘G, and "Next match" show (`forward`), or ⇧⌘G and "Previous
    /// match". The first step shows the current match; the next ones move. After the last
    /// match comes the first.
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

/// True if `text` ends a sentence: with `.`, `!`, `?`, or `…`, the full stops of Chinese
/// and Japanese (`。`, `．`), and the full-width `！` and `？`, also before closing quotes and
/// brackets. A message that puts its own full stop after `text` has a variant "-ended"
/// without it, for such a text: the one home of that choice.
pub(crate) fn ends_sentence(text: &str) -> bool {
    text.trim_end()
        .trim_end_matches(['”', '’', '"', '\'', ')', ']', '»', '」', '』', '）'])
        .ends_with(['.', '!', '?', '…', '。', '．', '！', '？'])
}

/// The result of the start of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindStart {
    /// The find bar is closed: nothing changes on the screen.
    Closed,
    /// The field is empty: the matches went, and no search runs.
    Cleared,
    /// The front end runs [`run_find`] with this request.
    Search(FindRequest),
}

/// What a search needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindRequest {
    pub source: Source,
    pub book: BookId,
    pub query: String,
    /// The place to search from: the current match is the first match at or after it.
    pub chapter: u32,
    pub offset: u32,
    /// The number of this search. An older answer is dropped.
    pub serial: u64,
}

/// The answer of a search.
pub struct FindReply {
    pub result: BookSearch,
    pub current: Option<usize>,
    /// The chunk of the current match. Its context is in `contexts`.
    pub chunk: Option<usize>,
    pub contexts: Vec<MatchContext>,
}

/// What the front end does after [`ReaderModel::apply_find`], in the order of the fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FindApplied {
    /// The row of the result list to scroll to the middle.
    pub scroll_to: Option<usize>,
    /// The front end keeps the reading place, and goes to this chapter and offset.
    pub show: Option<(u32, u32)>,
}

/// What one chunk of rows of the result list needs for its context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextsRequest {
    pub source: Source,
    pub book: BookId,
    pub rows: Range<usize>,
    pub matches: Vec<BookMatch>,
    /// The number of the search of these rows. An older answer is dropped.
    pub serial: u64,
}

/// Searches the book. The context of the chunk of the first match to show comes with the
/// answer, so the list shows its rows at once.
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

/// Reads the context of one chunk of rows of the result list.
pub fn want_contexts(
    backend: &dyn Backend,
    request: &ContextsRequest,
) -> ApiResult<Vec<MatchContext>> {
    request
        .source
        .contexts(backend, request.book, &request.matches)
}

// These methods span the find bar, the book, and the place in the book.
impl ReaderModel {
    /// Opens the find bar. An open bar keeps its query. True if the bar is new: the front
    /// end then starts a new result list at the top.
    pub fn open_find(&mut self) -> bool {
        let new = self.find.is_none();
        let find = self.find.get_or_insert_with(Find::new);
        find.list_open = !find.matches.is_empty();
        new
    }

    /// Find on the text that Copy and Find act on: `text` of `range` in the chapter of the
    /// selection. The selection ends.
    pub fn find_from_selection(&mut self, range: Range<u32>, text: &str) -> FindFromSelection {
        self.marks.selection = None;
        FindFromSelection {
            query: find_query(text),
            at: (self.place.text_chapter(), range.start),
        }
    }

    /// Opens a new find bar. `at` (a chapter and an offset) names the match to show first.
    /// With `list`, the result list opens.
    pub fn start_find(&mut self, at: Option<(u32, u32)>, list: bool) {
        let mut find = Find::new();
        find.at = at;
        find.list_open = list;
        self.find = Some(find);
    }

    pub fn find_done(&self, query: &str) -> bool {
        self.find
            .as_ref()
            .is_some_and(|f| !f.searching && f.query == query)
    }

    /// Closes the find bar and removes the marks. An answer that is on its way is dropped.
    pub fn close_find(&mut self) {
        self.find = None;
        self.finds_asked.end_all();
    }

    /// Escape: the result list closes first, then the bar. False if the bar is closed.
    pub fn escape_find(&mut self) -> bool {
        match &mut self.find {
            Some(find) if find.list_open => {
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

    /// The query changed: the result list opens. False if the bar is closed: no search
    /// runs.
    pub fn find_changed(&mut self) -> bool {
        let Some(find) = &mut self.find else {
            return false;
        };
        find.list_open = true;
        true
    }

    /// Starts a search for `text` from `here` (a chapter and an offset), or from the place
    /// that the bar waits to show. An answer for an older query is dropped. A query of
    /// spaces only is an empty query: it clears the matches and runs no search.
    pub fn begin_find(&mut self, text: &str, here: (u32, u32)) -> FindStart {
        let serial = self.finds_asked.ask();
        let Some(find) = &mut self.find else {
            return FindStart::Closed;
        };
        if text.trim().is_empty() {
            find.query = String::new();
            find.matches.clear();
            find.contexts.clear();
            find.asked.clear();
            find.current = None;
            find.searching = false;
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

    /// Takes the answer of the search number `serial`. An answer for an older query, or
    /// for a bar that closed, changes nothing.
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
        find.contexts.clear();
        find.asked.clear();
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
        if !find.list_open
            && let Some(i) = find.current
        {
            // Opened at a match without the list: the page shows it.
            find.shown = true;
            let m = &find.matches[i];
            applied.show = Some((m.chapter, m.start));
        }
        applied
    }

    /// Makes match `index` the current match, and closes the result list. Gives the
    /// chapter and the offset to show, or `None` if the bar has no such match.
    pub fn show_match(&mut self, index: usize) -> Option<(u32, u32)> {
        let find = self.find.as_mut()?;
        let m = find.matches.get(index)?;
        let place = (m.chapter, m.start);
        find.current = Some(index);
        find.shown = true;
        find.list_open = false;
        Some(place)
    }

    /// True if the spread holds `offset` of `chapter`. In the view Scroll, the line of the
    /// offset must be in the view: a page there is a measure of the text, and most of a page
    /// can be under the view.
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
        let last = first + pages_per_spread - 1;
        let (Some(start), Some(end)) = (
            layout.pages.get(first),
            layout.pages.get(last).or(layout.pages.last()),
        ) else {
            return false;
        };
        // The end of the last page of a chapter belongs to it: a book read to the end
        // keeps that place.
        let at_end = last + 1 >= layout.pages.len();
        start.start <= offset && (offset < end.end || at_end)
    }

    /// Ends the kept place once the current spread shows it: the user read back to it. In the
    /// view Scroll, a jump by a few lines leaves the line of the place in the view, so the
    /// place ends there only after another move of the column (a scroll, the voice, a screen
    /// reader, "Go to page"), or if the column is back at it.
    pub fn settle_back(&mut self) {
        if self.place.back_to.is_some_and(|(chapter, offset)| {
            let shows = self.spread_holds(chapter, offset, self.pages.pages_per_spread());
            if self.scrolls() {
                (shows && self.place.kept_jump.is_none()) || self.column_stays(chapter, offset)
            } else {
                shows
            }
        }) {
            self.place.end_back();
        }
    }

    /// A move of the page that keeps no place leaves the target of the jump that did. If the
    /// line of the kept place shows with that target, the user moves on from both: the kept
    /// place ends, also if the move takes its line out of the view.
    pub fn leave_kept_jump(&mut self) {
        if self.place.kept_jump.take().is_some()
            && self.place.target.is_none()
            && self.place.back_to.is_some_and(|(chapter, offset)| {
                self.spread_holds(chapter, offset, self.pages.pages_per_spread())
            })
        {
            self.place.end_back();
        }
    }

    /// The voice or a screen reader reads on to `offset` of `chapter`, before the page goes
    /// there. In the view Scroll, both read each page that shows in part to its end, also the
    /// lines under the view. A kept place on a page that shows is read over and ends if it is
    /// before the target. If the target is above the column, the place must be between them.
    pub fn read_over_kept_place(&mut self, chapter: u32, offset: u32) {
        if !self.scrolls() {
            return;
        }
        let (Some(kept), Some(here)) = (self.place.back_to, self.current_offset()) else {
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

    /// The voice read on to a new place, also while the page shows another place. If it read
    /// over the kept place, that place is heard ([`Self::end_heard_place`]).
    pub fn voice_read_on(&mut self, new: &NewPlace) {
        let (Some(kept), Some((chapter, previous))) = (self.place.back_to, &new.previous) else {
            return;
        };
        let to = (new.place.0, new.place.1.start);
        if (*chapter, previous.start) <= kept && kept <= to {
            self.place.kept_heard = true;
        }
    }

    /// The page goes on with the voice: a kept place that the voice read ends, also if its
    /// page does not show. The user listened on from it.
    pub fn end_heard_place(&mut self) {
        if self.place.kept_heard {
            self.place.end_back();
        }
    }

    /// True if a page that shows holds a part of the sentence that the voice reads.
    fn shows_voice(&self) -> bool {
        self.place.target.is_none()
            && self.listen.spoken().is_some_and(|(chapter, sentence)| {
                self.shown_layout_pages().iter().any(|(shown, page)| {
                    *shown == chapter && page.start < sentence.end && sentence.start < page.end
                })
            })
    }

    /// Marks the chunks of `rows` as asked for, and gives a request for each chunk that was
    /// not asked for before.
    pub fn want_contexts(&mut self, rows: Range<usize>) -> Vec<ContextsRequest> {
        let serial = self.finds_asked.last();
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
                    serial,
                });
            }
        }
        wanted
    }

    /// Takes the context of `rows`. An answer of an older search changes nothing.
    pub fn apply_contexts(&mut self, rows: Range<usize>, contexts: Vec<MatchContext>, serial: u64) {
        if !self.finds_asked.is_latest(serial) {
            return;
        }
        if let Some(find) = &mut self.find {
            find.contexts.extend(rows.zip(contexts));
        }
    }
}

impl ReaderModel {
    /// Keeps the place the user is reading before a move of the page to `offset` of
    /// `chapter`, and gives the place if it is newly kept. A target on the spread that shows
    /// moves no page: no place is kept. The column of the view Scroll moves also to a line in
    /// the view: there, only a target that leaves the column where it is keeps no place.
    pub fn keep_place(&mut self, why: KeptFor, chapter: u32, offset: u32) -> Option<BackItem> {
        self.place.kept_jump = Some((chapter, offset));
        if self.place.keeps_first(why) {
            return None;
        }
        let stays = if self.scrolls() {
            self.column_stays(chapter, offset)
        } else {
            self.spread_holds(chapter, offset, self.pages.pages_per_spread())
        };
        if stays {
            return None;
        }
        self.place.kept_heard = self.shows_voice();
        self.place.back_to = self.place.kept_place(why, || self.current_offset());
        self.place.kept_for = why;
        self.back_item()
    }
}

impl ReaderPlace {
    /// True if a place is kept already and stays: later moves keep the first place. Only a
    /// search or a link after a jump keeps a new place: the stored position went with the
    /// page of the jump, and a search never moves it.
    fn keeps_first(&self, why: KeptFor) -> bool {
        self.back_to.is_some() && (self.kept_for == KeptFor::Look || why == KeptFor::Jump)
    }

    /// The value of `back_to` before a move of the page. `current_offset` gives the offset
    /// of the current spread. It is asked for only if no kept place stays and no target is
    /// on its way.
    fn kept_place(
        &self,
        why: KeptFor,
        current_offset: impl FnOnce() -> Option<u32>,
    ) -> Option<(u32, u32)> {
        if self.keeps_first(why) {
            return self.back_to;
        }
        // A page that is still on its way (just opened, or after a jump) is at its target;
        // the first spread of a chapter that is not laid out yet starts at 0.
        let offset = self
            .target
            .or_else(current_offset)
            .or((self.spread.page == 0).then_some(0));
        offset.map(|offset| (self.spread.chapter, offset))
    }

    /// Ends the kept place: the current page becomes the reading position at the next
    /// frame.
    pub fn end_back(&mut self) {
        self.back_to = None;
        self.kept_heard = false;
        self.settled_page = None;
    }

    /// "Stay here": the page stays. False if no place is kept.
    pub fn stay_here(&mut self) -> bool {
        if self.back_to.is_none() {
            return false;
        }
        self.end_back();
        true
    }
}

impl ReaderModel {
    /// The place of `offset` in `chapter`, as a row of the result list and "Back to" name
    /// it: its page in the book (`ReaderModel::page_of`: exact if the chapter is laid out
    /// or counted, else estimated from the page counts `counts`, as a row of Contents),
    /// else `percent` while no page count reaches it (`ReaderFind.dc.html`).
    pub fn place_text(
        &self,
        counts: &[Option<usize>],
        chapter: u32,
        offset: u32,
        percent: f32,
    ) -> String {
        match self.page_of(counts, chapter, offset) {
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
