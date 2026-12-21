//! Measures the conversion of a PDF to EPUB 3 against a reference edition of the same
//! book, as section 5 of `docs/conversion/pdf.md` defines the measures:
//!
//! - Word error rate: the word-level edit distance of the converted text to the
//!   reference text, divided by the number of reference words.
//! - Paragraph-break F1: the F1 score of the paragraph breaks, after the word alignment
//!   maps the reference breaks onto the output.
//! - Heading recall: the share of the reference `h1`–`h3` headings whose words are in
//!   an output heading (`h1`–`h6`): more than half of the words of the heading are
//!   aligned with the same word, in any case and with any apostrophe, inside an output
//!   heading.
//! - TOC coverage: the share of the PDF outline entries that are in the output table of
//!   contents and point within 200 characters of the start of the destination's text.
//!   The destination's text is the first lines after the destination: on its page below
//!   its top (without a page number line), then on the next pages. An entry is covered
//!   if the first words of one of the first three lines start within 200 characters of
//!   where the output entry points.
//! - Image coverage: the share of the image XObjects drawn on the pages that are in the
//!   output, byte-identical for a JPEG, with the same pixels otherwise.
//!
//! The reference text and the converted text are the canonical texts between the
//! `*** START OF` and `*** END OF` lines of Project Gutenberg. If the output does not
//! have these lines, its whole text counts.

pub mod align;

use std::collections::{HashMap, HashSet};

use ryn_convert::inspect::{Structure, epub_structure};
use ryn_formats::pdf::{PdfDocument, PdfImage};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

/// A table-of-contents entry points to its destination if it is at most this many
/// characters away from the start of the destination's text.
pub const TOC_DISTANCE: usize = 200;
/// The number of words of a destination's text that must match.
const DESTINATION_WORDS: usize = 6;
const DESTINATION_LINES: usize = 3;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Measures {
    pub reference_words: usize,
    pub word_errors: usize,
    pub word_error_rate: f64,
    pub paragraph_f1: f64,
    /// `None` if the reference has no `h1`–`h3` heading in its text.
    pub heading_recall: Option<f64>,
    /// `None` if the PDF has no outline entry with a destination.
    pub toc_coverage: Option<f64>,
    /// `None` if the pages draw no image XObject.
    pub image_coverage: Option<f64>,
    pub headings: usize,
    pub toc_entries: usize,
    pub images: usize,
}

#[derive(Debug, Clone)]
struct Word {
    id: u32,
    start: usize,
}

/// A text split into words, with its paragraph breaks and headings as word indexes.
struct Words {
    words: Vec<Word>,
    /// Word indexes that start a paragraph (after the first word).
    breaks: Vec<usize>,
    /// For each word, whether it is in a heading of the levels that count.
    in_heading: Vec<bool>,
    headings: Vec<std::ops::Range<usize>>,
}

#[derive(Default)]
struct Interner {
    ids: HashMap<String, u32>,
}

impl Interner {
    fn id(&mut self, word: &str) -> u32 {
        let next = self.ids.len() as u32;
        *self.ids.entry(word.to_owned()).or_insert(next)
    }

    /// For each word, the number of its lowercase form with straight apostrophes: two
    /// words that differ only in case or in the apostrophe have the same number.
    fn folded(&self) -> Vec<u32> {
        let mut forms: HashMap<String, u32> = HashMap::new();
        let mut out = vec![0; self.ids.len()];
        let mut words: Vec<(&String, &u32)> = self.ids.iter().collect();
        words.sort_by_key(|(_, id)| **id);
        for (word, &id) in words {
            let next = forms.len() as u32;
            let form = word.to_lowercase().replace(['\u{2019}', '\u{2018}'], "'");
            out[id as usize] = *forms.entry(form).or_insert(next);
        }
        out
    }
}

/// The range of the text between the Project Gutenberg start and end lines, in
/// characters: after the `***` that closes the `*** START OF` line, up to the
/// `*** END OF` line. The space after the opening `***` is optional. `None` if the text
/// does not have both lines.
fn gutenberg_region(chars: &[char]) -> Option<std::ops::Range<usize>> {
    let text: String = chars.iter().collect();
    let marker = |word: &str, from: usize| -> Option<usize> {
        let mut at = from;
        while let Some(i) = text[at..].find(word) {
            let i = at + i;
            let before = text[..i].trim_end();
            if before.ends_with("***") {
                return Some(before.len() - 3);
            }
            at = i + word.len();
        }
        None
    };
    let start_mark = marker("START OF", 0)?;
    let after = start_mark + 3 + text[start_mark + 3..].find("START OF")? + "START OF".len();
    let start = text[after..].find("***").map(|i| after + i + 3)?;
    let end = marker("END OF", start)?;
    let to_chars = |byte: usize| text[..byte].chars().count();
    Some(to_chars(start)..to_chars(end))
}

