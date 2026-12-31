use std::ops::Range;
use std::sync::Arc;

use ryn_api::HighlightColor;

use super::flow::has_text;
use super::layout::{Fragment, Page, unspaced_letter, without_end_marks, word_range};
use super::model::ReaderModel;
use super::structure::ChapterTexts;

pub const QUOTE_LENGTH: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuTarget {
    Selection(Range<u32>),
    Highlight {
        id: String,
        range: Range<u32>,
        has_note: bool,
    },
}

impl MenuTarget {
    pub fn range(&self) -> Range<u32> {
        match self {
            MenuTarget::Selection(range) | MenuTarget::Highlight { range, .. } => range.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItem {
    LookUp(usize),
    Highlight,
    AddNote,
    EditNote,
    Copy,
    Find,
    DeleteHighlight,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    LookUp(usize),
    Copy,
    Find,
    Highlight { range: Range<u32>, edit: bool },
    EditNote(String),
    DeleteHighlight(String),
}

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

/// The word under the pointer is the last of `ranges`.
pub fn marked_range(target: &MenuTarget, ranges: &[Range<u32>]) -> Option<Range<u32>> {
    match target {
        MenuTarget::Selection(_) => None,
        MenuTarget::Highlight { .. } => ranges.last().cloned(),
    }
}

pub fn quote(text: &str, max: usize) -> String {
    let text = ryn_api::reading_place::find_query(text);
    if text.chars().count() <= max {
        return text;
    }
    let kept = ryn_api::reading_place::cut_at_word(&text, max)
        .trim_end_matches(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == ':');
    format!("{kept}…")
}

impl ReaderModel {
    pub fn whole_words(&self, chapter: u32, range: Range<u32>) -> Range<u32> {
        let Some(pages) = self.word_pages(chapter, &range) else {
            return range;
        };
        let words = word_range(&pages, range.clone());
        match self.texts(chapter) {
            Some(texts) => texts.words_in_text(words, &range),
            None => words,
        }
    }

    pub(super) fn texts(&self, chapter: u32) -> Option<Arc<ChapterTexts>> {
        let render = self.pages.chapters.get(&chapter)?;
        Some(self.pages.texts.of(render))
    }

    /// The word at `offset`. The spaces of an indent have one offset, before the one of the first
    /// letter, and they belong to the word after them.
    fn pressed_word(&self, chapter: u32, offset: u32) -> Range<u32> {
        let word = |at: u32| self.whole_words(chapter, at..at.saturating_add(1));
        let has_letter = |word: &Range<u32>| self.text_within(chapter, word.clone()).is_some();
        let pressed = word(offset);
        if has_letter(&pressed) {
            return pressed;
        }
        let after = word(offset.saturating_add(1));
        if has_letter(&after) { after } else { pressed }
    }

    pub fn bare_word(&self, chapter: u32, range: Range<u32>) -> Range<u32> {
        match self.word_pages(chapter, &range) {
            Some(pages) => unspaced_letter(&pages, range.start).unwrap_or_else(|| {
                without_end_marks(&pages, self.pressed_word(chapter, range.start))
            }),
            None => range,
        }
    }

    fn word_pages(&self, chapter: u32, range: &Range<u32>) -> Option<Vec<&Page>> {
        let layout = self.pages.layouts.get(&chapter)?;
        // The column can have moved the press out of the view, so the pages at the ends of the
        // range decide, with the page next to each for a word across two pages.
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

    /// Without the pictures: the voice reads none of them.
    pub fn text_in_view(&self) -> Vec<(u32, Range<u32>)> {
        if let Some(geometry) = self.pages.geometry.filter(|g| g.scroll) {
            let column = self.column();
            return column.text_lines_in_view(self.column_place(), geometry.view_height);
        }
        let pages = self.shown_layout_pages().into_iter();
        pages
            .filter(|(_, page)| has_text(page))
            .map(|(chapter, page)| (chapter, page.start..page.end))
            .collect()
    }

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

    pub fn select_drag(&mut self, chapter: u32, character: Option<u32>, from: u32, to: u32) {
        let texts = self.texts(chapter);
        // On the space between two words of two texts, only the way of the drag gives the word.
        let on_a_word = |c: &u32| {
            !texts
                .as_ref()
                .is_some_and(|texts| texts.is_in_two_texts(*c))
        };
        let pressed = character.filter(on_a_word);
        let pressed = pressed.map(|c| self.pressed_word(chapter, c));
        let (first, last) = character.map_or((from, from), |c| (c, c.saturating_add(1)));
        let dragged = first.min(to)..last.max(to);
        // First without the end space: an empty line can have the offset of a space of the word before
        // it.
        let dragged = match &texts {
            Some(texts) => texts.without_end_space(dragged),
            None => Some(dragged),
        };
        let dragged = dragged.map(|range| self.whole_words(chapter, range));
        let words = pressed
            .into_iter()
            .chain(dragged)
            .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end));
        self.marks.selection = words.and_then(|range| self.text_within(chapter, range));
    }

    /// Each drag and each selection of the keyboard goes through it: a highlight, a copy, and the
    /// voice take the selection as it is.
    pub(super) fn text_within(&self, chapter: u32, range: Range<u32>) -> Option<Range<u32>> {
        match self.texts(chapter) {
            Some(texts) => texts.text_within(range),
            None => (!range.is_empty()).then_some(range),
        }
    }

    pub fn in_text_chapter(&self, chapter: u32, offset: u32) -> u32 {
        let text_chapter = self.place.text_chapter();
        match chapter.cmp(&text_chapter) {
            std::cmp::Ordering::Equal => offset,
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Greater => self.shown_text_end(text_chapter),
        }
    }

    fn shown_text_end(&self, chapter: u32) -> u32 {
        self.pages
            .layouts
            .get(&chapter)
            .filter(|layout| layout.complete)
            .and_then(|layout| {
                let lines = layout.pages.iter().flat_map(|page| &page.lines);
                lines
                    .flat_map(|line| &line.fragments)
                    .map(Fragment::end)
                    .max()
            })
            .unwrap_or_else(|| {
                let render = self.pages.chapters.get(&chapter);
                render.map_or_else(|| self.doc.chapter_length(chapter), |render| render.length)
            })
    }

    pub fn drag_at_chapter_edge(&self, dy: f32, height: f32) -> bool {
        let chapter = self.place.text_chapter();
        self.column()
            .within_chapter(self.column_place(), chapter, dy, height)
            == 0.0
    }

    pub fn scroll_drag_end(&self, y: f32, top: f32, height: f32) -> Option<u32> {
        if y < top && self.drag_at_chapter_edge(-1.0, height) {
            return Some(0);
        }
        if y >= top + height && self.drag_at_chapter_edge(1.0, height) {
            return Some(self.shown_text_end(self.place.text_chapter()));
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

const MENU_QUOTE_LENGTH: usize = 60;
const MENU_END_LENGTH: usize = 30;
const MENU_NOTE_LENGTH: usize = 120;

/// "No note" goes before the words: at the end of the name, Orca says "no note menu", which sounds
/// like a missing menu.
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

pub fn quote_end(text: &str, max: usize) -> String {
    let text = ryn_api::reading_place::find_query(text);
    let count = text.chars().count();
    if count <= max {
        return text;
    }
    let tail: String = text.chars().skip(count - max).collect();
    let whole = text
        .chars()
        .nth(count - max - 1)
        .is_some_and(char::is_whitespace);
    let kept = if whole {
        tail.as_str()
    } else {
        let mut near = tail
            .char_indices()
            .take(ryn_api::reading_place::word_reach(max));
        match near.find(|&(_, c)| c == ' ') {
            Some((space, _)) => &tail[space + 1..],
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
