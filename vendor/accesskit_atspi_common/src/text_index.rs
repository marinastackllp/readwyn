// Copyright 2026 The AccessKit Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0 (found in
// the LICENSE-APACHE file) or the MIT license (found in
// the LICENSE-MIT file), at your option.

//! Readwyn: an index of the text runs of a document.
//!
//! AccessKit finds the run of an offset, and the offset of a run, by a walk of every run
//! of the document. A chapter of a book has hundreds of thousands of characters, so each
//! text call of a screen reader took 20 to 40 ms, and Orca, which makes about fifteen
//! calls for each move of the caret, spoke the line of a later caret (reading-03 of
//! run 4). The index holds the place of each run in the text and the whole text, and
//! the context keeps it until an update changes more than a text selection.

use accesskit::{Node, NodeId, Role, TextPosition, TreeUpdate};
use accesskit_consumer::{FilterResult, FullNodeId, NodeRef, TreeState};
use atspi_common::Granularity;
use std::collections::HashMap;
use std::sync::OnceLock;

#[cfg(test)]
thread_local! {
    static BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many indexes this thread built: the tests check that the calls share one.
#[cfg(test)]
pub(crate) fn builds() -> usize {
    BUILDS.with(std::cell::Cell::get)
}

struct Run {
    id: FullNodeId,
    /// The offset of the first character of the run in the document, in Unicode scalar
    /// values, as AT-SPI counts.
    usv_start: usize,
    /// The offset of the first byte of the run in `TextIndex::text`.
    byte_start: usize,
    /// The number of characters (`Node::character_lengths`) of the run.
    characters: usize,
    previous_on_line: Option<usize>,
    next_on_line: Option<usize>,
}

/// A place in the text: a run and a character of it, as AccessKit's `TextPosition`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Place {
    run: usize,
    character: usize,
}

pub(crate) struct TextIndex {
    document: FullNodeId,
    runs: Vec<Run>,
    by_local_id: HashMap<NodeId, usize>,
    text: String,
    usv_len: usize,
    /// The runs whose attributes differ from the run before them, and the first run:
    /// made at the first call that asks for a run of attributes.
    format_starts: OnceLock<Vec<usize>>,
}

/// Whether the text of every document stays the same after `update`: each node of the
/// update is a node of the tree that changes nothing but its text selection or its place
/// to read on from (`flow_to`). A move of the caret thus keeps the index.
pub(crate) fn update_keeps_text(state: &TreeState, update: &TreeUpdate) -> bool {
    update.tree.is_none()
        && update.nodes.iter().all(|(id, new)| {
            state
                .node_by_tree_local_id(*id, update.tree_id)
                .is_some_and(|old| {
                    let old = old.data();
                    old.role() != Role::TextRun && same_but_text_selection(old, new)
                })
        })
}

fn same_but_text_selection(old: &Node, new: &Node) -> bool {
    if old == new {
        return true;
    }
    if old.text_selection() == new.text_selection() && old.flow_to() == new.flow_to() {
        return false;
    }
    let mut old = old.clone();
    let mut new = new.clone();
    for node in [&mut old, &mut new] {
        node.clear_text_selection();
        node.clear_flow_to();
    }
    old == new
}

/// AccessKit's rule of a new run of attributes: the attributes that its text compares.
fn same_format(a: &NodeRef, b: &NodeRef) -> bool {
    a.font_family() == b.font_family()
        && a.language() == b.language()
        && a.font_size() == b.font_size()
        && a.font_weight() == b.font_weight()
        && a.background_color() == b.background_color()
        && a.foreground_color() == b.foreground_color()
        && a.overline() == b.overline()
        && a.strikethrough() == b.strikethrough()
        && a.underline() == b.underline()
        && a.text_align() == b.text_align()
        && a.vertical_offset() == b.vertical_offset()
}

