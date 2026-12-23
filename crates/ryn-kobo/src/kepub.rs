//! A highlight's start and end are a span ID and an offset in that span, counted in UTF-16 units.

use std::ops::Range;

use ryn_formats::{BookText, ChapterText, carry_range, make_anchor};

use ryn_device::{Capture, DeviceAnnotation};

pub fn locate(
    chapter: &ChapterText,
    start: (&str, usize),
    end: (&str, usize),
    quote: &str,
) -> Option<Range<usize>> {
    let from = chapter.position_in_element(start.0, start.1)?;
    let to = chapter.position_in_element(end.0, end.1)?;
    if from > to {
        return None;
    }
    chapter.quote(from..to, quote)
}

fn decoded_entry(entry: &str) -> String {
    String::from_utf8_lossy(&ryn_parse::percent::decode_signed(entry)).into_owned()
}

pub(crate) fn chapter_path<'a>(book: &'a BookText, entry: &str) -> Option<&'a str> {
    book.chapter_path(entry)
        .or_else(|| book.chapter_path(&decoded_entry(entry)))
}

/// `html` is the chapter file of the book on the device.
pub fn capture(
    kepub: &BookText,
    library: Option<(&BookText, &str)>,
    annotation: &DeviceAnnotation,
    html: Option<&str>,
) -> Option<Capture> {
    let positions = match (&annotation.points, html) {
        (Some((start, end)), Some(html)) => {
            match ryn_formats::positions_for_points(html, &[start.as_str(), end.as_str()])[..] {
                [from, to] => Some((from, to)),
                _ => None,
            }
        }
        _ => None,
    };
    capture_at(kepub, library, annotation, positions)
}

pub type PointPositions = (Option<usize>, Option<usize>);

pub fn capture_at(
    kepub: &BookText,
    library: Option<(&BookText, &str)>,
    annotation: &DeviceAnnotation,
    positions: Option<PointPositions>,
) -> Option<Capture> {
    let entry = annotation.chapter_entry.as_deref()?;
    let kepub_path = chapter_path(kepub, entry)?;
    let kepub_chapter = kepub.chapter(kepub_path)?;
    let range = match (&annotation.points, positions) {
        (Some(_), Some((from, to))) => {
            let (from, to) = (from?, to?);
            (from <= to).then_some(())?;
            kepub_chapter.quote(from..to, &annotation.text)?
        }
        _ => {
            let (start, end) = (annotation.start.as_ref()?, annotation.end.as_ref()?);
            locate(
                kepub_chapter,
                (&start.0, start.1 as usize),
                (&end.0, end.1 as usize),
                &annotation.text,
            )?
        }
    };
    let anchored = library.and_then(|(library, hash)| {
        let place = |path| {
            let chapter = library.chapter(path)?;
            let carried = carry_range(kepub_chapter, chapter, range.clone())?;
            let exact = chapter.quote(carried, &annotation.text)?;
            let anchor = make_anchor(path, chapter, exact.clone(), hash);
            Some((library, path, exact, anchor))
        };
        match chapter_path(library, entry) {
            Some(path) if path == kepub_path => place(path),
            // The paths of two chapters can differ only in case, so the text decides first.
            named => library
                .chapter_by_text(kepub_chapter)
                .and_then(place)
                .or_else(|| named.and_then(place)),
        }
    });
    let (book, path, range) = match &anchored {
        Some((library, path, range, _)) => (*library, *path, range.clone()),
        None => (kepub, kepub_path, range),
    };
    Some(Capture {
        context: book.context(path, range.clone())?,
        location: book.location(path, range.start),
        anchor: anchored.map(|(_, _, _, anchor)| anchor),
    })
}

/// A chapter ID is `<book>!<OPF folder>!<file>`, maybe with a `#anchor`. The folder can be empty,
/// and a file name can hold `!`.
pub fn chapter_entry(book: &str, chapter_id: &str) -> Option<String> {
    let rest = chapter_id.strip_prefix(book)?.strip_prefix('!')?;
    let (folder, file) = rest.split_once('!')?;
    let file = file.split('#').next().unwrap_or(file);
    if file.is_empty() {
        return None;
    }
    Some(if folder.is_empty() {
        file.to_owned()
    } else {
        format!("{folder}/{file}")
    })
}

/// The path of the book can hold a `#`, and the chapter ID of a plain EPUB is `<book>#(<n>)<file>`:
/// neither `#` starts an anchor.
pub(crate) fn without_anchor<'a>(volume_id: &str, chapter_id: &'a str) -> &'a str {
    let after_book = chapter_id
        .strip_prefix(volume_id)
        .or_else(|| chapter_id.strip_prefix(volume_id.trim_start_matches("file://")))
        .unwrap_or(chapter_id);
    let rest = after_book.strip_prefix("#(").unwrap_or(after_book);
    let anchor = rest.find('#').map_or(0, |at| rest.len() - at);
    &chapter_id[..chapter_id.len() - anchor]
}

#[cfg(test)]
#[path = "kepub_tests.rs"]
mod tests;
