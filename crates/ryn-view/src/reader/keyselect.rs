//! The selection of the keyboard: Shift with the arrow keys selects the text of the pages
//! that show, by character (left and right), by word (with the word keys), and by line (up
//! and down). The selection then
//! takes the same actions as a selection of the mouse: the menu key opens its menu
//! (Look up, Highlight, Add note, Copy, Find), and ⌘C copies it.

use ryn_api::PlacedHighlight;
use ryn_text::text;

use super::layout::{Line, Page};
use super::model::{ReaderModel, SpreadRef};
use super::structure::cell_at;

/// One press of an arrow key, Home, or End, with Shift or without.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStep {
    /// Shift+→ and Shift+←: one character, as in a text. Ctrl+Shift+→ selects a word.
    NextCharacter,
    PreviousCharacter,
    NextWord,
    PreviousWord,
    NextLine,
    PreviousLine,
    /// Home: the start of the line.
    LineStart,
    /// End: the end of the line.
    LineEnd,
}

/// The fixed end and the moving end of the selection of the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySelection {
    pub anchor: u32,
    pub head: u32,
    /// The moving end is at the end of its line because Shift+↓ put it there: it stands for
    /// the start of the next line, as in a text, and Shift+End goes to the end of that next
    /// line. Otherwise Shift+↓ then Shift+End selects only the first line.
    pub after_line: bool,
}

impl KeySelection {
    fn range(self) -> std::ops::Range<u32> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }
}

/// What a key of the caret of the screen reader does in the view Pages
/// ([`ReaderModel::move_caret`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaretMove {
    /// The caret moved in the pages that show.
    Moved,
    /// The caret was on the last word or line of the pages that show: the next spread
    /// shows, with the caret at its start.
    NextSpread,
    /// The caret was at the start of the pages that show: the spread before shows.
    PreviousSpread,
    /// Nothing moved: the pages that show have no line for Home or End.
    Stayed,
}

/// The rest of a word that the line before broke with a hyphen, at the start of `line`: the
/// end of the word, and the start of the text after the spaces after it. `None` for a line
/// that starts with a space or with a formula.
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
    // A word that fills its fragment ends at the gap before the next fragment.
    let next = if after >= first.end() {
        line.fragments.get(1).map_or(after, |f| f.start.max(after))
    } else {
        after
    };
    Some((first.start + word, next))
}

/// The page of the layout `pages` next to `page`: the page after it if `after`, else the
/// page before it.
fn next_to<'a>(pages: &'a [std::sync::Arc<Page>], page: &Page, after: bool) -> Option<&'a Page> {
    let at = pages.iter().position(|p| std::ptr::eq(&**p, page))?;
    let index = if after {
        at.checked_add(1)?
    } else {
        at.checked_sub(1)?
    };
    pages.get(index).map(|p| &**p)
}

/// The line of `lines` that holds `offset`: the first line whose text holds it, else the
/// last line that starts before it, else the first line.
fn line_of(lines: &[(u32, u32)], offset: u32) -> Option<(u32, u32)> {
    lines
        .iter()
        .find(|l| l.0 <= offset && offset < l.1)
        .or_else(|| lines.iter().rev().find(|l| l.0 <= offset))
        .or(lines.first())
        .copied()
}

impl ReaderModel {
    /// The words of the pages that show in the chapter of the text, in order: runs of
    /// fragments without a gap.
    fn shown_words(&self) -> Vec<(u32, u32)> {
        let chapter = self.place.text_chapter();
        let mut fragments: Vec<(u32, u32)> = self
            .shown_layout_pages()
            .into_iter()
            .filter(|(shown, _)| *shown == chapter)
            .flat_map(|(_, page)| &page.lines)
            .flat_map(|line| &line.fragments)
            .filter(|f| !f.text.trim().is_empty())
            .map(|f| (f.start, f.end()))
            .collect();
        fragments.sort_unstable();
        let mut words: Vec<(u32, u32)> = Vec::new();
        for (start, end) in fragments {
            match words.last_mut() {
                Some(last) if last.1 >= start => last.1 = last.1.max(end),
                _ => words.push((start, end)),
            }
        }
        words
    }