impl TextIndex {
    /// The index of the text runs of `document`, or `None` if a text call must take
    /// AccessKit's own walk: a password field, which masks its text, a document without
    /// runs, a run of another tree, a run whose character lengths do not match its text,
    /// or a run whose neighbour on the line is no run of the document.
    pub(crate) fn build(document: &NodeRef) -> Option<Self> {
        #[cfg(test)]
        BUILDS.with(|builds| builds.set(builds.get() + 1));
        if document.is_password_input() {
            return None;
        }
        let state = document.tree_state;
        let (_, tree) = state.locate_node(document.id())?;
        let root = document.id();
        let mut runs = Vec::new();
        let mut by_local_id = HashMap::new();
        let mut links = Vec::new();
        let mut text = String::new();
        let mut usv_len = 0;
        for run in document.filtered_children(move |node| {
            if node.id() == root || node.role() == Role::TextRun {
                FilterResult::Include
            } else {
                FilterResult::ExcludeNode
            }
        }) {
            let (local_id, run_tree) = state.locate_node(run.id())?;
            if run_tree != tree {
                return None;
            }
            let data = run.data();
            let value = data.value().unwrap_or_default();
            let lengths = data.character_lengths();
            if lengths
                .iter()
                .map(|length| usize::from(*length))
                .sum::<usize>()
                != value.len()
            {
                return None;
            }
            by_local_id.insert(local_id, runs.len());
            links.push((data.previous_on_line(), data.next_on_line()));
            runs.push(Run {
                id: run.id(),
                usv_start: usv_len,
                byte_start: text.len(),
                characters: lengths.len(),
                previous_on_line: None,
                next_on_line: None,
            });
            text.push_str(value);
            usv_len += value.chars().count();
        }
        if runs.is_empty() {
            return None;
        }
        for (run, (previous, next)) in runs.iter_mut().zip(links) {
            if let Some(previous) = previous {
                run.previous_on_line = Some(*by_local_id.get(&previous)?);
            }
            if let Some(next) = next {
                run.next_on_line = Some(*by_local_id.get(&next)?);
            }
        }
        Some(Self {
            document: root,
            runs,
            by_local_id,
            text,
            usv_len,
            format_starts: OnceLock::new(),
        })
    }

    pub(crate) fn document(&self) -> FullNodeId {
        self.document
    }

    /// The number of characters of the document, in Unicode scalar values.
    pub(crate) fn len(&self) -> usize {
        self.usv_len
    }

