use ryn_api::{ApiError, ApiResult, BookId, BookMatch, BookSearch, LibraryId, MatchContext};
use ryn_reader::ReaderDoc;

use crate::ReadingHost;

pub(crate) const CONTEXT: usize = 40;

/// The most matches of one call of `match_contexts`: the server holds the reply in memory at once.
pub(crate) const MAX_CONTEXTS: usize = 4096;

/// The most characters of the text of one match. The matches come from the client: a match of a
/// whole chapter would copy the chapter each time.
pub(crate) const MAX_MATCH_CHARS: u32 = 1024;

struct ShownText<'a> {
    chars: std::borrow::Cow<'a, [char]>,
    /// The canonical-text position of each character. Empty if the markup hides no text: each
    /// position is then the canonical one.
    positions: Vec<u32>,
}

impl<'a> ShownText<'a> {
    fn of(doc: &'a ReaderDoc, index: usize) -> ShownText<'a> {
        let Some(text) = doc.chapter_text(index) else {
            return ShownText {
                chars: std::borrow::Cow::Borrowed(&[]),
                positions: Vec::new(),
            };
        };
        match text.shown_chars() {
            Some(shown) => ShownText {
                chars: shown.iter().map(|(_, c)| *c).collect(),
                positions: shown.iter().map(|(p, _)| *p as u32).collect(),
            },
            None => ShownText {
                chars: std::borrow::Cow::Borrowed(text.chars()),
                positions: Vec::new(),
            },
        }
    }

    fn canonical(&self, start: u32, end: u32) -> (u32, u32) {
        if self.positions.is_empty() {
            return (start, end);
        }
        let at = |i: u32| self.positions.get(i as usize).copied();
        let first = at(start).unwrap_or(u32::MAX);
        let last = end
            .checked_sub(1)
            .and_then(at)
            .map_or(first, |p| p.saturating_add(1));
        (first, last.max(first))
    }

    fn shown(&self, position: u32) -> u32 {
        if self.positions.is_empty() {
            position
        } else {
            self.positions.partition_point(|p| *p < position) as u32
        }
    }
}

struct ShownFormula {
    range: std::ops::Range<u32>,
    index: usize,
    /// `None`: not made yet. `Some(None)`: the formula keeps its text.
    words: Option<Option<String>>,
}

struct SpokenText<'a> {
    text: ShownText<'a>,
    chapter: Option<&'a ryn_formats::ChapterText>,
    /// In order, without overlap.
    formulas: Vec<ShownFormula>,
}

fn formula_words(description: Option<&str>, mathml: &str) -> Option<String> {
    description
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(str::to_owned)
        .or_else(|| ryn_api::math::parse(mathml).ok().map(|f| f.words()))
        .filter(|w| !w.trim().is_empty())
}