/// Splits the canonical text of a book into words: Unicode word boundaries, each word
/// in NFC.
fn split_words(
    text: &[char],
    region: std::ops::Range<usize>,
    interner: &mut Interner,
) -> Vec<Word> {
    let slice: String = text[region.clone()].iter().collect();
    let mut char_index = region.start;
    let mut byte_cursor = 0;
    let mut out = Vec::new();
    for (byte, word) in slice.unicode_word_indices() {
        char_index += slice[byte_cursor..byte].chars().count();
        byte_cursor = byte;
        let normalized: String = word.nfc().collect();
        out.push(Word {
            id: interner.id(&normalized),
            start: char_index,
        });
    }
    out
}

fn words_of(
    structure: &Structure,
    region: std::ops::Range<usize>,
    levels: u8,
    interner: &mut Interner,
) -> Words {
    let chars: Vec<char> = structure.inspection.text.chars().collect();
    let words = split_words(&chars, region, interner);
    let index_at = |position: usize| words.partition_point(|w| w.start < position);
    let mut breaks: Vec<usize> = structure
        .breaks
        .iter()
        .map(|&b| index_at(b))
        .filter(|&i| i > 0 && i < words.len())
        .collect();
    breaks.dedup();
    let mut in_heading = vec![false; words.len()];
    let mut headings = Vec::new();
    for (level, range) in &structure.headings {
        if *level > levels {
            continue;
        }
        let (from, to) = (index_at(range.start), index_at(range.end));
        if from < to {
            for flag in &mut in_heading[from..to] {
                *flag = true;
            }
            headings.push(from..to);
        }
    }
    Words {
        words,
        breaks,
        in_heading,
        headings,
    }
}

#[derive(Debug, Clone)]
struct OutlineEntry {
    label: String,
    /// The first words of the first lines at the destination.
    lines: Vec<Vec<String>>,
}

/// An image that a page draws, as the measure compares it.
enum Expected {
    Jpeg(Vec<u8>),
    Pixels {
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    },
    /// The image does not decode: it counts, but nothing matches it.
    Unreadable,
}

/// The reference side of a book: the reference edition and what the PDF holds.
pub struct Reference {
    interner: Interner,
    words: Words,
    outline: Vec<OutlineEntry>,
    images: Vec<Expected>,
}