    fn node<'a>(&self, state: &'a TreeState, run: usize) -> Option<NodeRef<'a>> {
        state.node_by_id(self.runs.get(run)?.id)
    }

    fn last(&self) -> Place {
        let run = self.runs.len() - 1;
        Place {
            run,
            character: self.runs[run].characters,
        }
    }

    /// The place of `offset`: the character that holds it, or the end of the document.
    pub(crate) fn place(&self, state: &TreeState, offset: usize) -> Option<Place> {
        if offset == self.usv_len {
            return Some(self.last());
        }
        if offset > self.usv_len {
            return None;
        }
        let run = self
            .runs
            .partition_point(|run| run.usv_start <= offset)
            .checked_sub(1)?;
        let node = self.node(state, run)?;
        let value = node.data().value().unwrap_or_default();
        let mut left = offset - self.runs[run].usv_start;
        let mut byte = 0;
        for (character, length) in node.data().character_lengths().iter().enumerate() {
            let end = byte + usize::from(*length);
            let scalars = value.get(byte..end)?.chars().count();
            if left < scalars {
                return Some(Place { run, character });
            }
            left -= scalars;
            byte = end;
        }
        None
    }

    /// The place of a position of the tree, clamped to its run, as AccessKit reads a
    /// text selection.
    pub(crate) fn place_of(&self, position: TextPosition) -> Option<Place> {
        let run = *self.by_local_id.get(&position.node)?;
        Some(Place {
            run,
            character: position.character_index.min(self.runs[run].characters),
        })
    }

    /// The byte of `place` in `self.text`.
    fn byte(&self, state: &TreeState, place: Place) -> Option<usize> {
        let node = self.node(state, place.run)?;
        let lengths = node.data().character_lengths().get(..place.character)?;
        Some(
            self.runs[place.run].byte_start
                + lengths
                    .iter()
                    .map(|length| usize::from(*length))
                    .sum::<usize>(),
        )
    }

    /// The offset of `place` in the document, in Unicode scalar values.
    pub(crate) fn offset(&self, state: &TreeState, place: Place) -> Option<usize> {
        let run = &self.runs[place.run];
        let byte = self.byte(state, place)?;
        Some(run.usv_start + self.text.get(run.byte_start..byte)?.chars().count())
    }

    /// The place itself, or the start of the next run if it is the end of its run.
    fn biased_to_start(&self, place: Place) -> Place {
        if place.character == self.runs[place.run].characters && place.run + 1 < self.runs.len() {
            Place {
                run: place.run + 1,
                character: 0,
            }
        } else {
            place
        }
    }

    /// The place itself, or the end of the run before if it is the start of its run.
    fn biased_to_end(&self, place: Place) -> Place {
        if place.character == 0 && place.run > 0 {
            Place {
                run: place.run - 1,
                character: self.runs[place.run - 1].characters,
            }
        } else {
            place
        }
    }

    fn line_start(&self, place: Place) -> Option<Place> {
        let mut run = place.run;
        for _ in 0..self.runs.len() {
            match self.runs[run].previous_on_line {
                Some(previous) => run = previous,
                None => return Some(Place { run, character: 0 }),
            }
        }
        None
    }

    fn line_end(&self, place: Place) -> Option<Place> {
        let mut run = place.run;
        for _ in 0..self.runs.len() {
            match self.runs[run].next_on_line {
                Some(next) => run = next,
                None => {
                    return Some(Place {
                        run,
                        character: self.runs[run].characters,
                    });
                }
            }
        }
        None
    }

    /// The text from `start` to `end` and their offsets, as AccessKit gives a range that
    /// starts at `start` and is then given the end `end`: an end that is not after the
    /// start gives an empty range at the end.
    fn range(&self, state: &TreeState, start: Place, end: Place) -> Option<(String, usize, usize)> {
        let start_byte = self.byte(state, start)?;
        let end_byte = self.byte(state, end)?;
        let end_offset = self.offset(state, end)?;
        if end_byte <= start_byte {
            return Some((String::new(), end_offset, end_offset));
        }
        Some((
            self.text.get(start_byte..end_byte)?.to_owned(),
            self.offset(state, start)?,
            end_offset,
        ))
    }

    /// The text of `granularity` at `offset` with its start and end, as AccessKit gives
    /// it, or `None` if AccessKit's own walk must answer: a word, a paragraph, or an
    /// offset outside the document.
    pub(crate) fn string_at_offset(
        &self,
        state: &TreeState,
        offset: usize,
        granularity: Granularity,
    ) -> Option<(String, usize, usize)> {
        let place = self.place(state, offset)?;
        match granularity {
            Granularity::Char => {
                let end = if place == self.last() {
                    place
                } else {
                    let place = self.biased_to_start(place);
                    Place {
                        run: place.run,
                        character: place.character + 1,
                    }
                };
                self.range(state, place, end)
            }
            // A sentence is the line that holds the offset (src/util.rs).
            Granularity::Line | Granularity::Sentence => {
                let start =
                    if place.character == 0 && self.runs[place.run].previous_on_line.is_none() {
                        place
                    } else {
                        let start = self.line_start(self.biased_to_end(place))?;
                        self.biased_to_start(start)
                    };
                let end = self.line_end(self.biased_to_start(start))?;
                self.range(state, start, end)
            }
            Granularity::Word | Granularity::Paragraph => None,
        }
    }

    /// The text from `start` to `end` (the end of the document if `None`), or `None` if
    /// an offset is outside the document.
    pub(crate) fn text(
        &self,
        state: &TreeState,
        start: usize,
        end: Option<usize>,
    ) -> Option<String> {
        let start = self.place(state, start)?;
        let end = match end {
            Some(end) => self.place(state, end)?,
            None => self.last(),
        };
        self.range(state, start, end).map(|(text, _, _)| text)
    }

    /// The run of the attributes at `offset`, the start of its run of the same
    /// attributes, and the end of it, as AccessKit gives them.
    pub(crate) fn format_run<'a>(
        &self,
        state: &'a TreeState,
        offset: usize,
    ) -> Option<(NodeRef<'a>, usize, usize)> {
        let place = self.place(state, offset)?;
        let starts = self.format_starts.get_or_init(|| {
            let mut starts = vec![0];
            for run in 1..self.runs.len() {
                let same = match (self.node(state, run), self.node(state, run - 1)) {
                    (Some(node), Some(before)) => same_format(&node, &before),
                    _ => false,
                };
                if !same {
                    starts.push(run);
                }
            }
            starts
        });
        let after = starts.partition_point(|start| *start <= place.run);
        let start = starts[after.checked_sub(1)?];
        let end = match starts.get(after) {
            Some(next) => self.runs[*next].usv_start,
            None => self.usv_len,
        };
        Some((
            self.node(state, place.run)?,
            self.runs[start].usv_start,
            end,
        ))
    }

    /// The node of the run that holds `offset`, as AccessKit takes the attributes of a
    /// character.
    pub(crate) fn run_at<'a>(&self, state: &'a TreeState, offset: usize) -> Option<NodeRef<'a>> {
        let place = self.place(state, offset)?;
        self.node(state, place.run)
    }
}
