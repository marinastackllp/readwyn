use ryn_api::PlacedHighlight;
use ryn_text::text;

use super::held::ReadPoint;
use super::layout::{Fragment, Line, Page};
use super::model::{ReaderModel, SpreadRef};
use super::structure::{self, cell_at};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStep {
    NextCharacter,
    PreviousCharacter,
    NextWord,
    PreviousWord,
    NextLine,
    PreviousLine,
    LineStart,
    LineEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySelection {
    pub anchor: u32,
    pub head: u32,
    /// Shift+↓ put the moving end at the end of its line. There it stands for the start of the next
    /// line, so Shift+End goes to the end of that next line.
    pub after_line: bool,
}

impl KeySelection {
    fn range(self) -> std::ops::Range<u32> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaretMove {
    Moved,
    NextSpread,
    PreviousSpread,
    Stayed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndCaret {
    pub chapter: u32,
    pub by_word: bool,
}

fn carried_word(line: &Line) -> Option<(u32, u32)> {
    let first = line.fragments.first().filter(|f| f.math.is_none())?;
    let word = first
        .text
        .chars()
        .take_while(|c| !c.is_whitespace())
        .count();
    if word == 0 {
        return None;
    }
    let spaces = first
        .text
        .chars()
        .skip(word)
        .take_while(|c| c.is_whitespace())
        .count();
    let word = u32::try_from(word).ok()?;
    let spaces = u32::try_from(spaces).ok()?;
    let after = first.start + word + spaces;
    let next = if after >= first.end() {
        line.fragments.get(1).map_or(after, |f| f.start.max(after))
    } else {
        after
    };
    Some((first.start + word, next))
}

fn next_to<'a>(pages: &'a [std::sync::Arc<Page>], page: &Page, after: bool) -> Option<&'a Page> {
    let at = pages.iter().position(|p| std::ptr::eq(&**p, page))?;
    let index = if after {
        at.checked_add(1)?
    } else {
        at.checked_sub(1)?
    };
    pages.get(index).map(|p| &**p)
}

fn line_of(lines: &[(u32, u32)], offset: u32) -> Option<(u32, u32)> {
    lines
        .iter()
        .find(|l| l.0 <= offset && offset < l.1)
        .or_else(|| lines.iter().rev().find(|l| l.0 <= offset))
        .or(lines.first())
        .copied()
}

fn text_fragments<'a>(pages: &[&'a Page]) -> impl Iterator<Item = &'a Fragment> {
    pages
        .iter()
        .flat_map(|page| &page.lines)
        .flat_map(|line| &line.fragments)
        .filter(|f| !f.text.trim().is_empty())
}

/// `text_starts`: `structure::text_starts` of the chapter.
fn words_on(pages: &[&Page], text_starts: &[u32]) -> Vec<(u32, u32)> {
    let mut fragments: Vec<(u32, u32)> =
        text_fragments(pages).map(|f| (f.start, f.end())).collect();
    fragments.sort_unstable();
    let mut words: Vec<(u32, u32)> = Vec::new();
    for (start, end) in fragments {
        match words.last_mut() {
            Some(last) if last.1 >= start && !text_starts.contains(&start) => {
                last.1 = last.1.max(end)
            }
            _ => words.push((start, end)),
        }
    }
    words
}

impl ReaderModel {
    fn shown_text_pages(&self) -> Vec<&Page> {
        let chapter = self.place.text_chapter();
        self.shown_layout_pages()
            .into_iter()
            .filter(|(shown, _)| *shown == chapter)
            .map(|(_, page)| page)
            .collect()
    }

    fn shown_words(&self) -> Vec<(u32, u32)> {
        let chapter = self.place.text_chapter();
        words_on(&self.shown_text_pages(), &self.text_starts(chapter))
    }

    fn text_starts(&self, chapter: u32) -> Vec<u32> {
        let render = self.pages.chapters.get(&chapter);
        render.map_or_else(Vec::new, |render| structure::text_starts(render))
    }

    fn shown_lines(&self, keep: fn(&Line) -> bool) -> Vec<(u32, u32)> {
        self.lines_on(self.place.text_chapter(), &self.shown_text_pages(), keep)
    }

