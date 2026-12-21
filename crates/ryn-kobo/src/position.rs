//! Places a library highlight in a book file on the Kobo, as a new `Bookmark` row.
//!
//! The highlight's anchor is a range of the library EPUB's canonical text. The range
//! carries to the book file on the device, which has the same canonical text if it
//! is the KEPUB or the EPUB of the library EPUB. For a KEPUB, the start and end become a
//! `koboSpan` and an offset in it, the reverse of the conversion that reads Kobo
//! highlights. For an EPUB, they become `point(...)` positions (see
//! `ryn_formats::point_for`). Each position is converted back and must give the same
//! range, or the highlight is not written.
//!
//! The device studied holds KEPUB books only. The EPUB form comes from a public report of
//! `Bookmark` rows ([MobileRead forum thread 358401][thread]):
//! `StartContainerPath` reads `epub/text/endnotes-2.xhtml#point(/1/4/2/4/38/1:6)`. For
//! `StartOffset` and `EndOffset` of an EPUB row, Readwyn writes the offset of the point.
//! The report does not show these columns, and no device with an EPUB highlight has
//! confirmed the row.
//!
//! [thread]: https://www.mobileread.com/forums/showthread.php?t=358401

use ryn_text::text;
use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;

use ryn_api::{Annotation, AnnotationKind};
use ryn_device::DeviceBook;
use ryn_device::files::FileFinder;
use ryn_formats::{
    BookText, ChapterText, Epub, carry_range, place_in_group, points_for, positions_for_points,
};

use crate::write::NewBookmark;
use crate::{KoboDevice, kepub};

/// The book files of one book: on the device and in the library.
pub struct Placer<'a> {
    device: &'a KoboDevice,
    book: &'a DeviceBook,
    device_text: BookText,
    device_epub: Option<Epub>,
    library: BookText,
    /// The content hashes of the library book's file group.
    library_hashes: Vec<String>,
    kepub: bool,
    /// The ends of highlights in an EPUB that [`Placer::prepare`] worked out, by ID.
    prepared: HashMap<String, Prepared>,
}

/// True if the device path `relative` names a place below the storage: it has no empty
/// part (an absolute path starts with one) and no `..` part.
fn stays_on_storage(relative: &str) -> bool {
    !ryn_device::files::has_windows_syntax(relative)
        && !relative
            .split('/')
            .any(|part| part.is_empty() || part == "..")
}

/// The Kobo container path of a span: `span#kobo\.12\.3`.
fn span_container(id: &str) -> String {
    format!("span#{}", id.replace('.', "\\."))
}

/// The start and the end of a highlight on the device: a container path and its offset.
type Ends = ((String, u32), (String, u32));

/// The place of a library highlight in the book on the device: the path of the chapter,
/// and the exact range of the highlight text in it.
struct Spot {
    path: String,
    exact: Range<usize>,
}

/// The ends of a highlight in an EPUB that [`Placer::prepare`] worked out, with the place
/// that they belong to.
struct Prepared {
    path: String,
    exact: Range<usize>,
    ends: Result<Ends, String>,
}

/// The `point(...)` ends of each of `ranges` in the chapter `path` of the EPUB `epub` on
/// the device. The chapter file is read once, and all the points come from one walk of
/// it. Each point is converted back and must give its range.
fn epub_ends(
    epub: Option<&mut Epub>,
    path: &str,
    ranges: &[Range<usize>],
) -> Vec<Result<Ends, String>> {
    let html = epub
        // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
        .ok_or_else(|| "no EPUB".to_owned())
        .and_then(|epub| {
            epub.read_entry(path)
                .map_err(|e| e.to_string())?
                // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
                .ok_or_else(|| "the chapter file is missing".to_owned())
        })
        .map(|bytes| ryn_formats::decode_text_file(&bytes));
    let html = match html {
        Ok(html) => html,
        Err(reason) => return vec![Err(reason); ranges.len()],
    };
    let requests: Vec<(usize, bool)> = ranges
        .iter()
        .flat_map(|range| [(range.start, false), (range.end, true)])
        .collect();
    let points = points_for(&html, &requests);
    let texts: Vec<&str> = points
        .iter()
        .map(|point| point.as_deref().unwrap_or_default())
        .collect();
    let back = positions_for_points(&html, &texts);
    let offset = |point: &str| {
        point
            .rsplit_once(':')
            .and_then(|(_, o)| o.parse::<u32>().ok())
            .unwrap_or(0)
    };
    ranges
        .iter()
        .enumerate()
        .map(|(i, range)| -> Result<Ends, String> {
            let point = |k: usize| points.get(2 * i + k).cloned().flatten();
            let back = |k: usize| back.get(2 * i + k).copied().flatten();
            // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
            let start = point(0).ok_or("no start point")?;
            // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
            let end = point(1).ok_or("no end point")?;
            if back(0) != Some(range.start) || back(1) != Some(range.end) {
                // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
                return Err("the point does not lead back to the text".into());
            }
            Ok((
                (format!("{path}#point({start})"), offset(&start)),
                (format!("{path}#point({end})"), offset(&end)),
            ))
        })
        .collect()
}

