//! Reads the media overlays of an EPUB 3 (`docs/reading/listening.md`, "Listening in the reader"):
//! the SMIL file of each spine document, and the `par` elements in it. A `par` joins a fragment of
//! the text (`text src="chapter.xhtml#id"`) to a clip of an audio file (`audio src`, `clipBegin`,
//! `clipEnd`). Each `par`, in document order, is one part of the narration.
//!
//! The reader marks the text of the `par` that plays with its own mark, so it does not
//! read `media:active-class`, and a book needs no CSS class for the active text: the mark
//! keeps its contrast in each page colour and with Stronger contrast. It takes the length of
//! the narration from the clips, so it does not read `media:duration`.
//!
//! The fuzz targets are `overlay_parse_smil` and `overlay_read_media_overlays` of
//! `fuzz/ryn-formats`.

use std::ops::Range;
use std::path::Path;

use ryn_parse::percent;

use crate::markup::{Element, Node, parse_document};
use crate::meta::decode_text_file;
use crate::{ChapterText, FormatError, resolve_href};

/// The most clips that the media overlays of one book give. A long audiobook with a clip
/// for each phrase has about 50,000. The limit keeps crafted SMIL files from making a
/// long list (`docs/security.md`).
pub const MAX_CLIPS: usize = 200_000;

/// The largest SMIL file, after decompression. The SMIL file of a long chapter with a clip
/// for each phrase has about 1 MB (`docs/security.md`).
pub const MAX_SMIL_SIZE: u64 = 16 * 1024 * 1024;

/// The bytes that the reader of the media overlays reads over all the SMIL files of a
/// book. A book with a SMIL file for each of many short documents cannot make it read
/// gigabytes (`docs/security.md`).
pub const MAX_SMIL_READ: u64 = 256 * 1024 * 1024;

/// The latest time of a clip: 100 hours, in milliseconds. A later time is an error of the
/// file, and its `par` is left out.
pub const MAX_CLOCK_MS: u64 = 100 * 3_600_000;

/// One `par` of a SMIL file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    /// The full path of the text document in the archive.
    pub document: String,
    /// The ID of the element of the text, percent-decoded.
    pub fragment: String,
    /// The full path of the audio file in the archive.
    pub audio: String,
    /// The start of the clip in the audio file, in milliseconds.
    pub begin: u64,
    /// The end of the clip in milliseconds. `None`: the end of the audio file.
    pub end: Option<u64>,
}

/// A clip on the canonical text of its chapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedClip {
    /// The canonical range of the element of the clip.
    pub range: Range<usize>,
    pub audio: String,
    pub begin: u64,
    pub end: Option<u64>,
}

/// The media overlays of the EPUB file at `path`: the clips of the SMIL file of each spine
/// document, in spine order. A book without media overlays gives no clips.
pub fn read_media_overlays(path: &Path) -> Result<Vec<Clip>, FormatError> {
    crate::epub::Book::open(path)?.media_overlays()
}

impl crate::epub::Book {
    /// The clips of the media overlays of the book, in spine order: each SMIL file once.
    /// An overlay that names an item that is not a SMIL file, or a file that the archive
    /// does not have, is left out.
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

/// The clips of the SMIL file `xml` at the path `smil_path` of the archive, in document
/// order. A `par` without a text fragment or an audio file of the book, or with a bad time,
/// is left out. At most [`MAX_CLIPS`].
pub fn parse_smil(xml: &str, smil_path: &str) -> Vec<Clip> {
    let mut clips = Vec::new();
    parse_smil_into(xml, smil_path, &mut clips, MAX_CLIPS);
    clips
}

/// [`parse_smil`] into `clips`, until `clips` holds `limit` clips.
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

/// The child element of `par` with the local name `name`.
fn child<'e>(par: &'e Element, name: &str) -> Option<&'e Element> {
    par.children.iter().find_map(|node| match node {
        Node::Element(e) if e.name == name => Some(e),
        _ => None,
    })
}

/// True for an href with a URL scheme, for example `https:`: a file outside the book.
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
    // The markup parser gives attribute names in lowercase: `clipBegin` is `clipbegin`.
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

/// A SMIL clock value in milliseconds: a full clock ("0:00:01.5"), a partial clock
/// ("02:30.5"), or a timecount ("4.2s", "300ms", "1.5min", "2h", "4.2"). The fraction
/// counts to the millisecond. `None` for a bad value or a value past [`MAX_CLOCK_MS`].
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

/// The value of a run of ASCII digits.
fn whole(digits: &str) -> Option<u64> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// `number` ("12", "1.5") times `unit`, with the fraction cut to whole units.
fn scaled(number: &str, unit: u64) -> Option<u64> {
    let (int, fraction) = number.split_once('.').unwrap_or((number, ""));
    let int = whole(int)?;
    let mut value = int.checked_mul(unit)?;
    if number.contains('.') {
        if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        // Nine digits are more than a millisecond needs, and do not overflow.
        let digits = &fraction[..fraction.len().min(9)];
        let scale = 10u64.pow(digits.len() as u32);
        let part: u64 = digits.parse().ok()?;
        value = value.checked_add(part.checked_mul(unit)? / scale)?;
    }
    Some(value)
}

/// The clips of one chapter on its canonical text, in their order. A clip whose element
/// the chapter does not have (or has twice), whose element has no text, or that starts
/// before the end of the clip before it, is left out: the narration follows the text.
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
