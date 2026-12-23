//! Does not read `media:active-class`: the mark of the reader keeps its contrast in each page
//! colour. The clips give the length, so it does not read `media:duration`.

use std::ops::Range;
use std::path::Path;

use ryn_parse::percent;

use crate::markup::{Element, Node, parse_document};
use crate::meta::decode_text_file;
use crate::{ChapterText, FormatError, resolve_href};

/// A long audiobook with a clip for each phrase has about 50,000.
pub const MAX_CLIPS: usize = 200_000;

/// After decompression. The SMIL file of a long chapter with a clip for each phrase has about 1 MB.
pub const MAX_SMIL_SIZE: u64 = 16 * 1024 * 1024;

/// Over all the SMIL files of a book, so that many files cannot make the reader read gigabytes.
pub const MAX_SMIL_READ: u64 = 256 * 1024 * 1024;

/// 100 hours. A `par` with a later time is left out.
pub const MAX_CLOCK_MS: u64 = 100 * 3_600_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    pub document: String,
    pub fragment: String,
    pub audio: String,
    /// In milliseconds.
    pub begin: u64,
    /// In milliseconds. `None` is the end of the audio file.
    pub end: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedClip {
    pub range: Range<usize>,
    pub audio: String,
    pub begin: u64,
    pub end: Option<u64>,
}

pub fn read_media_overlays(path: &Path) -> Result<Vec<Clip>, FormatError> {
    crate::epub::Book::open(path)?.media_overlays()
}

impl crate::epub::Book {
    pub fn media_overlays(&mut self) -> Result<Vec<Clip>, FormatError> {
        self.media_overlays_limited(MAX_CLIPS)
    }

    pub(crate) fn media_overlays_limited(
        &mut self,
        limit: usize,
    ) -> Result<Vec<Clip>, FormatError> {
        let mut clips = Vec::new();
        let mut read = 0u64;
        let mut seen = std::collections::HashSet::new();
        for smil in self.overlay_files() {
            if clips.len() >= limit {
                break;
            }
            if !seen.insert(smil.clone()) {
                continue;
            }
            let Some(bytes) = self.read_entry_limited(&smil, MAX_SMIL_SIZE)? else {
                continue;
            };
            read = read.saturating_add(bytes.len() as u64);
            if read > MAX_SMIL_READ {
                return Err(FormatError::Unsupported(format!(
                    // Not UI text: an error of the reader of the file format, for developers.
                    "the media overlays are larger than {MAX_SMIL_READ} bytes"
                )));
            }
            parse_smil_into(&decode_text_file(&bytes), &smil, &mut clips, limit);
        }
        Ok(clips)
    }
}

pub fn parse_smil(xml: &str, smil_path: &str) -> Vec<Clip> {
    let mut clips = Vec::new();
    parse_smil_into(xml, smil_path, &mut clips, MAX_CLIPS);
    clips
}

pub(crate) fn parse_smil_into(xml: &str, smil_path: &str, clips: &mut Vec<Clip>, limit: usize) {
    let base = match smil_path.rfind('/') {
        Some(i) => &smil_path[..=i],
        None => "",
    };
    let root = parse_document(xml);
    for par in root.descendants().into_iter().filter(|e| e.name == "par") {
        if clips.len() >= limit {
            return;
        }
        if let Some(clip) = clip_of(par, base) {
            clips.push(clip);
        }
    }
}

fn child<'e>(par: &'e Element, name: &str) -> Option<&'e Element> {
    par.children.iter().find_map(|node| match node {
        Node::Element(e) if e.name == name => Some(e),
        _ => None,
    })
}

fn outside(href: &str) -> bool {
    href.split(['/', '#', '?'])
        .next()
        .is_some_and(|first| first.contains(':'))
}

fn clip_of(par: &Element, base: &str) -> Option<Clip> {
    let text = child(par, "text")?.attr("src")?.trim();
    let (document, fragment) = text.split_once('#')?;
    let fragment = percent::decode(fragment);
    if document.is_empty() || fragment.is_empty() || outside(document) {
        return None;
    }
    let audio = child(par, "audio")?;
    let source = audio.attr("src")?.trim();
    if source.is_empty() || outside(source) {
        return None;
    }
    let begin = match audio.attr("clipbegin") {
        Some(value) => clock_value(value)?,
        None => 0,
    };
    let end = match audio.attr("clipend") {
        Some(value) => {
            let end = clock_value(value)?;
            if end <= begin {
                return None;
            }
            Some(end)
        }
        None => None,
    };
    Some(Clip {
        document: resolve_href(base, document),
        fragment,
        audio: resolve_href(base, source),
        begin,
        end,
    })
}

pub fn clock_value(text: &str) -> Option<u64> {
    let text = text.trim();
    let ms = if text.contains(':') {
        let parts: Vec<&str> = text.split(':').collect();
        let (hours, minutes, seconds) = match parts.as_slice() {
            [h, m, s] => (whole(h)?, whole(m)?, *s),
            [m, s] => (0, whole(m)?, *s),
            _ => return None,
        };
        let seconds = scaled(seconds, 1_000)?;
        if minutes >= 60 || seconds >= 60_000 {
            return None;
        }
        hours
            .checked_mul(3_600_000)?
            .checked_add(minutes * 60_000)?
            .checked_add(seconds)?
    } else {
        let (number, unit) = match text.find(|c: char| c.is_ascii_alphabetic()) {
            Some(i) => text.split_at(i),
            None => (text, "s"),
        };
        let unit = match unit {
            "h" => 3_600_000,
            "min" => 60_000,
            "s" => 1_000,
            "ms" => 1,
            _ => return None,
        };
        scaled(number, unit)?
    };
    (ms <= MAX_CLOCK_MS).then_some(ms)
}

fn whole(digits: &str) -> Option<u64> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn scaled(number: &str, unit: u64) -> Option<u64> {
    let (int, fraction) = number.split_once('.').unwrap_or((number, ""));
    let int = whole(int)?;
    let mut value = int.checked_mul(unit)?;
    if number.contains('.') {
        if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let digits = &fraction[..fraction.len().min(9)];
        let scale = 10u64.pow(digits.len() as u32);
        let part: u64 = digits.parse().ok()?;
        value = value.checked_add(part.checked_mul(unit)? / scale)?;
    }
    Some(value)
}

pub fn place_clips<'c>(
    clips: impl IntoIterator<Item = &'c Clip>,
    chapter: &ChapterText,
) -> Vec<PlacedClip> {
    let mut placed: Vec<PlacedClip> = Vec::new();
    for clip in clips {
        let Some(range) = chapter.element(&clip.fragment) else {
            continue;
        };
        if range.is_empty() || placed.last().is_some_and(|p| range.start < p.range.end) {
            continue;
        }
        placed.push(PlacedClip {
            range,
            audio: clip.audio.clone(),
            begin: clip.begin,
            end: clip.end,
        });
    }
    placed
}

#[cfg(test)]
#[path = "overlay_tests.rs"]
mod tests;