fn label_key(label: &str) -> String {
    label
        .nfc()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn word_key(word: &str) -> String {
    word.nfc().collect::<String>().to_lowercase()
}

fn to_rgba(width: u32, height: u32, channels: u8, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(width as usize * height as usize * 4);
    for p in data.chunks(usize::from(channels.max(1))) {
        match p.len() {
            1 => out.extend_from_slice(&[p[0], p[0], p[0], 255]),
            2 => out.extend_from_slice(&[p[0], p[0], p[0], p[1]]),
            3 => out.extend_from_slice(&[p[0], p[1], p[2], 255]),
            _ => out.extend_from_slice(&p[..4]),
        }
    }
    out
}

impl Reference {
    pub fn load(pdf: &[u8], reference_epub: &[u8]) -> Result<Reference, String> {
        let structure = epub_structure(reference_epub).map_err(|e| format!("reference: {e}"))?;
        let chars: Vec<char> = structure.inspection.text.chars().collect();
        let region = gutenberg_region(&chars).unwrap_or(0..chars.len());
        let mut interner = Interner::default();
        let words = words_of(&structure, region, 3, &mut interner);
        let document = PdfDocument::load(pdf).map_err(|e| format!("PDF: {e}"))?;
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let pages = document.pages(threads);

        let mut outline = Vec::new();
        let mut stack: Vec<_> = document.outline().into_iter().rev().collect();
        while let Some(item) = stack.pop() {
            stack.extend(item.children.iter().rev().cloned());
            let Some(destination) = &item.destination else {
                continue;
            };
            let Some(page) = pages.get(destination.page) else {
                continue;
            };
            let mut lines = destination_lines(&page.content, destination.top);
            let mut next = destination.page + 1;
            while lines.len() < DESTINATION_LINES
                && next < pages.len()
                && next <= destination.page + 2
            {
                lines.extend(destination_lines(&pages[next].content, None));
                lines.truncate(DESTINATION_LINES);
                next += 1;
            }
            outline.push(OutlineEntry {
                label: label_key(&item.title),
                lines,
            });
        }

        let mut images = Vec::new();
        let mut seen = HashSet::new();
        for page in &pages {
            for placed in &page.content.images {
                let ryn_formats::pdf::ImageSource::XObject(id) = placed.source else {
                    continue;
                };
                if !seen.insert(id) {
                    continue;
                }
                images.push(
                    match document
                        .image(page, &placed.source)
                        .map(PdfImage::into_pixels)
                    {
                        Ok(PdfImage::Jpeg { data, .. }) => Expected::Jpeg(data),
                        Ok(PdfImage::Pixels {
                            width,
                            height,
                            channels,
                            data,
                        }) => Expected::Pixels {
                            width,
                            height,
                            rgba: to_rgba(width, height, channels, &data),
                        },
                        // `into_pixels` leaves no indexed image.
                        Ok(PdfImage::Indexed { .. }) | Err(_) => Expected::Unreadable,
                    },
                );
            }
        }
        Ok(Reference {
            interner,
            words,
            outline,
            images,
        })
    }

    pub fn reference_words(&self) -> usize {
        self.words.words.len()
    }

    pub fn measure(&mut self, output_epub: &[u8]) -> Result<Measures, String> {
        let structure = epub_structure(output_epub).map_err(|e| format!("output: {e}"))?;
        let chars: Vec<char> = structure.inspection.text.chars().collect();
        let region = gutenberg_region(&chars).unwrap_or(0..chars.len());
        let output = words_of(&structure, region, 6, &mut self.interner);
        let reference = &self.words;
        let a: Vec<u32> = reference.words.iter().map(|w| w.id).collect();
        let b: Vec<u32> = output.words.iter().map(|w| w.id).collect();
        let alignment = align::align(&a, &b);

        // Paragraph breaks: a reference break maps to the output word of the first
        // aligned reference word at or after it.
        let mut next_aligned = vec![None; a.len() + 1];
        for i in (0..a.len()).rev() {
            next_aligned[i] = alignment.aligned(i).or(next_aligned[i + 1]);
        }
        let mut output_breaks: HashSet<usize> = output.breaks.iter().copied().collect();
        let mut hits = 0;
        for &i in &reference.breaks {
            if let Some(j) = next_aligned[i]
                && output_breaks.remove(&j)
            {
                hits += 1;
            }
        }
        let total = reference.breaks.len() + output.breaks.len();
        let paragraph_f1 = if total == 0 {
            1.0
        } else {
            2.0 * hits as f64 / total as f64
        };

        let folded = self.interner.folded();
        let mut recalled = 0;
        for heading in &reference.headings {
            let found = heading
                .clone()
                .filter(|&i| {
                    alignment.aligned(i).is_some_and(|j| {
                        output.in_heading[j] && folded[a[i] as usize] == folded[b[j] as usize]
                    })
                })
                .count();
            if found * 2 > heading.len() {
                recalled += 1;
            }
        }
        let heading_recall = (!reference.headings.is_empty())
            .then(|| recalled as f64 / reference.headings.len() as f64);

        // The table of contents, against the whole output text.
        let toc_coverage = (!self.outline.is_empty()).then(|| {
            let all: Vec<(String, usize)> = {
                let text: String = chars.iter().collect();
                let mut out = Vec::new();
                let mut char_index = 0;
                let mut cursor = 0;
                for (byte, word) in text.unicode_word_indices() {
                    char_index += text[cursor..byte].chars().count();
                    cursor = byte;
                    out.push((word_key(word), char_index));
                }
                out
            };
            let mut by_first: HashMap<&str, Vec<usize>> = HashMap::new();
            for (i, (w, _)) in all.iter().enumerate() {
                by_first.entry(w.as_str()).or_default().push(i);
            }
            let nav: Vec<(String, usize)> = structure
                .inspection
                .toc
                .iter()
                .map(|(label, position)| (label_key(label), *position))
                .collect();
            let mut used = vec![false; nav.len()];
            let mut last = 0;
            let mut covered = 0;
            for entry in &self.outline {
                let found = (last..nav.len())
                    .chain(0..last.min(nav.len()))
                    .find(|&k| !used[k] && nav[k].0 == entry.label);
                let Some(k) = found else {
                    if std::env::var_os("RYN_EVAL_DEBUG").is_some() {
                        eprintln!("TOC label not in nav: {:?}", entry.label);
                    }
                    continue;
                };
                used[k] = true;
                last = k + 1;
                let target = nav[k].1;
                let near = entry.lines.iter().any(|line| {
                    let Some(first) = line.first() else {
                        return false;
                    };
                    by_first.get(first.as_str()).is_some_and(|starts| {
                        starts.iter().any(|&s| {
                            all[s].1.abs_diff(target) <= TOC_DISTANCE
                                && line
                                    .iter()
                                    .enumerate()
                                    .all(|(o, w)| all.get(s + o).is_some_and(|(x, _)| x == w))
                        })
                    })
                });
                if near {
                    covered += 1;
                } else if std::env::var_os("RYN_EVAL_DEBUG").is_some() {
                    let at: String = chars
                        [target.min(chars.len())..(target + 120).min(chars.len())]
                        .iter()
                        .collect();
                    eprintln!(
                        "TOC miss: {:?} lines {:?} target text {:?}",
                        entry.label, entry.lines, at
                    );
                }
            }
            covered as f64 / self.outline.len() as f64
        });

        let image_coverage = (!self.images.is_empty()).then(|| {
            let jpegs: HashSet<&[u8]> = structure
                .inspection
                .images
                .iter()
                .map(Vec::as_slice)
                .collect();
            let mut decoded: HashMap<(u32, u32), Vec<Vec<u8>>> = HashMap::new();
            for bytes in &structure.inspection.images {
                if let Ok(img) = image::load_from_memory(bytes) {
                    let rgba = img.to_rgba8();
                    decoded
                        .entry((rgba.width(), rgba.height()))
                        .or_default()
                        .push(rgba.into_raw());
                }
            }
            let found = self
                .images
                .iter()
                .filter(|expected| match expected {
                    Expected::Jpeg(data) => jpegs.contains(data.as_slice()),
                    Expected::Pixels {
                        width,
                        height,
                        rgba,
                    } => decoded
                        .get(&(*width, *height))
                        .is_some_and(|list| list.iter().any(|o| o == rgba)),
                    Expected::Unreadable => false,
                })
                .count();
            found as f64 / self.images.len() as f64
        });

        Ok(Measures {
            reference_words: a.len(),
            word_errors: alignment.edits,
            word_error_rate: if a.is_empty() {
                0.0
            } else {
                alignment.edits as f64 / a.len() as f64
            },
            paragraph_f1,
            heading_recall,
            toc_coverage,
            image_coverage,
            headings: reference.headings.len(),
            toc_entries: self.outline.len(),
            images: self.images.len(),
        })
    }
}

/// The first words of the first lines at a destination: the lines of the page whose
/// baseline is at or below `top` (all lines without a top), from the top down.
/// A line of only digits or Roman numerals (a page number) is skipped.
fn destination_lines(
    content: &ryn_formats::pdf::PageContent,
    top: Option<f64>,
) -> Vec<Vec<String>> {
    let mut spans: Vec<&ryn_formats::pdf::TextSpan> =
        content.spans.iter().filter(|s| s.rotation == 0).collect();
    spans.sort_by(|a, b| {
        a.baseline
            .total_cmp(&b.baseline)
            .then(a.x0.total_cmp(&b.x0))
    });
    let mut lines: Vec<(f64, f64, Vec<&ryn_formats::pdf::TextSpan>)> = Vec::new();
    for span in spans {
        match lines.last_mut() {
            Some((baseline, size, line))
                if (span.baseline - *baseline).abs() < 0.5 * size.min(span.size) =>
            {
                line.push(span)
            }
            _ => lines.push((span.baseline, span.size, vec![span])),
        }
    }
    let mut out = Vec::new();
    for (baseline, _size, mut line) in lines {
        if let Some(top) = top
            && baseline < top - 1.0
        {
            continue;
        }
        line.sort_by(|a, b| a.x0.total_cmp(&b.x0));
        let text: String = line
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let words: Vec<String> = text
            .unicode_words()
            .map(word_key)
            .take(DESTINATION_WORDS)
            .collect();
        let page_number = words.len() == 1
            && words[0]
                .chars()
                .all(|c| c.is_ascii_digit() || "ivxlcdm".contains(c));
        if words.is_empty() || page_number {
            continue;
        }
        out.push(words);
        if out.len() == DESTINATION_LINES {
            break;
        }
    }
    out
}

/// A report of the word differences between the reference text and an output: the
/// most common substitutions, deletions, and insertions, and the largest differing
/// parts with their context. For finding the causes of word errors.
pub fn diff_report(
    reference_epub: &[u8],
    output_epub: &[u8],
    hunks: usize,
) -> Result<String, String> {
    use std::fmt::Write;
    let mut interner = Interner::default();
    type Read = (
        Vec<char>,
        Vec<Word>,
        Vec<usize>,
        Vec<std::ops::Range<usize>>,
        Vec<bool>,
    );
    let text_of = |epub: &[u8], interner: &mut Interner| -> Result<Read, String> {
        let structure = epub_structure(epub).map_err(|e| e.to_string())?;
        let chars: Vec<char> = structure.inspection.text.chars().collect();
        let region = gutenberg_region(&chars).unwrap_or(0..chars.len());
        let all = words_of(&structure, region.clone(), 6, interner);
        let top = words_of(&structure, region, 3, interner);
        Ok((chars, all.words, all.breaks, top.headings, all.in_heading))
    };
    let (rc, rw, rbreaks, rheadings, _) = text_of(reference_epub, &mut interner)?;
    let (oc, ow, obreaks, _, o_in_heading) = text_of(output_epub, &mut interner)?;
    let mut names: Vec<String> = vec![String::new(); interner.ids.len()];
    for (name, &id) in &interner.ids {
        names[id as usize] = name.clone();
    }
    let a: Vec<u32> = rw.iter().map(|w| w.id).collect();
    let b: Vec<u32> = ow.iter().map(|w| w.id).collect();
    let alignment = align::align(&a, &b);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "reference words {}, output words {}, edits {} ({:.2}%)",
        a.len(),
        b.len(),
        alignment.edits,
        100.0 * alignment.edits as f64 / a.len().max(1) as f64
    );
    let mut subs: HashMap<(u32, u32), usize> = HashMap::new();
    let mut dels: HashMap<u32, usize> = HashMap::new();
    let mut used = vec![false; b.len()];
    for (i, x) in alignment.reference.iter().enumerate() {
        match x {
            align::Aligned::Match(j) => used[*j] = true,
            align::Aligned::Substitute(j) => {
                used[*j] = true;
                *subs.entry((a[i], b[*j])).or_default() += 1;
            }
            align::Aligned::Delete => *dels.entry(a[i]).or_default() += 1,
        }
    }
    let mut ins: HashMap<u32, usize> = HashMap::new();
    for (j, u) in used.iter().enumerate() {
        if !u {
            *ins.entry(b[j]).or_default() += 1;
        }
    }
    let top = |m: &HashMap<u32, usize>| -> String {
        let mut v: Vec<(&u32, &usize)> = m.iter().collect();
        v.sort_by_key(|(w, n)| (std::cmp::Reverse(**n), **w));
        v.iter()
            .take(25)
            .map(|(w, n)| format!("{}×{n}", names[**w as usize]))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut sv: Vec<_> = subs.iter().collect();
    sv.sort_by_key(|((x, y), n)| (std::cmp::Reverse(**n), *x, *y));
    let _ = writeln!(
        out,
        "substitutions ({}): {}",
        subs.values().sum::<usize>(),
        sv.iter()
            .take(25)
            .map(|((x, y), n)| format!("{}→{}×{n}", names[*x as usize], names[*y as usize]))
            .collect::<Vec<_>>()
            .join(" ")
    );
    let _ = writeln!(
        out,
        "deletions ({}): {}",
        dels.values().sum::<usize>(),
        top(&dels)
    );
    let _ = writeln!(
        out,
        "insertions ({}): {}",
        ins.values().sum::<usize>(),
        top(&ins)
    );
    // The differing parts: runs of reference words that are not matched, with the
    // output words between the neighbouring matches.
    let mut parts: Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < a.len() {
        if alignment.matched(i).is_some() {
            i += 1;
            continue;
        }
        let start = i;
        while i < a.len() && alignment.matched(i).is_none() {
            i += 1;
        }
        let ob = if start == 0 {
            0
        } else {
            alignment.matched(start - 1).map_or(0, |j| j + 1)
        };
        let oe = if i < a.len() {
            alignment.matched(i).unwrap_or(b.len())
        } else {
            b.len()
        };
        parts.push((start, i, ob, oe.max(ob)));
    }
    for k in 1..a.len() {
        if let (Some(x), Some(y)) = (alignment.matched(k - 1), alignment.matched(k))
            && y > x + 1
        {
            parts.push((k, k, x + 1, y));
        }
    }
    parts.sort_by_key(|&(s, e, ob, oe)| std::cmp::Reverse((e - s) + (oe - ob)));
    let excerpt = |chars: &[char], words: &[Word], from: usize, to: usize| -> String {
        if words.is_empty() {
            return String::new();
        }
        let s = words[from.min(words.len() - 1)].start;
        let e = if to < words.len() {
            words[to].start
        } else {
            chars.len()
        };
        let text: String = chars[s.min(e)..e].iter().collect();
        if text.chars().count() > 300 {
            let head: String = text.chars().take(150).collect();
            let tail: String = text
                .chars()
                .rev()
                .take(100)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            format!("{head} … {tail}")
        } else {
            text
        }
    };
    let mut next_aligned = vec![None; a.len() + 1];
    for i in (0..a.len()).rev() {
        next_aligned[i] = alignment.aligned(i).or(next_aligned[i + 1]);
    }
    let out_set: HashSet<usize> = obreaks.iter().copied().collect();
    let mut hit: HashSet<usize> = HashSet::new();
    let mut missed = Vec::new();
    for &i in &rbreaks {
        match next_aligned[i] {
            Some(j) if out_set.contains(&j) && hit.insert(j) => {}
            _ => missed.push(i),
        }
    }
    let spurious: Vec<usize> = obreaks
        .iter()
        .copied()
        .filter(|j| !hit.contains(j))
        .collect();
    let _ = writeln!(
        out,
        "breaks: reference {}, output {}, matched {}, missed {}, spurious {}",
        rbreaks.len(),
        obreaks.len(),
        hit.len(),
        missed.len(),
        spurious.len()
    );
    let around = |chars: &[char], words: &[Word], i: usize| -> String {
        let from = i.saturating_sub(6);
        let to = (i + 6).min(words.len());
        if from >= to {
            return String::new();
        }
        let s = words[from].start;
        let m = words[i.min(words.len() - 1)].start;
        let e = if to < words.len() {
            words[to].start
        } else {
            chars.len()
        };
        let before: String = chars[s..m].iter().collect();
        let after: String = chars[m..e].iter().collect();
        format!("{}¶{}", before.replace('\n', " "), after.replace('\n', " "))
    };
    let step = |n: usize| (n / 12).max(1);
    for &i in missed.iter().step_by(step(missed.len())).take(12) {
        let _ = writeln!(out, "  missed:   {}", around(&rc, &rw, i));
    }
    for &j in spurious.iter().step_by(step(spurious.len())).take(12) {
        let _ = writeln!(out, "  spurious: {}", around(&oc, &ow, j));
    }
    let fold = interner.folded();
    let mut missed_headings = Vec::new();
    for heading in &rheadings {
        let found = heading
            .clone()
            .filter(|&i| {
                alignment
                    .aligned(i)
                    .is_some_and(|j| o_in_heading[j] && fold[a[i] as usize] == fold[b[j] as usize])
            })
            .count();
        if found * 2 <= heading.len() {
            missed_headings.push(heading.clone());
        }
    }
    let _ = writeln!(
        out,
        "headings: reference {}, missed {}",
        rheadings.len(),
        missed_headings.len()
    );
    for h in missed_headings
        .iter()
        .step_by((missed_headings.len() / 12).max(1))
        .take(12)
    {
        let text: String = rc[rw[h.start].start..if h.end < rw.len() {
            rw[h.end].start
        } else {
            rc.len()
        }]
            .iter()
            .collect();
        let out_at = alignment
            .matched(h.start)
            .map_or("(not matched)".to_owned(), |j| around(&oc, &ow, j));
        let _ = writeln!(
            out,
            "  missed heading: {:?} -> output: {}",
            text.trim(),
            out_at
        );
    }
    for &(s, e, ob, oe) in parts.iter().take(hunks) {
        let _ = writeln!(out, "--- reference words {s}..{e}, output words {ob}..{oe}");
        let _ = writeln!(
            out,
            "  ref: {}",
            excerpt(&rc, &rw, s.saturating_sub(3), (e + 3).min(rw.len()))
        );
        let _ = writeln!(
            out,
            "  out: {}",
            excerpt(&oc, &ow, ob.saturating_sub(3), (oe + 3).min(ow.len()))
        );
    }
    Ok(out)
}

pub fn measure(pdf: &[u8], reference_epub: &[u8], output_epub: &[u8]) -> Result<Measures, String> {
    Reference::load(pdf, reference_epub)?.measure(output_epub)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
