//! A highlight's start and end are a span ID and an offset in that span, counted in UTF-16 units.

use std::collections::HashMap;
use std::ops::Range;

use ryn_formats::{BookText, ChapterText, carry_range, make_anchor};

use ryn_device::{Capture, DeviceAnnotation, FileHeadings};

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
    let mut headings = PlacedHeadings::default();
    capture_at(kepub, library, annotation, positions, &mut headings)
}

/// The places of the headings of each file, so that many highlights of one file place them once.
/// Use one value for one book only.
#[derive(Default)]
pub struct PlacedHeadings(HashMap<String, Vec<(usize, usize)>>);

impl PlacedHeadings {
    /// A heading whose anchor is not in the file is at the start of the file, as in the contents of
    /// the reader.
    fn title(
        &mut self,
        (path, chapter): (&str, &ChapterText),
        of_file: &FileHeadings,
        start: usize,
    ) -> Option<String> {
        if !self.0.contains_key(path) {
            let place = |anchor: &str| {
                let found = chapter.element(anchor);
                found.or_else(|| chapter.element(&decoded_entry(anchor)))
            };
            let of_anchor = |anchor: &String| place(anchor).map(|range| range.start);
            let mut placed: Vec<(usize, usize)> = (of_file.headings.iter().enumerate())
                .map(|(at, h)| (h.anchor.as_ref().and_then(of_anchor).unwrap_or(0), at))
                .collect();
            placed.sort_unstable();
            self.0.insert(path.to_owned(), placed);
        }
        let placed = self.0.get(path)?;
        let after = placed.partition_point(|(place, _)| *place <= start);
        match after.checked_sub(1).and_then(|last| placed.get(last)) {
            Some((_, at)) => of_file.headings.get(*at).map(|h| h.title.clone()),
            None => of_file.before.clone(),
        }
    }
}

pub type PointPositions = (Option<usize>, Option<usize>);

pub fn capture_at(
    kepub: &BookText,
    library: Option<(&BookText, &str)>,
    annotation: &DeviceAnnotation,
    positions: Option<PointPositions>,
    headings: &mut PlacedHeadings,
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
    let chapter_title = annotation
        .headings
        .as_ref()
        .and_then(|of_file| headings.title((kepub_path, kepub_chapter), of_file, range.start));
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
        chapter_title,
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