    /// The characters of the pages that show in the chapter of the text, in order: one unit
    /// for each character of the text of each line, from the start of its first fragment to
    /// the end of its last one. The space between two words is a unit too: it belongs to no
    /// fragment, and without it Shift+← takes " I" off a selection in one step.
    fn shown_characters(&self) -> Vec<(u32, u32)> {
        let chapter = self.place.text_chapter();
        let mut characters: Vec<(u32, u32)> = self
            .shown_layout_pages()
            .into_iter()
            .filter(|(shown, _)| *shown == chapter)
            .flat_map(|(_, page)| &page.lines)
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

    /// The lines of the pages that show in the chapter of the text, in order. A line that
    /// the layout ends with a hyphen ends after the rest of its word, and the next line
    /// starts after that word, as in the lines that a screen reader reads (`canvas_a11y` of
    /// `ryn-ui`): otherwise a line selection ends inside the word ("…shows to a dis").
    ///
    /// A word that the last line of a page breaks goes on at the start of the next page of
    /// the layout, also when that page does not show: otherwise the screen reader reads
    /// "the assiduous atten-" at the end of a page of Pride and Prejudice.
    fn shown_lines(&self) -> Vec<(u32, u32)> {
        let chapter = self.place.text_chapter();
        let pages: &[std::sync::Arc<Page>] = self
            .pages
            .layouts
            .get(&chapter)
            .map(|layout| layout.pages.as_slice())
            .unwrap_or_default();
        let mut lines: Vec<(u32, u32)> = Vec::new();
        for (shown, page) in self.shown_layout_pages() {
            if shown != chapter {
                continue;
            }
            // The start of the line after a broken word: after the rest of that word. The
            // first line of the page goes on with a word of the page before.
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
                if start < end {
                    lines.push((start, end));
                }
            }
        }
        lines.sort_unstable();
        lines
    }

    /// Moves the selection of the keyboard one `step`. Without a selection, the first
    /// step forward selects the first word or line of the pages, and the first step back
    /// the last one. A selection of the mouse keeps its start as the fixed end. It
    /// returns true if the selection changed.
    ///
    /// Shift with Home or End moves the moving end to the start or the end of its line;
    /// without a selection the fixed end is the caret of the screen reader in the pages
    /// that show, else the start of the pages.
    pub fn select_by_key(&mut self, step: KeyStep) -> bool {
        let units = match step {
            KeyStep::NextCharacter | KeyStep::PreviousCharacter => self.shown_characters(),
            KeyStep::NextWord | KeyStep::PreviousWord => self.shown_words(),
            KeyStep::NextLine | KeyStep::PreviousLine | KeyStep::LineStart | KeyStep::LineEnd => {
                self.shown_lines()
            }
        };
        let forward = matches!(
            step,
            KeyStep::NextCharacter | KeyStep::NextWord | KeyStep::NextLine | KeyStep::LineEnd
        );
        let kept = self
            .marks
            .key_selection
            .filter(|k| self.marks.selection.clone().unwrap_or(k.anchor..k.anchor) == k.range());
        let current = kept.or_else(|| {
            self.marks.selection.clone().map(|r| KeySelection {
                anchor: r.start,
                head: r.end,
                after_line: false,
            })
        });
        // Without a selection, the selection starts at the caret of the screen reader if it
        // put its caret in the pages that show (the end of Say All, its caret keys): the
        // unit at or after the caret forward, the unit before it back. Else at the start or
        // the end of the pages (`docs/ui/accessibility.md`, "Continuous reading").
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
        let range = next.range();
        let selection = (!range.is_empty()).then_some(range);
        let changed = selection != self.marks.selection;
        self.marks.selection = selection;
        self.marks.key_selection = Some(next);
        changed
    }