impl<'a> Placer<'a> {
    /// Opens the device's file of `book` and the library EPUB, with the content hashes of
    /// the library book's file group.
    pub fn open(
        device: &'a KoboDevice,
        book: &'a DeviceBook,
        library_epub: (&Path, &[&str]),
    ) -> Result<Placer<'a>, String> {
        Placer::open_with(device, book, library_epub, &mut FileFinder::new())
    }

    /// [`Placer::open`], with the file of the book found through `finder`: a sync that
    /// places the highlights of many books reads each folder of the device once
    /// (`docs/security.md`).
    pub fn open_with(
        device: &'a KoboDevice,
        book: &'a DeviceBook,
        library_epub: (&Path, &[&str]),
        finder: &mut FileFinder,
    ) -> Result<Placer<'a>, String> {
        let root = if book.on_card {
            device
                .card
                .as_deref()
                .ok_or(text!("kobo-card-not-mounted"))?
        } else {
            device.mount.as_path()
        };
        // The path comes from the device database, which the device controls. A path
        // with an empty part (also an absolute path) or a `..` part leaves the device
        // (`docs/security.md`).
        if !stays_on_storage(&book.path) {
            // Not UI text: an error for developers: the app writes only safe paths on the device.
            return Err(format!("the device path `{}` leaves the device", book.path));
        }
        let file = finder
            .find(root, &book.path)
            .ok_or(text!("kobo-book-not-on-device"))?;
        // A symbolic link on the device can still lead out of it.
        let inside = match (file.canonicalize(), root.canonicalize()) {
            (Ok(file), Ok(root)) => file.starts_with(root),
            _ => false,
        };
        if !inside {
            return Err(text!("kobo-book-not-on-device").into());
        }
        let kepub = book.path.to_ascii_lowercase().ends_with(".kepub.epub");
        let device_text = BookText::open(&file).map_err(|e| e.to_string())?;
        let device_epub = if kepub {
            None
        } else {
            Some(Epub::open(&file).map_err(|e| e.to_string())?)
        };
        let library = BookText::open(library_epub.0).map_err(|e| e.to_string())?;
        Ok(Placer {
            device,
            book,
            device_text,
            device_epub,
            library,
            library_hashes: library_epub.1.iter().map(|h| (*h).to_owned()).collect(),
            kepub,
            prepared: HashMap::new(),
        })
    }

    /// The book's `ContentID` on the device, as the device database has it.
    pub fn volume_id(&self) -> String {
        if !self.book.content_id.is_empty() {
            return self.book.content_id.clone();
        }
        let root = if self.book.on_card { "sd" } else { "onboard" };
        format!("file:///mnt/{root}/{}", self.book.path)
    }

    /// Works out the points of many highlights in an EPUB on the device at once: each
    /// chapter file is read once, and the points of all its highlights come from one walk
    /// of it ([`ryn_formats::points_for`]). [`Placer::bookmark`] then takes the points of
    /// each of these highlights. A book names one chapter in many highlights, so the work
    /// stays linear in the size of the chapter (`docs/security.md`). A KEPUB needs no
    /// points.
    pub fn prepare(&mut self, annotations: &[&Annotation]) {
        if self.kepub {
            return;
        }
        let mut by_path: HashMap<String, Vec<(String, Range<usize>)>> = HashMap::new();
        for annotation in annotations {
            if let Ok(spot) = self.spot(annotation) {
                by_path
                    .entry(spot.path)
                    .or_default()
                    .push((annotation.id.clone(), spot.exact));
            }
        }
        for (path, list) in by_path {
            let ranges: Vec<Range<usize>> = list.iter().map(|(_, range)| range.clone()).collect();
            let ends = epub_ends(self.device_epub.as_mut(), &path, &ranges);
            for ((id, exact), ends) in list.into_iter().zip(ends) {
                self.prepared.insert(
                    id,
                    Prepared {
                        path: path.clone(),
                        exact,
                        ends,
                    },
                );
            }
        }
    }

    /// The chapter of the highlight in the book on the device, and the exact range of its
    /// text there.
    fn spot(&self, annotation: &Annotation) -> Result<Spot, String> {
        let anchor = annotation
            .anchor
            .as_ref()
            // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
            .ok_or("the highlight has no anchor")?;
        let library_chapter = self
            .library
            .chapter(&anchor.chapter)
            // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
            .ok_or("the chapter is not in the library EPUB")?;
        let hashes: Vec<&str> = self.library_hashes.iter().map(String::as_str).collect();
        let range = place_in_group(library_chapter, &hashes, anchor, &annotation.text)
            .range()
            // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
            .ok_or("the highlight text is not in the library EPUB")?;
        // The chapter of the same path, else (another edition) the chapter with the same
        // text.
        let path = self
            .device_text
            .chapter_path(&anchor.chapter)
            .or_else(|| self.device_text.chapter_by_text(library_chapter))
            // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
            .ok_or("the chapter is not in the book on the device")?
            .to_owned();
        // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
        let chapter: &ChapterText = self.device_text.chapter(&path).ok_or("no chapter")?;
        let exact = carry_range(library_chapter, chapter, range)
            .and_then(|r| chapter.quote(r, &annotation.text))
            // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
            .ok_or("the highlight text is not at its place in the book on the device")?;
        Ok(Spot { path, exact })
    }

    pub fn bookmark(&mut self, annotation: &Annotation) -> Result<NewBookmark, String> {
        let Spot { path, exact } = self.spot(annotation)?;
        // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
        let chapter: &ChapterText = self.device_text.chapter(&path).ok_or("no chapter")?;
        let (start, end) = if self.kepub {
            let (start_id, start_offset) = chapter
                .span_position(exact.start, false)
                // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
                .ok_or("the start is in no koboSpan")?;
            let (end_id, end_offset) = chapter
                .span_position(exact.end, true)
                // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
                .ok_or("the end is in no koboSpan")?;
            // The position must lead back to the same text.
            if kepub::locate(
                chapter,
                (&start_id, start_offset),
                (&end_id, end_offset),
                &annotation.text,
            ) != Some(exact.clone())
            {
                // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
                return Err("the span position does not lead back to the text".into());
            }
            (
                (span_container(&start_id), start_offset as u32),
                (span_container(&end_id), end_offset as u32),
            )
        } else {
            match self.prepared.remove(&annotation.id) {
                Some(prepared) if prepared.path == path && prepared.exact == exact => {
                    prepared.ends?
                }
                _ => epub_ends(
                    self.device_epub.as_mut(),
                    &path,
                    std::slice::from_ref(&exact),
                )
                .pop()
                // Not UI text: a technical reason of a highlight that stays in Readwyn, for developers.
                .unwrap_or_else(|| Err("no start point".into()))?,
            }
        };
        let volume_id = self.volume_id();
        let content_id = self
            .device
            .chapter_content_id(&volume_id, &path)
            .map_err(|e| e.to_string())?
            .ok_or(text!("kobo-not-opened"))?;
        let note = annotation
            .note
            .clone()
            .filter(|n| !n.trim().is_empty() && annotation.kind == AnnotationKind::Note);
        Ok(NewBookmark {
            id: annotation.id.clone(),
            volume_id,
            content_id,
            start,
            end,
            text: annotation.text.clone(),
            note,
            chapter_progress: exact.start as f64 / chapter.len().max(1) as f64,
            created: annotation.created.unwrap_or(ryn_api::Timestamp(0)),
            modified: annotation
                .modified
                .or(annotation.created)
                .unwrap_or(ryn_api::Timestamp(0)),
            color: annotation.color,
        })
    }
}

#[cfg(test)]
#[path = "position_tests.rs"]
mod tests;
