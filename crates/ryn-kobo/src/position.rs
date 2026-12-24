//! The form of an EPUB row comes from a public report
//! (<https://www.mobileread.com/forums/showthread.php?t=358401>). It does not show `StartOffset`
//! and `EndOffset`: Readwyn writes the offset of the point, and no device has confirmed it.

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

pub struct Placer<'a> {
    device: &'a KoboDevice,
    book: &'a DeviceBook,
    device_text: BookText,
    device_epub: Option<Epub>,
    library: BookText,
    library_hashes: Vec<String>,
    kepub: bool,
    prepared: HashMap<String, Prepared>,
}

fn stays_on_storage(relative: &str) -> bool {
    !ryn_device::files::has_windows_syntax(relative)
        && !relative
            .split('/')
            .any(|part| part.is_empty() || part == "..")
}

fn span_container(id: &str) -> String {
    format!("span#{}", id.replace('.', "\\."))
}

type Ends = ((String, u32), (String, u32));

struct Spot {
    path: String,
    exact: Range<usize>,
}

struct Prepared {
    path: String,
    exact: Range<usize>,
    ends: Result<Ends, String>,
}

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
    pub fn open(
        device: &'a KoboDevice,
        book: &'a DeviceBook,
        library_epub: (&Path, &[&str]),
    ) -> Result<Placer<'a>, String> {
        Placer::open_with(device, book, library_epub, &mut FileFinder::new())
    }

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
        // The path comes from the device database, which the device controls.
        if !stays_on_storage(&book.path) {
            // Not UI text: an error for developers: the app writes only safe paths on the device.
            return Err(format!("the device path `{}` leaves the device", book.path));
        }
        let file = finder
            .find_checked(root, &book.path)
            .map_err(|e| e.to_string())?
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

    pub fn volume_id(&self) -> String {
        if !self.book.content_id.is_empty() {
            return self.book.content_id.clone();
        }
        let root = if self.book.on_card { "sd" } else { "onboard" };
        format!("file:///mnt/{root}/{}", self.book.path)
    }

    /// Call it before [`Placer::bookmark`] of many highlights: the points of a chapter then come
    /// from one walk of its file.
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
            .ok_or_else(|| text!("kobo-not-opened", maker = self.device.maker()))?;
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