    fn shown_characters(&self, keep: fn(&Line) -> bool) -> Vec<(u32, u32)> {
        let mut characters: Vec<(u32, u32)> = self
            .shown_text_pages()
            .into_iter()
            .flat_map(|page| &page.lines)
            .filter(|line| keep(line))
            .filter_map(|line| {
                let start = line.fragments.iter().map(|f| f.start).min()?;
                let end = line.fragments.iter().map(|f| f.end()).max()?;
                Some(start..end)
            })
            .flat_map(|range| range.map(|at| (at, at + 1)))
            .collect();
        characters.sort_unstable();
        characters.dedup();
        characters
    }

    /// A word that the layout breaks belongs to its first line, also over the end of a page, as in
    /// the lines that a screen reader reads (`canvas_a11y` of `ryn-ui`).
    fn lines_on(&self, chapter: u32, shown: &[&Page], keep: fn(&Line) -> bool) -> Vec<(u32, u32)> {
        let pages: &[std::sync::Arc<Page>] = self
            .pages
            .layouts
            .get(&chapter)
            .map(|layout| layout.pages.as_slice())
            .unwrap_or_default();
        let mut lines: Vec<(u32, u32)> = Vec::new();
        for &page in shown {
            let mut carried_to: Option<u32> = next_to(pages, page, false)
                .and_then(|before| before.lines.last())
                .zip(page.lines.first())
                .filter(|(last, first)| last.breaks_word_into(first))
                .and_then(|(_, first)| carried_word(first))
                .map(|(_, next_start)| next_start);
            for (i, line) in page.lines.iter().enumerate() {
                let start = line.fragments.iter().map(|f| f.start).min();
                let end = line.fragments.iter().map(|f| f.end()).max();
                let (Some(start), Some(end)) = (start, end) else {
                    carried_to = None;
                    continue;
                };
                let start = carried_to.take().map_or(start, |to| to.max(start));
                let next_line = page
                    .lines
                    .get(i + 1)
                    .or_else(|| next_to(pages, page, true).and_then(|after| after.lines.first()));
                let carried = next_line
                    .filter(|next| line.breaks_word_into(next))
                    .and_then(carried_word);
                let end = match carried {
                    Some((word_end, next_start)) => {
                        carried_to = Some(next_start);
                        end.max(word_end)
                    }
                    None => end,
                };
                if start < end && keep(line) {
                    lines.push((start, end));
                }
            }
        }
        lines.sort_unstable();
        lines
    }

