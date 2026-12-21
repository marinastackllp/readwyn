//! Highlight positions from a KEPUB.
//!
//! Kobo's KEPUB conversion wraps each sentence fragment in `<span class="koboSpan"
//! id="kobo.<paragraph>.<fragment>">`. A highlight's start and end are a span ID and an
//! offset in that span, counted in UTF-16 units. The span ID names one element, so the
//! location is exact; nothing is searched. The text at the location must equal the
//! highlight text that the device stored, or the highlight gets nothing.
//!
//! The position is then carried to the library's EPUB, because a reader opens that file.
//! Both files have the same canonical text (see [`ryn_formats::ChapterText`]), so the
//! offsets carry over; the EPUB's text at them must again equal the highlight text.

use std::ops::Range;

use ryn_formats::{BookText, ChapterText, carry_range, make_anchor};

use ryn_device::{Capture, DeviceAnnotation};

/// The range of a highlight in a KEPUB chapter, from its start and end span and offset.
/// `None` unless the text there equals `quote`.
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

/// The text of a chapter entry that the device percent-encoded. An escape can have a sign
/// before one digit, and a broken escape stays.
fn decoded_entry(entry: &str) -> String {
    String::from_utf8_lossy(&ryn_parse::percent::decode_signed(entry)).into_owned()
}

/// The path of a chapter in a book: as the device names it, or percent-decoded.
fn chapter_path<'a>(book: &'a BookText, entry: &str) -> Option<&'a str> {
    book.chapter_path(entry)
        .or_else(|| book.chapter_path(&decoded_entry(entry)))
}

/// The capture of one highlight. The context, footnotes, and page come from the library's
/// EPUB if the highlight is anchored there, and from the KEPUB otherwise. `library` is the
/// library's EPUB with its content hash.
///
/// For a highlight in an EPUB (not a KEPUB), the positions are points, and `html` is the
/// chapter file as the book on the device has it.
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

/// The canonical-text positions of the start and the end point of a highlight in an EPUB
/// chapter ([`ryn_formats::positions_for_points`]). `None` for a point that names no text.
pub type PointPositions = (Option<usize>, Option<usize>);

/// [`capture`] with the positions of the points of a highlight in an EPUB, worked out
/// before: a book names one chapter in many highlights, and the positions of all of them
/// come from one walk of the chapter file.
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
        // The chapter of the same path, else (another edition) the chapter with the same
        // text; the offsets then carry over only through the text that both share at
        // their start or at their end.
        let path =
            chapter_path(library, entry).or_else(|| library.chapter_by_text(kepub_chapter))?;
        let chapter = library.chapter(path)?;
        let carried = carry_range(kepub_chapter, chapter, range.clone())?;
        let exact = chapter.quote(carried, &annotation.text)?;
        let anchor = make_anchor(path, chapter, exact.clone(), hash);
        Some((library, path, exact, anchor))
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

/// The file in the KEPUB that a chapter ID names. A chapter ID reads
/// `<book>!<OPF folder>!<file relative to that folder>`, maybe with a `#anchor`. The
/// folder can be empty, and a file name can hold `!`.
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

#[cfg(test)]
#[path = "kepub_tests.rs"]
mod tests;
