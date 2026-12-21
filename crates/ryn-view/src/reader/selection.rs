//! The text that the selection popover and the right-click menu act on: the text of a
//! canonical range of a chapter, its quote in a menu item, and the items of the menu.

use std::ops::Range;
use std::sync::Arc;

use ryn_api::HighlightColor;

use super::layout::{Page, without_end_marks, word_range};
use super::model::ReaderModel;

/// The Find item quotes at most this many characters of the text (`ReaderMenu`).
pub const QUOTE_LENGTH: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuTarget {
    /// The selection: a canonical range of the current chapter.
    Selection(Range<u32>),
    Highlight {
        id: String,
        range: Range<u32>,
        has_note: bool,
    },
}

impl MenuTarget {
    /// The canonical range that Copy and Find take.
    pub fn range(&self) -> Range<u32> {
        match self {
            MenuTarget::Selection(range) | MenuTarget::Highlight { range, .. } => range.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItem {
    /// "Look up" with reading `n` of the word under the pointer.
    LookUp(usize),
    Highlight,
    AddNote,
    EditNote,
    Copy,
    Find,
    DeleteHighlight,
}

/// What an item of the right-click menu does to its target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    /// Opens reading `n` of the word under the pointer in the lookup popover.
    LookUp(usize),
    Copy,
    Find,
    /// The menu closes, and the selection `range` becomes a highlight in the current
    /// colour, with the note editor if `edit`.
    Highlight {
        range: Range<u32>,
        edit: bool,
    },
    /// Opens the popover of the highlight, with its note editor.
    EditNote(String),
    DeleteHighlight(String),
}

/// The action of `item` on `target`. `None` if the item does not act on that target.
pub fn menu_action(item: MenuItem, target: MenuTarget) -> Option<MenuAction> {
    Some(match (item, target) {
        (MenuItem::LookUp(index), _) => MenuAction::LookUp(index),
        (MenuItem::Copy, _) => MenuAction::Copy,
        (MenuItem::Find, _) => MenuAction::Find,
        (MenuItem::Highlight | MenuItem::AddNote, MenuTarget::Selection(range)) => {
            MenuAction::Highlight {
                range,
                edit: item == MenuItem::AddNote,
            }
        }
        (MenuItem::AddNote | MenuItem::EditNote, MenuTarget::Highlight { id, .. }) => {
            MenuAction::EditNote(id)
        }
        (MenuItem::DeleteHighlight, MenuTarget::Highlight { id, .. }) => {
            MenuAction::DeleteHighlight(id)
        }
        _ => return None,
    })
}

/// The lines of the right-click menu of `target`, with `readings` readings of the word
/// under the pointer. `None` is a hairline. On a selection, "Highlight" shows a dot of the
/// current colour.
pub fn menu_items(target: &MenuTarget, readings: usize) -> Vec<Option<MenuItem>> {
    let mut items: Vec<Option<MenuItem>> =
        (0..readings).map(|i| Some(MenuItem::LookUp(i))).collect();
    if readings > 0 {
        items.push(None);
    }
    match target {
        MenuTarget::Selection(_) => items.extend([
            Some(MenuItem::Highlight),
            Some(MenuItem::AddNote),
            None,
            Some(MenuItem::Copy),
            Some(MenuItem::Find),
        ]),
        MenuTarget::Highlight { has_note, .. } => items.extend([
            Some(if *has_note {
                MenuItem::EditNote
            } else {
                MenuItem::AddNote
            }),
            Some(MenuItem::Copy),
            Some(MenuItem::Find),
            None,
            Some(MenuItem::DeleteHighlight),
        ]),
    }
    items
}

/// The lines of a right-click menu in private reading: no item that makes, changes, or
/// deletes a highlight or a note. A hairline that no longer separates two items goes.
pub fn without_changes(items: Vec<Option<MenuItem>>) -> Vec<Option<MenuItem>> {
    let kept: Vec<Option<MenuItem>> = items
        .into_iter()
        .filter(|item| {
            !matches!(
                item,
                Some(
                    MenuItem::Highlight
                        | MenuItem::AddNote
                        | MenuItem::EditNote
                        | MenuItem::DeleteHighlight
                )
            )
        })
        .collect();
    let mut out: Vec<Option<MenuItem>> = Vec::new();
    for item in kept {
        if item.is_none() && out.last().is_none_or(Option::is_none) {
            continue;
        }
        out.push(item);
    }
    while out.last().is_some_and(Option::is_none) {
        out.pop();
    }
    out
}

/// The lines of the right-click menu of `target`, with `readings` readings of the word under
/// the pointer. In private reading (`private`), the menu has no item that changes a
/// highlight or a note.
pub fn shown_menu_items(
    target: &MenuTarget,
    readings: usize,
    private: bool,
) -> Vec<Option<MenuItem>> {
    let items = menu_items(target, readings);
    if private {
        without_changes(items)
    } else {
        items
    }
}

/// The range of the term that the page marks while the menu of `target` shows: on a
/// highlight, the word under the pointer, which is the last of `ranges` (the last
/// reading). A selection needs no mark: its fill shows what the menu acts on.
pub fn marked_range(target: &MenuTarget, ranges: &[Range<u32>]) -> Option<Range<u32>> {
    match target {
        MenuTarget::Selection(_) => None,
        MenuTarget::Highlight { .. } => ranges.last().cloned(),
    }
}

/// The text quoted in a menu item: on one line, cut after `max` characters at the last
/// word boundary, with "…". A single long word is cut inside.
pub fn quote(text: &str, max: usize) -> String {
    let text = ryn_api::reading_place::find_query(text);
    if text.chars().count() <= max {
        return text;
    }
    let cut: String = text.chars().take(max).collect();
    // The next character tells if the cut ends a word.
    let whole = text.chars().nth(max).is_some_and(char::is_whitespace);
    let kept = if whole {
        cut.as_str()
    } else {
        match cut.rfind(' ') {
            Some(space) => &cut[..space],
            None => cut.as_str(),
        }
    };
    let kept =
        kept.trim_end_matches(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == ':');
    format!("{kept}…")
}

impl ReaderModel {
    /// `range` of `chapter` widened to whole words of the pages that show, as a selection
    /// takes them.
    pub fn whole_words(&self, chapter: u32, range: Range<u32>) -> Range<u32> {
        match self.word_pages(chapter, &range) {
            Some(pages) => word_range(&pages, range),
            None => range,
        }
    }

    /// `range` of `chapter` widened to whole words, without the punctuation at the ends:
    /// the word of a right-click is "partickler", not "partickler,". A range of punctuation
    /// only stays whole.
    pub fn bare_word(&self, chapter: u32, range: Range<u32>) -> Range<u32> {
        match self.word_pages(chapter, &range) {
            Some(pages) => without_end_marks(&pages, word_range(&pages, range)),
            None => range,
        }
    }

    /// The pages that widen `range` of `chapter` to whole words. `None` if the chapter is
    /// not laid out.
    fn word_pages(&self, chapter: u32, range: &Range<u32>) -> Option<Vec<&Page>> {
        let layout = self.pages.layouts.get(&chapter)?;
        // The column can have moved the press out of the view: the pages at each end of
        // the range decide, with the page next to each end for a word across two pages.
        if self.scrolls() {
            let ends =
                [range.start, range.end.saturating_sub(1)].map(|o| layout.page_for_offset(o));
            return Some(
                layout
                    .pages
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| ends.iter().any(|end| end.abs_diff(*index) <= 1))
                    .map(|(_, page)| page.as_ref())
                    .collect(),
            );
        }
        Some(
            self.shown_layout_pages()
                .into_iter()
                .filter(|(shown, _)| *shown == chapter)
                .map(|(_, page)| page)
                .collect(),
        )
    }

    /// The laid-out pages that show, with their chapters: the pages of the column in the
    /// view Scroll, else the pages of the spread.
    pub fn shown_layout_pages(&self) -> Vec<(u32, &Page)> {
        let Some(geometry) = self.pages.geometry else {
            return Vec::new();
        };
        let layouts = &self.pages.layouts;
        let page = |chapter: u32, index: usize| {
            let page = layouts.get(&chapter)?.pages.get(index)?;
            Some((chapter, &**page))
        };
        if geometry.scroll {
            return self
                .column()
                .shown(self.column_place(), geometry.view_height, 0.0)
                .into_iter()
                .filter_map(|strip| page(strip.chapter, strip.page))
                .collect();
        }
        let chapter = self.place.spread.chapter;
        self.spread_layout_pages()
            .into_iter()
            .map(|(_, page)| (chapter, &**page))
            .collect()
    }

    /// The laid-out pages of the spread, with their index in the spread. "The last spread"
    /// of a chapter that is not resolved yet has none.
    pub fn spread_layout_pages(&self) -> Vec<(usize, &Arc<Page>)> {
        let Some(geometry) = self.pages.geometry else {
            return Vec::new();
        };
        let Some(layout) = self.pages.layouts.get(&self.place.spread.chapter) else {
            return Vec::new();
        };
        (0..geometry.pages)
            .filter_map(|index| {
                let number = self.place.spread.page.checked_add(index)?;
                Some((index, layout.pages.get(number)?))
            })
            .collect()
    }

    /// Selects the drag from the press at `from` to `to` in `chapter`, in whole words. The
    /// pressed word is part of the selection: `character` is the character under the
    /// press, if the press is on a word. An empty range selects nothing.
    pub fn select_drag(&mut self, chapter: u32, character: Option<u32>, from: u32, to: u32) {
        let (first, last) = match character {
            Some(c) => (c, c + 1),
            None => (from, from),
        };
        let range = self.whole_words(chapter, first.min(to)..last.max(to));
        self.marks.selection = (!range.is_empty()).then_some(range);
    }

    /// A drag in the view Scroll stays in the chapter of its press: `offset` of `chapter`,
    /// or the end of that chapter next to it.
    pub fn in_text_chapter(&self, chapter: u32, offset: u32) -> u32 {
        let text_chapter = self.place.text_chapter();
        match chapter.cmp(&text_chapter) {
            std::cmp::Ordering::Equal => offset,
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Greater => self.doc.chapter_length(text_chapter),
        }
    }

    /// True when the column of the view Scroll cannot move `dy` in a view `height` high
    /// and stay in the chapter of the press.
    pub fn drag_at_chapter_edge(&self, dy: f32, height: f32) -> bool {
        let chapter = self.place.text_chapter();
        self.column()
            .within_chapter(self.column_place(), chapter, dy, height)
            == 0.0
    }

    /// The offset that a drag in the view Scroll reaches with the pointer at `y`, above the
    /// view (`top`, `height` high) or under it, if the chapter of the press has no more
    /// column on that side: its start or its end.
    pub fn scroll_drag_end(&self, y: f32, top: f32, height: f32) -> Option<u32> {
        if y < top && self.drag_at_chapter_edge(-1.0, height) {
            return Some(0);
        }
        if y >= top + height && self.drag_at_chapter_edge(1.0, height) {
            return Some(self.doc.chapter_length(self.place.text_chapter()));
        }
        None
    }
}

pub fn look_up_label(text: &str) -> String {
    ryn_text::text!("reader-look-up-label", text = text)
}

pub fn find_label(text: &str) -> String {
    ryn_text::text!("reader-find-label", text = quote(text, QUOTE_LENGTH))
}

/// The longest quote of the name of the menu of text.
const MENU_QUOTE_LENGTH: usize = 60;
/// The longest quote of each end of a longer text in the name of the menu.
const MENU_END_LENGTH: usize = 30;
/// The longest quote of the note of a highlight in the name of the menu.
const MENU_NOTE_LENGTH: usize = 120;

/// The name of the right-click menu of `target` for a screen reader: what its items act on,
/// the selection or the highlight in its colour `colour`, with its words `text`
/// ("Selection: “It is a truth universally acknowledged”"). A longer text says its first
/// and its last words ("Selection from “I went to the woods…” to “…had not lived.”"). The
/// first item names only the word that it looks up, so the name of the menu says the whole
/// selection, where a long selection ends, and the colour of a highlight. The menu of a
/// highlight then says its note `note`, cut after about 120 characters, or that it has
/// none. "No note" goes before the words ("Yellow highlight, no note: “…”"): at the end of
/// the name, Orca says "no note menu", which sounds like a missing menu.
pub fn spoken_menu(
    target: &MenuTarget,
    text: &str,
    colour: Option<HighlightColor>,
    note: Option<&str>,
) -> String {
    if !matches!(target, MenuTarget::Highlight { .. }) {
        return spoken_menu_text(target, text, colour, false);
    }
    match note
        .map(|n| quote(n, MENU_NOTE_LENGTH))
        .filter(|n| !n.is_empty())
    {
        Some(note) => {
            let menu = spoken_menu_text(target, text, colour, false);
            ryn_text::text!(
                "reader-menu-spoken-note",
                menu = menu.as_str(),
                note = note.as_str()
            )
        }
        None => spoken_menu_text(target, text, colour, true),
    }
}

/// The name of the menu of `target` without the note of a highlight ([`spoken_menu`]). With
/// `no_note`, it says after the target that the highlight has no note.
fn spoken_menu_text(
    target: &MenuTarget,
    text: &str,
    colour: Option<HighlightColor>,
    no_note: bool,
) -> String {
    let what = match (target, colour) {
        (MenuTarget::Selection(_), _) => ryn_text::text!("reader-menu-target-selection").to_owned(),
        (MenuTarget::Highlight { .. }, Some(colour)) => ryn_text::text!(
            "reader-menu-target-highlight-colour",
            colour = colour.label()
        ),
        (MenuTarget::Highlight { .. }, None) => {
            ryn_text::text!("reader-menu-target-highlight").to_owned()
        }
    };
    let words = ryn_api::reading_place::find_query(text);
    if words.chars().count() <= MENU_QUOTE_LENGTH {
        return if no_note {
            ryn_text::text!(
                "reader-menu-spoken-no-note-first",
                target = what.as_str(),
                text = words.as_str()
            )
        } else {
            ryn_text::text!(
                "reader-menu-spoken",
                target = what.as_str(),
                text = words.as_str()
            )
        };
    }
    let start = quote(&words, MENU_END_LENGTH);
    let end = quote_end(&words, MENU_END_LENGTH);
    if no_note {
        ryn_text::text!(
            "reader-menu-spoken-long-no-note-first",
            target = what.as_str(),
            start = start.as_str(),
            end = end.as_str()
        )
    } else {
        ryn_text::text!(
            "reader-menu-spoken-long",
            target = what.as_str(),
            start = start.as_str(),
            end = end.as_str()
        )
    }
}

/// The end of `text` in at most `max` characters, from the start of a word, after "…".
pub fn quote_end(text: &str, max: usize) -> String {
    let text = ryn_api::reading_place::find_query(text);
    let count = text.chars().count();
    if count <= max {
        return text;
    }
    let tail: String = text.chars().skip(count - max).collect();
    // The character before the cut tells if the cut starts a word.
    let whole = text
        .chars()
        .nth(count - max - 1)
        .is_some_and(char::is_whitespace);
    let kept = if whole {
        tail.as_str()
    } else {
        match tail.find(' ') {
            Some(space) => &tail[space + 1..],
            None => tail.as_str(),
        }
    };
    format!("…{}", kept.trim_start())
}

#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "selection_panic_tests.rs"]
mod panic_tests;