    pub fn select_by_key(&mut self, step: KeyStep) -> bool {
        let units = match step {
            KeyStep::NextCharacter | KeyStep::PreviousCharacter => {
                self.shown_characters(Line::has_text)
            }
            KeyStep::NextWord | KeyStep::PreviousWord => self.shown_words(),
            KeyStep::NextLine | KeyStep::PreviousLine | KeyStep::LineStart | KeyStep::LineEnd => {
                self.shown_lines(Line::has_text)
            }
        };
        let forward = matches!(
            step,
            KeyStep::NextCharacter | KeyStep::NextWord | KeyStep::NextLine | KeyStep::LineEnd
        );
        let kept = self
            .marks
            .key_selection
            .filter(|k| self.marks.selection == self.selected_by_key(*k));
        let current = kept.or_else(|| {
            self.marks.selection.clone().map(|r| KeySelection {
                anchor: r.start,
                head: r.end,
                after_line: false,
            })
        });
        let caret = self
            .place
            .a11y_caret
            .filter(|(chapter, _)| *chapter == self.place.text_chapter())
            .map(|(_, offset)| offset);
        let from_caret = |offset: u32| {
            if forward {
                units.iter().find(|u| u.1 > offset)
            } else {
                units.iter().rev().find(|u| u.0 < offset)
            }
        };
        let edge = matches!(step, KeyStep::LineStart | KeyStep::LineEnd);
        if edge && current.is_none() && caret.is_some_and(|at| self.on_empty_line(at, &units)) {
            return false;
        }
        let next = match current {
            _ if edge => {
                let shown = |offset: &u32| {
                    units.first().is_some_and(|f| *offset >= f.0)
                        && units.last().is_some_and(|l| *offset <= l.1)
                };
                let from = current
                    .map(|k| k.head)
                    .or(caret.filter(shown))
                    .or_else(|| units.first().map(|l| l.0));
                from.and_then(|from| {
                    let next_line = current
                        .filter(|k| k.after_line)
                        .and_then(|_| units.iter().copied().find(|l| l.0 >= from));
                    let line = next_line.or_else(|| line_of(&units, from))?;
                    Some(KeySelection {
                        anchor: current.map_or(from, |k| k.anchor),
                        head: if forward { line.1 } else { line.0 },
                        after_line: false,
                    })
                })
            }
            Some(k) => step_head(k, &units, forward),
            None => {
                let unit = caret.and_then(from_caret).or(if forward {
                    units.first()
                } else {
                    units.last()
                });
                unit.map(|&(start, end)| {
                    if forward {
                        KeySelection {
                            anchor: start,
                            head: end,
                            after_line: false,
                        }
                    } else {
                        KeySelection {
                            anchor: end,
                            head: start,
                            after_line: false,
                        }
                    }
                })
            }
        };
        let Some(mut next) = next else {
            return false;
        };
        next.after_line = step == KeyStep::NextLine && next.head > next.anchor;
        let selection = self.selected_by_key(next);
        let changed = selection != self.marks.selection;
        self.marks.selection = selection;
        self.marks.key_selection = Some(next);
        changed
    }

    fn selected_by_key(&self, key: KeySelection) -> Option<std::ops::Range<u32>> {
        self.text_within(self.place.text_chapter(), key.range())
    }

    fn on_empty_line(&self, offset: u32, text_lines: &[(u32, u32)]) -> bool {
        let on = |lines: &[(u32, u32)]| lines.iter().any(|l| l.0 <= offset && offset < l.1);
        !on(text_lines) && on(&self.shown_lines(|_| true))
    }

    /// ↑ from inside a line goes to the line before: else a screen reader says the line again after
    /// Escape from Find.
    /// Say All ends with the caret at the end of the chapter.
    pub fn move_caret(&mut self, step: KeyStep) -> CaretMove {
        if matches!(step, KeyStep::LineStart | KeyStep::LineEnd) {
            return self.move_caret_in_line(step == KeyStep::LineEnd);
        }
        let units = match step {
            KeyStep::NextCharacter | KeyStep::PreviousCharacter => self.shown_characters(|_| true),
            KeyStep::NextWord | KeyStep::PreviousWord => self.shown_words(),
            _ => self.shown_lines(|_| true),
        };
        let forward = matches!(
            step,
            KeyStep::NextCharacter | KeyStep::NextWord | KeyStep::NextLine
        );
        let (Some(first), Some(last)) = (units.first(), units.last()) else {
            return if forward {
                CaretMove::NextSpread
            } else {
                CaretMove::PreviousSpread
            };
        };
        let chapter = self.place.text_chapter();
        let end = self.shown_chapter_end(chapter);
        let caret = self
            .place
            .a11y_caret
            .filter(|(c, _)| *c == chapter)
            .map(|(_, offset)| match end {
                Some(end) if offset >= end => last.1,
                _ => offset,
            })
            .filter(|offset| *offset >= first.0 && *offset <= last.1)
            .unwrap_or(first.0);
        let at = units.iter().rposition(|u| u.0 <= caret).unwrap_or(0);
        let next = if forward {
            Some(at + 1)
        } else if step != KeyStep::PreviousLine && units.get(at).is_some_and(|u| caret > u.0) {
            Some(at)
        } else {
            at.checked_sub(1)
        };
        let Some(&to) = next.and_then(|n| units.get(n)) else {
            return if forward {
                CaretMove::NextSpread
            } else {
                CaretMove::PreviousSpread
            };
        };
        let from = units.get(at).copied().unwrap_or((caret, caret));
        let entered = self.spoken_caret_entry(chapter, (caret, from), (to.0, to));
        self.put_caret(chapter, to.0);
        if let Some(words) = entered {
            self.say(words);
        }
        CaretMove::Moved
    }