    /// Moves the caret of the screen reader (`ReaderPlace::a11y_caret`) one `step`: to the
    /// start of the next or the previous word or line of the pages that show. A caret
    /// outside these pages is at the start of their first line, where the document of the
    /// page puts it. A step past the last word or line asks for the next spread, and a step
    /// back from the start of the first one for the spread before. A selection of the
    /// keyboard ends: the next Shift with an arrow key selects from the caret.
    ///
    /// Home and End put the caret at the start and on the last character of its line. A
    /// move of the caret by a key ends the quiet place of Say All
    /// (`ReaderPlace::quiet_place`): otherwise Where Am I says the place where Say All
    /// began.
    ///
    /// ↑ with the caret inside a line goes to the line before, not to the start of the same
    /// line: after Escape from Find (the caret at the match), the first ↑ does not say the
    /// line again. A word key back from inside a word goes to its start. A caret at the end
    /// of the chapter (where Say All ends) is at the end of the last line, when the pages
    /// that show end the chapter.
    pub fn move_caret(&mut self, step: KeyStep) -> CaretMove {
        if matches!(step, KeyStep::LineStart | KeyStep::LineEnd) {
            return self.move_caret_in_line(step == KeyStep::LineEnd);
        }
        let units = match step {
            KeyStep::NextCharacter | KeyStep::PreviousCharacter => self.shown_characters(),
            KeyStep::NextWord | KeyStep::PreviousWord => self.shown_words(),
            _ => self.shown_lines(),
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
        // The unit of the caret: the last one that starts at it or before it.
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

    /// The screen reader put its caret at `offset` of `chapter` itself: Say All of Orca
    /// puts it where Ctrl stops it or where it ends. The reader says the place of a cell of
    /// a table that the caret enters, and the colour of a highlight that its line enters,
    /// as a caret key does ([`Self::move_caret`]), as a live status. Say All reads the
    /// cells of a table as loose lines, and the caret that it leaves in a cell would
    /// otherwise say nothing of the table. A caret that stays in its cell says nothing.
    /// Call it before the reader takes the new caret (`ReaderPlace::a11y_caret`).
    pub fn say_caret_reach(&mut self, chapter: u32, offset: u32) {
        let lines = self.shown_lines();
        let unit = |at: u32| {
            line_of(&lines, at)
                .filter(|line| line.0 <= at && at < line.1.max(line.0.saturating_add(1)))
                .unwrap_or((at, at.saturating_add(1)))
        };
        // Where the caret was: the caret of the screen reader, else the start of the
        // spread. A caret in another chapter is in no cell of this one.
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

    /// The end of the text of `chapter` ([`ReaderModel::chapter_end`]) if a page that shows
    /// ends it.
    fn shown_chapter_end(&self, chapter: u32) -> Option<u32> {
        let end = self.chapter_end(chapter)?;
        self.shown_layout_pages()
            .iter()
            .any(|(shown, page)| *shown == chapter && page.end == end)
            .then_some(end)
    }

    /// What a screen reader hears when a caret key moves the caret of the screen reader of
    /// `chapter` from the offset and the unit (a word or a line) of `from` to those of
    /// `to`: the place of the cell of a table that the caret enters, and the colour of a
    /// highlight that the unit of `to` has and the unit of `from` does not have. `None` if
    /// the move enters neither. Orca 46 follows the caret of the document of the page and
    /// asks no cell and no text attribute.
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

    /// Puts the caret of the screen reader at `offset` of `chapter` for a key of the reader:
    /// a selection of the keyboard ends, and so does the quiet place of Say All.
    fn put_caret(&mut self, chapter: u32, offset: u32) {
        if self.marks.key_selection.take().is_some() {
            self.marks.selection = None;
        }
        self.place.a11y_caret = Some((chapter, offset));
        self.place.quiet_place = None;
    }

    /// Home (`end` false) and End (`end` true) in the view Pages: the caret goes to the
    /// start or to the last character of its line in the pages that show. A caret outside
    /// these pages is at the start of their first line.
    fn move_caret_in_line(&mut self, end: bool) -> CaretMove {
        let lines = self.shown_lines();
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
        // Home and End stay on the line: the units are the characters at the two carets.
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

    /// The word that the menu key acts on without a selection: the word at the caret of the
    /// screen reader in the pages that show, or the first word after it; without a caret
    /// there, the first word of the pages. `None` if the pages show no text.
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

    /// The start of the last line of the pages of `spread`, or of their last word with
    /// `by_word`: where ↑ and the word key back put the caret of the screen reader when
    /// they turn back to `spread`. From the start of the spread, the next ↑ would turn back
    /// one more spread. `None` if the spread is not laid out.
    pub fn last_caret_of(&self, spread: SpreadRef, by_word: bool) -> Option<u32> {
        let per = self.pages.pages_per_spread().max(1);
        let layout = self.pages.layouts.get(&spread.chapter)?;
        let end = spread.page.checked_add(per)?.min(layout.pages.len());
        let pages = layout.pages.get(spread.page..end)?;
        let line = pages
            .iter()
            .rev()
            .flat_map(|page| page.lines.iter().rev())
            .find(|line| line.fragments.iter().any(|f| !f.text.trim().is_empty()))?;
        let starts = line
            .fragments
            .iter()
            .filter(|f| !f.text.trim().is_empty())
            .map(|f| f.start);
        if by_word { starts.max() } else { starts.min() }
    }

    /// What a screen reader says of the selection of the keyboard: its words, then
    /// "selected" ("one two, selected"). None without a selection of the keyboard. The
    /// words come from the text of the chapter, else from the pages that show.
    pub fn spoken_key_selection(&self) -> Option<String> {
        let key = self.marks.key_selection?;
        let range = self.marks.selection.clone().filter(|r| *r == key.range())?;
        let chapter = self.place.text_chapter();
        // A formula says the words that the page speaks for it, not its raw text ("d equals
        // 3.57 times the square root of h", not "d=3.57h").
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
        // A comma or a semicolon at the end gives way to the comma before "selected".
        let words = words.trim().trim_end_matches([',', ';', ':']);
        Some(ryn_text::text!("reader-key-selected", words = words))
    }
}

/// The selection with its moving end one unit further. Past the fixed end the moving end
/// stops on it, so that the next step goes on from there.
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