impl<'a> SpokenText<'a> {
    fn of(doc: &'a ReaderDoc, index: usize) -> SpokenText<'a> {
        let text = ShownText::of(doc, index);
        let chapter = doc.chapter_text(index);
        let shown = |p: usize| text.shown(u32::try_from(p).unwrap_or(u32::MAX));
        let formulas = chapter
            .map(|c| {
                c.formulas()
                    .iter()
                    .enumerate()
                    .filter_map(|(i, f)| {
                        let range = shown(f.range.start)..shown(f.range.end);
                        (range.start < range.end).then_some(ShownFormula {
                            range,
                            index: i,
                            words: None,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        SpokenText {
            text,
            chapter,
            formulas,
        }
    }

    fn len(&self) -> u32 {
        u32::try_from(self.text.chars.len()).unwrap_or(u32::MAX)
    }

    fn formula_at(&self, at: u32) -> Option<usize> {
        let i = self.formulas.partition_point(|f| f.range.end <= at);
        self.formulas
            .get(i)
            .filter(|f| f.range.start <= at)
            .map(|_| i)
    }

    fn formula_chars(&mut self, at: usize, from_end: bool, limit: usize) -> Vec<char> {
        let chapter = self.chapter;
        let Some(formula) = self.formulas.get_mut(at) else {
            return Vec::new();
        };
        let index = formula.index;
        let words = formula.words.get_or_insert_with(|| {
            chapter
                .and_then(|c| c.formulas().get(index))
                .and_then(|f| formula_words(f.description.as_deref(), &f.mathml))
        });
        match words {
            Some(words) if from_end => {
                let mut chars: Vec<char> = words.chars().rev().take(limit).collect();
                chars.reverse();
                chars
            }
            Some(words) => words.chars().take(limit).collect(),
            None => {
                let shown = self
                    .text
                    .chars
                    .get(formula.range.start as usize..formula.range.end as usize)
                    .unwrap_or_default();
                let skip = if from_end {
                    shown.len().saturating_sub(limit)
                } else {
                    0
                };
                shown.iter().skip(skip).take(limit).copied().collect()
            }
        }
    }

    fn push_forward(&mut self, out: &mut Vec<char>, from: u32, to: u32, cap: usize) {
        let mut at = from;
        while at < to && out.len() < cap {
            match self.formula_at(at) {
                Some(f) => {
                    let chars = self.formula_chars(f, false, cap - out.len());
                    out.extend(chars);
                    at = self.formulas[f].range.end;
                }
                None => {
                    if let Some(&c) = self.text.chars.get(at as usize) {
                        out.push(c);
                    }
                    at += 1;
                }
            }
        }
    }

    fn push_backward(&mut self, out: &mut Vec<char>, floor: u32, from: u32, cap: usize) {
        let mut at = from.min(self.len());
        while at > floor && out.len() < cap {
            match self.formula_at(at - 1) {
                Some(f) => {
                    let chars = self.formula_chars(f, true, cap - out.len());
                    out.extend(chars.iter().rev());
                    at = self.formulas[f].range.start;
                }
                None => {
                    if let Some(&c) = self.text.chars.get(at as usize - 1) {
                        out.push(c);
                    }
                    at -= 1;
                }
            }
        }
    }

    /// The context of a match stays in its blocks: else the context at the start of a chapter
    /// starts with the end of the table of contents.
    fn blocks_of(
        &self,
        canonical: std::ops::Range<usize>,
        shown: std::ops::Range<u32>,
    ) -> (u32, u32) {
        let len = self.len();
        let Some(chapter) = self.chapter else {
            return (0, len);
        };
        let no_note = |_: &ryn_formats::Link| -> Option<String> { None };
        let context = chapter.context(canonical, &no_note);
        let count = |text: &str| u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
        let floor = context.before.rfind('\n').map_or(0, |i| {
            shown.start.saturating_sub(count(&context.before[i + 1..]))
        });
        let ceiling = context.after.find('\n').map_or(len, |i| {
            shown
                .end
                .saturating_add(count(&context.after[..i]))
                .min(len)
        });
        (floor.min(shown.start), ceiling.max(shown.end.min(len)))
    }

    /// One character more than [`CONTEXT`] on each side: the snippet then puts "…" at the same
    /// sides as on the whole blocks.
    fn snippet(&mut self, start: u32, end: u32, floor: u32, ceiling: u32) -> ryn_search::Snippet {
        let len = self.len().min(ceiling);
        let mut end = end.min(len);
        let mut start = start.min(end);
        if let Some(f) = self.formula_at(start) {
            start = self.formulas[f].range.start;
        }
        if end > start
            && let Some(f) = self.formula_at(end - 1)
        {
            end = end.max(self.formulas[f].range.end);
        }
        let max_text = MAX_MATCH_CHARS as usize;
        let mut spoken = Vec::new();
        self.push_backward(&mut spoken, floor, start, CONTEXT + 1);
        spoken.reverse();
        let text_start = spoken.len();
        let mut forward = Vec::new();
        self.push_forward(&mut forward, start, end, max_text + CONTEXT + 1);
        let text_len = forward.len().min(max_text);
        self.push_forward(&mut forward, end, len, text_len + CONTEXT + 1);
        spoken.extend(forward);
        let at = |i: usize| u32::try_from(i).unwrap_or(u32::MAX);
        ryn_search::snippet(&spoken, at(text_start), at(text_start + text_len), CONTEXT)
    }
}

impl dyn ReadingHost + '_ {
    pub fn search_in_book(
        &self,
        library: &LibraryId,
        book: BookId,
        query: &str,
    ) -> ApiResult<BookSearch> {
        if ryn_search::query_chars(query).is_empty() {
            return Ok(search_doc_empty(query));
        }
        let (doc, _) = self.open_doc(library, book)?;
        let doc = doc.lock();
        Ok(search_doc(&doc, query))
    }

    pub fn contexts_in_book(
        &self,
        library: &LibraryId,
        book: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        if matches.is_empty() {
            return Ok(Vec::new());
        }
        check_contexts(matches)?;
        let (doc, _) = self.open_doc(library, book)?;
        let doc = doc.lock();
        contexts_in_doc(&doc, matches)
    }
}

fn search_doc_empty(query: &str) -> BookSearch {
    BookSearch {
        query: query.to_owned(),
        matches: Vec::new(),
    }
}

pub(crate) fn search_doc(doc: &ReaderDoc, query: &str) -> BookSearch {
    let folded = ryn_search::query_chars(query);
    let mut result = search_doc_empty(query);
    if folded.is_empty() {
        return result;
    }
    for index in 0..doc.chapters().len() {
        let text = ShownText::of(doc, index);
        result.matches.extend(
            ryn_search::find(&[&text.chars[..]], &folded)
                .into_iter()
                .map(|m| {
                    let (start, end) = text.canonical(m.start, m.end);
                    BookMatch {
                        chapter: index as u32,
                        start,
                        end,
                    }
                }),
        );
    }
    result
}

fn check_contexts(matches: &[BookMatch]) -> ApiResult<()> {
    if matches.len() > MAX_CONTEXTS {
        return Err(ApiError::invalid(format!(
            // Not UI text: an error for developers: a limit of the call.
            "The context of {} matches was asked at once; the most is {MAX_CONTEXTS}.",
            matches.len()
        )));
    }
    Ok(())
}

pub(crate) fn contexts_in_doc(
    doc: &ReaderDoc,
    matches: &[BookMatch],
) -> ApiResult<Vec<MatchContext>> {
    check_contexts(matches)?;
    let count = doc.chapters().len();
    let mut starts = Vec::with_capacity(count);
    let mut total = 0u64;
    // Each chapter counts one more character, as in `ryn_formats::BookText`.
    for index in 0..count {
        starts.push(total);
        total += doc.chapter_text(index).map_or(0, |t| t.len()) as u64 + 1;
    }
    let mut texts: Vec<Option<SpokenText>> = (0..count).map(|_| None).collect();
    let toc = doc.toc();
    Ok(matches
        .iter()
        .map(|m| {
            let end = m.end.min(m.start.saturating_add(MAX_MATCH_CHARS));
            let snippet = match texts.get_mut(m.chapter as usize) {
                Some(slot) => {
                    let text = slot.get_or_insert_with(|| SpokenText::of(doc, m.chapter as usize));
                    let (start, end) = (text.text.shown(m.start), text.text.shown(end));
                    let (floor, ceiling) =
                        text.blocks_of(m.start as usize..end as usize, start..end);
                    text.snippet(start, end, floor, ceiling)
                }
                None => ryn_search::Snippet::default(),
            };
            let entry = ryn_api::toc::current_entry(toc, m.chapter, m.start);
            let place = starts.get(m.chapter as usize).copied().unwrap_or(0) + m.start as u64;
            MatchContext {
                before: snippet.before,
                text: snippet.text,
                after: snippet.after,
                chapter_title: entry.map(|e| toc[e].title.clone()),
                percent: if total == 0 {
                    0.0
                } else {
                    (place as f64 * 100.0 / total as f64) as f32
                },
            }
        })
        .collect())
}

#[cfg(test)]
#[path = "search_formulas_tests.rs"]
mod search_formulas_tests;