    /// Call it before the reader takes the new caret (`ReaderPlace::a11y_caret`).
    /// Say All of Orca reads the cells of a table as loose lines, and the caret that it leaves in a
    /// cell says nothing of the table.
    pub fn say_caret_reach(&mut self, chapter: u32, offset: u32) {
        self.place.held.take_placed_caret();
        let lines = self.shown_lines(|_| true);
        let unit = |at: u32| {
            line_of(&lines, at)
                .filter(|line| line.0 <= at && at < line.1.max(line.0.saturating_add(1)))
                .unwrap_or((at, at.saturating_add(1)))
        };
        let nowhere = (u32::MAX, (u32::MAX, u32::MAX));
        let from = self
            .caret_after_reach(chapter, offset, false)
            .filter(|(at, _)| *at == chapter)
            .map_or(nowhere, |(_, at)| (at, unit(at)));
        let to = (offset, unit(offset));
        if let Some(words) = self.spoken_caret_entry(chapter, from, to) {
            self.say(words);
        }
    }

    fn shown_chapter_end(&self, chapter: u32) -> Option<u32> {
        let end = self.chapter_end(chapter)?;
        self.shown_layout_pages()
            .iter()
            .any(|(shown, page)| *shown == chapter && page.end == end)
            .then_some(end)
    }

    /// Orca 46 follows the caret of the document of the page and asks no cell and no text
    /// attribute, so the reader says them.
    fn spoken_caret_entry(
        &self,
        chapter: u32,
        from: (u32, (u32, u32)),
        to: (u32, (u32, u32)),
    ) -> Option<String> {
        let render = self.pages.chapters.get(&chapter)?;
        let cell =
            cell_at(render, to.0).filter(|cell| cell_at(render, from.0).as_ref() != Some(cell));
        let overlaps = |h: &PlacedHighlight, unit: (u32, u32)| {
            h.start < unit.1.max(unit.0.saturating_add(1)) && h.end > unit.0
        };
        let highlight = render
            .highlights
            .iter()
            .filter(|h| overlaps(h, to.1) && !overlaps(h, from.1))
            .min_by_key(|h| h.start)
            .map(|h| text!("reader-caret-highlight", colour = h.color.label()));
        let cell = cell.map(|cell| {
            let (row, column) = (cell.row + 1, cell.column + 1);
            match cell.header {
                Some(header) => text!(
                    "reader-caret-cell-header",
                    row = row,
                    column = column,
                    header = header.as_str()
                ),
                None => text!("reader-caret-cell", row = row, column = column),
            }
        });
        match (cell, highlight) {
            (Some(cell), Some(highlight)) => Some(text!(
                "reader-caret-cell-highlight",
                cell = cell.as_str(),
                highlight = highlight.as_str()
            )),
            (cell, highlight) => cell.or(highlight),
        }
    }

    fn put_caret(&mut self, chapter: u32, offset: u32) {
        if self.marks.key_selection.take().is_some() {
            self.marks.selection = None;
        }
        self.place.a11y_caret = Some((chapter, offset));
        self.place.held.take_placed_caret();
        let at = ReadPoint::text(chapter, offset);
        self.place.held.read_to(at);
        self.place.quiet_place = None;
    }

    fn move_caret_in_line(&mut self, end: bool) -> CaretMove {
        let lines = self.shown_lines(|_| true);
        let (Some(first), Some(last)) = (lines.first().copied(), lines.last().copied()) else {
            return CaretMove::Stayed;
        };
        let chapter = self.place.text_chapter();
        let caret = self
            .place
            .a11y_caret
            .filter(|(c, _)| *c == chapter)
            .map(|(_, offset)| offset)
            .filter(|offset| *offset >= first.0 && *offset <= last.1)
            .unwrap_or(first.0);
        let Some(line) = line_of(&lines, caret) else {
            return CaretMove::Stayed;
        };
        let offset = if end {
            line.1.saturating_sub(1).max(line.0)
        } else {
            line.0
        };
        let entered = self.spoken_caret_entry(
            chapter,
            (caret, (caret, caret.saturating_add(1))),
            (offset, (offset, offset.saturating_add(1))),
        );
        self.put_caret(chapter, offset);
        if let Some(words) = entered {
            self.say(words);
        }
        CaretMove::Moved
    }

    pub fn caret_word(&self) -> Option<std::ops::Range<u32>> {
        let words = self.shown_words();
        let caret = self
            .place
            .a11y_caret
            .filter(|(chapter, _)| *chapter == self.place.text_chapter())
            .map(|(_, offset)| offset);
        let word = match caret {
            Some(offset) => words.iter().find(|w| w.1 > offset).or(words.last()),
            None => words.first(),
        }?;
        Some(word.0..word.1)
    }

    /// From the start of the spread, the next ↑ would turn back one more spread.
    pub fn last_caret_of(&self, spread: SpreadRef, by_word: bool) -> Option<u32> {
        let per = self.pages.pages_per_spread().max(1);
        let layout = self.pages.layouts.get(&spread.chapter)?;
        let end = spread.page.checked_add(per)?.min(layout.pages.len());
        let pages: Vec<&Page> = layout
            .pages
            .get(spread.page..end)?
            .iter()
            .map(|page| &**page)
            .collect();
        let last = text_fragments(&pages).map(|f| f.start).max()?;
        let units = if by_word {
            words_on(&pages, &self.text_starts(spread.chapter))
        } else {
            self.lines_on(spread.chapter, &pages, |_| true)
        };
        units
            .iter()
            .map(|unit| unit.0)
            .rfind(|start| *start <= last)
    }

    /// Call it after the turn back to `spread` began: a turn drops the caret that waits.
    pub fn put_caret_at_end(&mut self, spread: SpreadRef, by_word: bool) {
        if spread.page == usize::MAX {
            self.place.end_caret = Some(EndCaret {
                chapter: spread.chapter,
                by_word,
            });
            return;
        }
        self.place.a11y_caret = self
            .last_caret_of(spread, by_word)
            .map(|offset| (spread.chapter, offset));
    }

    pub fn spoken_key_selection(&self) -> Option<String> {
        let key = self.marks.key_selection?;
        let range = self
            .selected_by_key(key)
            .filter(|range| self.marks.selection.as_ref() == Some(range))?;
        let chapter = self.place.text_chapter();
        let words = self.spoken_acted_text(range.clone(), chapter).or_else(|| {
            let words: Vec<String> = self
                .shown_layout_pages()
                .into_iter()
                .filter(|(shown, _)| *shown == chapter)
                .flat_map(|(_, page)| &page.lines)
                .flat_map(|line| &line.fragments)
                .map(|f| {
                    f.text
                        .chars()
                        .zip(f.start..)
                        .filter(|(_, at)| range.contains(at))
                        .map(|(c, _)| c)
                        .collect::<String>()
                })
                .filter(|w| !w.trim().is_empty())
                .collect();
            (!words.is_empty()).then(|| words.join(" "))
        })?;
        let words = words.trim().trim_end_matches([',', ';', ':']);
        Some(ryn_text::text!("reader-key-selected", words = words))
    }
}

fn step_head(k: KeySelection, units: &[(u32, u32)], forward: bool) -> Option<KeySelection> {
    let head = if forward {
        if k.head >= k.anchor {
            units.iter().map(|u| u.1).find(|&end| end > k.head)?
        } else {
            let start = units.iter().map(|u| u.0).find(|&start| start > k.head)?;
            start.min(k.anchor)
        }
    } else if k.head > k.anchor {
        let end = units.iter().rev().map(|u| u.1).find(|&end| end < k.head);
        end.filter(|&end| end > k.anchor).unwrap_or(k.anchor)
    } else {
        units
            .iter()
            .rev()
            .map(|u| u.0)
            .find(|&start| start < k.head)?
    };
    Some(KeySelection { head, ..k })
}

#[cfg(test)]
#[path = "keyselect_tests.rs"]
mod tests;
