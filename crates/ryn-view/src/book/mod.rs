//! The view state of the book screen (`Book.dc.html` and its tabs): the lines, labels,
//! and counts that it shows. It decides nothing about books.

pub mod accessibility;
pub mod actions;
pub mod dialog;
pub mod highlights;
mod loading;
pub mod pending;
pub mod send_progress;
pub mod share;
pub mod state;
pub mod sync_first;

pub use dialog::{
    AnnotationsReloaded, AnnotationsRequest, HighlightsDialog, TypedNote, UnstoredNotes,
};
pub use highlights::{HighlightSections, PlacedHighlight, highlight_sections};
pub use pending::{
    BookChange, BookField, FieldChangeApplied, FieldChangeRequest, UnconfirmedFields,
};
pub use state::{
    AudiobookApplied, BookState, BookTarget, DetailFields, DetailLoaded, DetailRequest,
    DeviceFilesRequest, NoteEdit, PendingUndo, RemovedFromDevice, ReviewField, ReviewSave,
    UndoDelete, deleted_highlight_text,
};

use std::collections::HashMap;
use std::path::PathBuf;

use ryn_api::{
    BookDetail, BookId, BookOrigin, DeviceFile, DeviceInfo, DeviceKind, DeviceOptions, FileInfo,
    Format, LibraryId, PageNumber, ReadOutcome, ReadRecord, ReadingStatus, ServiceInfo, Timestamp,
};

use crate::state::{
    BookTab, day_month_year, device_label, duration, grouped, language_name, whole_percent,
};
use ryn_text::text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stat {
    pub value: String,
    pub label: String,
    /// The tooltip of the figure: the page of an ebook is an estimate of a printed book,
    /// not a page of the reader.
    pub tip: Option<&'static str>,
}

impl Stat {
    /// The figure for a screen reader, its value and its label in one: "27 h 35 min time
    /// read". As two loose texts, the value over the label, flat review reads all the
    /// labels on one line and all the values on another.
    pub fn spoken(&self) -> String {
        text!(
            "book-stat-spoken",
            value = self.value.as_str(),
            label = self.label.as_str()
        )
    }
}

/// The line under the title of the book screen: the year, the pages, the language, and the
/// file of the reader with its format and size. A book that the app converted for reading
/// adds "read as EPUB 3" ("MOBI, 2.1 MB · read as EPUB 3").
pub fn facts_line(detail: &BookDetail) -> String {
    let mut facts: Vec<String> = Vec::new();
    facts.extend(ryn_api::details::pubdate_year(detail.pubdate.as_deref()));
    facts.extend(crate::state::pages(
        detail.page_count,
        detail.page_count_estimated,
    ));
    facts.extend(
        detail
            .row
            .languages
            .first()
            .map(|l| language_name(l).to_owned()),
    );
    // The file of the reader, not the copy that the app converted for reading: "MOBI,
    // 2.1 MB · read as EPUB 3".
    let original = detail
        .reader_original()
        .or_else(|| detail.files.iter().find(|f| f.converted_from.is_none()))
        .or(detail.files.first());
    if let Some(file) = original {
        facts.push(text!(
            "book-file-format-size",
            format = format_label(file),
            size = size_text(file.size)
        ));
    }
    if detail
        .reader_file()
        .is_some_and(|f| f.converted_from.is_some())
    {
        facts.push(text!("book-read-as-epub").to_owned());
    }
    facts.join(" · ")
}

/// The name of the format of a file: "EPUB", "PDF". A KF8 file keeps the name of its
/// extension, "AZW3": the app reads it as a MOBI container.
pub fn format_label(file: &FileInfo) -> String {
    let named = file
        .original_name
        .as_deref()
        .map(std::path::Path::new)
        .unwrap_or(file.path.as_path());
    let extension = named
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase());
    match (file.format, extension.as_deref()) {
        // Not UI text: the name of a format.
        (ryn_api::Format::Mobi, Some("azw3")) => "AZW3".to_owned(),
        (format, _) => format.to_string(),
    }
}

/// A file size in decimal units, as the Finder shows it: "1.8 MB", "52 KB".
pub fn size_text(bytes: u64) -> String {
    ryn_api::server::size_label(bytes)
}

pub fn page_at(percent: Option<f32>, pages: Option<u32>) -> Option<String> {
    PageNumber::estimated_at(percent.unwrap_or(0.0), pages?).map(|page| page.label())
}

/// The page of the reading place: for a comic, the page where the reader opens it, as the
/// core gives it ("p. 12"); for an ebook, the estimate of the percent read ("~p. 196").
pub fn reading_page(detail: &BookDetail) -> Option<String> {
    match &detail.comic {
        Some(comic) if comic.page > 0 => Some(text!("book-comic-page", page = comic.page)),
        Some(_) => None,
        None if is_comic(detail) => None,
        None => page_at(detail.row.percent_read, detail.page_count),
    }
}

pub fn is_comic(detail: &BookDetail) -> bool {
    detail.is_comic()
}

pub fn direction_line(detail: &BookDetail) -> Option<NotedValue> {
    Some(match ryn_api::comic_direction(detail)? {
        ryn_api::ReadingDirection::LeftToRight => (text!("book-left-to-right").to_owned(), None),
        ryn_api::ReadingDirection::RightToLeft => (
            text!("book-right-to-left").to_owned(),
            Some(text!("book-from-comicinfo").to_owned()),
        ),
    })
}

/// "about 27 h", "about 25 min".
pub fn about(seconds: u64) -> String {
    if seconds >= 3600 {
        text!(
            "book-about-hours",
            hours = seconds.saturating_add(1800) / 3600
        )
    } else {
        text!("book-about-minutes", minutes = (seconds / 60).max(1))
    }
}

/// The figures of the reading well of the book screen (`Book.dc.html`): the percent read,
/// the estimated page (pages of a printed book), the time read, and the time left at the
/// reading speed of the user. A finished book and a book at 100 % show no time left.
pub fn stats(detail: &BookDetail) -> Vec<Stat> {
    let row = &detail.row;
    let stat = |value: String, label: String| Stat {
        value,
        label,
        tip: None,
    };
    let mut out = vec![stat(
        whole_percent(row.percent_read),
        text!("book-stat-read").into(),
    )];
    if let Some(page) = reading_page(detail) {
        let of = detail.reading_pages().unwrap_or_default();
        out.push(Stat {
            tip: (!is_comic(detail)).then(|| text!("book-page-estimated-tip")),
            ..stat(page, text!("book-stat-of", pages = grouped(u64::from(of))))
        });
    }
    let read = detail
        .time_spent_seconds
        .filter(|s| *s >= 60)
        .map(|s| duration(Some(s)))
        .unwrap_or_else(|| "–".to_owned());
    out.push(stat(read, text!("book-stat-time-read").into()));
    // A book read to the end has no time left: a finished book, also one that started a
    // new read, keeps its 100 % (`BookStatusReread.dc.html`, `BookReread.dc.html`).
    if row.percent_read.is_some_and(|p| p >= 100.0) {
        return out;
    }
    let left = detail.seconds_left();
    out.push(stat(
        left.map_or_else(|| "–".to_owned(), about),
        text!("book-stat-left").into(),
    ));
    out
}

/// What a screen reader hears as the page of a book opens: "The page of Middlemarch, by
/// George Eliot, status Reading, 22 %". The words of the book alone are the words of its
/// menu too, and the reader could not tell that a page opened. The status says the word
/// "status", as the book of the library does: after the authors alone, "Next up" sounds
/// like a part of the names.
pub fn page_spoken(row: &ryn_api::BookRow) -> String {
    let mut book = crate::format::book_spoken(&row.title, &row.authors, None, None);
    if let Some(status) = row.status {
        book = text!(
            "book-page-spoken-status",
            book = book,
            status = status.label()
        );
    }
    if let Some(percent) = row.percent_read.filter(|p| *p > 0.0 && *p < 100.0) {
        book = text!(
            "format-book-spoken-percent",
            book = book,
            percent = percent.round().to_string()
        );
    }
    text!("book-page-spoken", book = book)
}

/// The title of a book without its subtitle: the part before the first " / " or ": ". "The
/// Odyssey" of "The Odyssey / Rendered into English prose …". The page says the whole title
/// as it opens; the controls of the page say the short one, so that a long subtitle is not
/// said again with each control. A title without a separator stays whole.
pub fn short_title(title: &str) -> &str {
    [" / ", ": "]
        .iter()
        .filter_map(|separator| title.find(separator))
        .min()
        .map(|end| title[..end].trim())
        .filter(|short| !short.is_empty())
        .unwrap_or(title.trim())
}

/// The name of "Show in folder" of a file of the Details tab, for a screen reader: the
/// button names its file, "Show in folder: Original, EPUB", so that the buttons of two
/// files do not say the same words one after the other. If another line of
/// `lines` has the same label and format (two converted copies, one of each original), the
/// name also says the name of the line: "Show in folder: File, EPUB 3, Converted from the
/// PDF".
pub fn file_show_spoken(line: &FileLine, lines: &[FileLine]) -> String {
    let twin = lines
        .iter()
        .filter(|other| other.label == line.label && other.format == line.format)
        .count()
        > 1;
    if twin {
        return text!(
            "book-file-show-spoken-named",
            show = text!("book-file-show-in-finder"),
            file = line.label,
            format = line.format.as_str(),
            name = line.name.as_str()
        );
    }
    text!(
        "book-file-show-spoken",
        show = text!("book-file-show-in-finder"),
        file = line.label,
        format = line.format.as_str()
    )
}

/// The name of "Remove from device" of a copy on a device, for a screen reader: "Remove
/// Meditations from Kobo Libra Colour (KEPUB)". It names the book, as the status after it
/// does; the format is a detail.
pub fn device_remove_spoken(title: &str, file: &DeviceFile) -> String {
    text!(
        "book-remove-copy-from-device-spoken",
        title = title,
        format = file.format.label(),
        device = file.device_name.as_str()
    )
}

pub fn status_button(status: Option<ReadingStatus>) -> String {
    match status {
        Some(status) => text!("book-status-button", status = status.label()),
        None => text!("book-set-status").to_owned(),
    }
}

/// The name of the status button for a screen reader. Without a status the button shows
/// "Set status", and a screen reader hears that the book has none: "Set status, No status".
/// With a status it says what it shows, "Status: Reading".
pub fn status_button_spoken(status: Option<ReadingStatus>) -> String {
    match status {
        Some(_) => status_button(status),
        None => text!("book-set-status-spoken").to_owned(),
    }
}

/// What a screen reader hears once a new status of the book is stored: "Status: Next up",
/// or "No status". The status menu closes, and nothing else on the page says it.
pub fn status_said(status: Option<ReadingStatus>) -> String {
    match status {
        Some(status) => text!("book-status-button", status = status.label()),
        None => text!("book-said-no-status").to_owned(),
    }
}

/// What a screen reader hears once the book is on `shelf` (`on`) or off it: "Added to
/// Book club", "Removed from Book club".
pub fn shelf_said(shelf: &str, on: bool) -> String {
    if on {
        text!("book-said-shelf-on", shelf = shelf)
    } else {
        text!("book-said-shelf-off", shelf = shelf)
    }
}

/// What a screen reader hears once a new progress of the book is stored: "Progress: 40 %".
/// Return in the field and the button "Set" both say it, also if the progress was already
/// that value.
pub fn progress_said(percent: f32) -> String {
    let percent = if percent.fract() == 0.0 {
        format!("{percent:.0}")
    } else {
        format!("{percent:.1}")
    };
    text!("book-said-progress", percent = percent)
}

/// One choice of the status menu (`BookStatus.dc.html`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusChoice {
    pub status: Option<ReadingStatus>,
    pub label: &'static str,
    /// The second line: what the choice does.
    pub sub: Option<String>,
    pub chosen: bool,
}

fn day_month(at: Timestamp) -> String {
    match crate::format::date_parts(at) {
        Some((day, month, _)) => format!("{day}\u{a0}{month}"),
        None => day_month_year(at),
    }
}

fn year_of(at: Timestamp) -> String {
    crate::format::date_parts(at)
        .map(|(_, _, year)| year)
        .unwrap_or_default()
}

pub fn status_choices(current: Option<ReadingStatus>, today: Timestamp) -> Vec<StatusChoice> {
    status_choices_after(current, None, today)
}

/// The choices of the status menu of a book whose last read finished at `finished`
/// (`BookStatusReread.dc.html`). While the book is Read, Read says the day of that finish,
/// "Finished 12 Oct", and Reading says what it does: it starts a new read, and the finish
/// stays in the history. Without that day, the choices are those of [`status_choices`].
pub fn status_choices_after(
    current: Option<ReadingStatus>,
    finished: Option<Timestamp>,
    today: Timestamp,
) -> Vec<StatusChoice> {
    let read = current == Some(ReadingStatus::Read);
    let finished = finished.filter(|_| read);
    let mut out: Vec<StatusChoice> = ReadingStatus::ALL
        .into_iter()
        .map(|status| StatusChoice {
            status: Some(status),
            label: status.label(),
            sub: match (status, finished) {
                (ReadingStatus::Read, None) if !read => {
                    Some(text!("book-finished-today", date = day_month(today)))
                }
                (ReadingStatus::Read, Some(at)) => {
                    Some(text!("book-finished-on", date = day_month(at)))
                }
                (ReadingStatus::CurrentlyReading, Some(at)) => {
                    Some(text!("book-reread-line", date = day_month(at)))
                }
                _ => None,
            },
            chosen: current == Some(status),
        })
        .collect();
    out.push(StatusChoice {
        status: None,
        label: text!("book-no-status"),
        sub: Some(text!("book-no-status-line").to_owned()),
        chosen: current.is_none(),
    });
    out
}

/// What a choice of the status menu does, for a screen reader: its description. The second
/// line of Read, "Finished today, 9 Oct", sounds like a fact of the book, not like what the
/// choice does. A status without a second line says what it means, so that a reader can
/// tell To read from Next up. "No status" gives its second line.
pub fn status_choice_description(choice: &StatusChoice, today: Timestamp) -> Option<String> {
    let Some(status) = choice.status else {
        return choice.sub.clone();
    };
    Some(match status {
        // A finished book: "Reading" starts a new read. Its second line says so, and is
        // its description in place of "For a book that you are reading now."
        // (`BookStatusReread.dc.html`).
        ReadingStatus::CurrentlyReading if !choice.chosen && choice.sub.is_some() => {
            return choice.sub.clone();
        }
        ReadingStatus::Read if choice.chosen => text!("book-status-read-spoken").to_owned(),
        ReadingStatus::Read if choice.sub.is_some() => {
            text!("book-finished-today-spoken", date = day_month(today))
        }
        ReadingStatus::Read => text!("book-status-read-spoken").to_owned(),
        ReadingStatus::ToRead => text!("book-status-to-read-spoken").to_owned(),
        ReadingStatus::NextUp => text!("book-status-next-up-spoken").to_owned(),
        ReadingStatus::CurrentlyReading => text!("book-status-reading-spoken").to_owned(),
        ReadingStatus::DidNotFinish => text!("book-status-did-not-finish-spoken").to_owned(),
    })
}

/// The status menu of the book of `row`. On a book read to its end, "Reading" starts a new
/// read at 0 %, and its second line says so (`BookStatusFinished.dc.html`). A status from a
/// sync keeps the progress (`ryn_host::reading::app_status_events`).
pub fn book_status_choices(row: &ryn_api::BookRow, today: Timestamp) -> Vec<StatusChoice> {
    book_status_choices_after(row, None, today)
}

/// [`book_status_choices`] of a book whose last read ended on `finished`: the lines of a
/// finished book of [`status_choices_after`] come first (`BookStatusReread.dc.html`). A
/// book read to its end without such a line says that the new read starts at 0 %.
pub fn book_status_choices_after(
    row: &ryn_api::BookRow,
    finished: Option<Timestamp>,
    today: Timestamp,
) -> Vec<StatusChoice> {
    let mut out = status_choices_after(row.status, finished, today);
    let reading = Some(ReadingStatus::CurrentlyReading);
    if row.read_to_end()
        && row.status != reading
        && let Some(choice) = out.iter_mut().find(|c| c.status == reading)
        && choice.sub.is_none()
    {
        choice.sub = Some(text!("book-reread-zero-line").to_owned());
    }
    out
}

/// A rating as the Review tab and "More actions" show it: "3¾ of 5", "4 of 5", or "Not
/// rated".
pub fn rating_text(rating: Option<u8>) -> String {
    use ryn_api::rating::{Part, split};
    // A part of a star without a whole star is "¼ of 5", not "0¼ of 5".
    let whole = |stars: u8| {
        if stars == 0 {
            ryn_text::Arg::from("")
        } else {
            ryn_text::Arg::from(stars)
        }
    };
    match rating.filter(|r| *r > 0).map(split) {
        None => text!("book-not-rated").to_owned(),
        Some((stars, Part::None)) => text!("book-rating-whole", stars = stars),
        Some((stars, Part::Quarter)) => text!("book-rating-quarter", stars = whole(stars)),
        Some((stars, Part::Half)) => text!("book-rating-half", stars = whole(stars)),
        Some((stars, Part::ThreeQuarters)) => {
            text!("book-rating-three-quarters", stars = whole(stars))
        }
    }
}

/// The rating that the pointer over the stars of the Review tab shows and that a click
/// sets: part `part` (1 to 4, from the left) of star `star` (1 to 5)
/// (`BookReviewHover.dc.html`).
pub fn rating_for_part(star: u8, part: u8) -> u8 {
    (star.clamp(1, 5) - 1) * ryn_api::rating::QUARTERS + part.clamp(1, ryn_api::rating::QUARTERS)
}

pub fn word_count(text: &str) -> String {
    let words = text.split_whitespace().count() as u64;
    text!("book-words", count = words, shown = grouped(words))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryLine {
    pub outcome: ReadOutcome,
    pub label: &'static str,
    pub dates: String,
    pub rating: Option<u8>,
    /// The muted word after the label: "New read" for a read in progress that came after a
    /// finished read (`BookReread.dc.html`).
    pub note: Option<&'static str>,
}

pub fn read_dates(read: &ReadRecord) -> String {
    match (read.started, read.finished) {
        (Some(start), None) => text!("book-read-since", date = day_month_year(start)),
        (None, Some(end)) => day_month_year(end),
        (Some(start), Some(end)) if year_of(start) == year_of(end) => {
            // "2 – 12 Oct 2026" (`BookReread.dc.html`): the month once, and a read of one
            // day has one date.
            let first = match (
                crate::format::date_parts(start),
                crate::format::date_parts(end),
            ) {
                (Some(a), Some(b)) if a == b => return day_month_year(end),
                (Some((day, month, _)), Some((_, end_month, _))) if month == end_month => {
                    day.to_string()
                }
                _ => day_month(start),
            };
            format!("{first} – {}", day_month_year(end))
        }
        (Some(start), Some(end)) => {
            format!("{} – {}", day_month_year(start), day_month_year(end))
        }
        (None, None) => String::new(),
    }
}

/// The reading history of the Overview tab: the latest read first, with the rating of each
/// finished read.
pub fn history(reads: &[ReadRecord]) -> Vec<HistoryLine> {
    let finished = |before: u32| {
        reads
            .iter()
            .any(|r| r.outcome == ReadOutcome::Finished && r.number < before)
    };
    let mut reads: Vec<&ReadRecord> = reads.iter().collect();
    reads.sort_by_key(|read| std::cmp::Reverse(read.number));
    reads
        .into_iter()
        .map(|read| HistoryLine {
            note: (read.outcome == ReadOutcome::InProgress && finished(read.number))
                .then(|| text!("book-read-new")),
            outcome: read.outcome,
            label: match read.outcome {
                ReadOutcome::InProgress => text!("book-read-in-progress"),
                ReadOutcome::Finished => text!("book-read-finished"),
                ReadOutcome::Abandoned => text!("book-read-abandoned"),
            },
            dates: read_dates(read),
            rating: read.rating.filter(|r| *r > 0),
        })
        .collect()
}

/// The line under the stars of the Review tab: which read the rating of the book rates.
/// The last read decides: a finished read takes each new rating while the book stays
/// finished (its status is Read), else the next read that finishes gets the rating. `None`
/// without a read, or after an abandoned read.
pub fn rating_read_line(status: Option<ReadingStatus>, reads: &[ReadRecord]) -> Option<String> {
    let last = reads.iter().max_by_key(|read| read.number)?;
    match last.outcome {
        ReadOutcome::Finished if status == Some(ReadingStatus::Read) => Some(match last.finished {
            Some(at) => text!("book-rating-of-read", date = day_month_year(at)),
            None => text!("book-rating-of-last-read").to_owned(),
        }),
        ReadOutcome::Finished | ReadOutcome::InProgress => {
            Some(text!("book-rating-of-next-read").to_owned())
        }
        ReadOutcome::Abandoned => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewNotice {
    pub service: String,
    pub title: String,
    pub text: String,
}

pub fn review_notice(detail: &BookDetail, services: &[ServiceInfo]) -> Option<ReviewNotice> {
    let on_service = detail.service_reviews.first();
    let (id, name) = match (services.iter().find(|s| s.connected), on_service) {
        (Some(service), _) => (service.id.clone(), service.name.clone()),
        (None, Some(review)) => (review.service.clone(), review.name.clone()),
        (None, None) => return None,
    };
    let title = text!("book-review-goes-to", name = name.as_str());
    let text = match detail.service_reviews.iter().find(|r| r.service == id) {
        Some(review) => text!(
            "book-review-updated",
            name = name.as_str(),
            date = day_month_year(review.updated)
        ),
        None => text!("book-review-sync-shows").to_owned(),
    };
    Some(ReviewNotice {
        service: id,
        title,
        text,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLine {
    pub label: &'static str,
    pub format: String,
    pub name: String,
    pub note: String,
    pub path: PathBuf,
}

pub fn file_lines(detail: &BookDetail) -> Vec<FileLine> {
    let converted = detail.files.iter().any(|f| f.converted_from.is_some());
    // Each line with its place: the originals, the other converted copies, and last the
    // file for reading.
    let mut lines: Vec<(u8, FileLine)> = Vec::new();
    for file in &detail.files {
        let date = file.added.map(|at| format!(" · {}", day_month_year(at)));
        let size = format!("· {}", size_text(file.size));
        let line = match &file.converted_from {
            Some(from) => {
                let original = detail
                    .files
                    .iter()
                    .find(|f| f.converted_from.is_none() && &f.content_hash == from);
                let reading = detail.reader_file() == Some(file);
                let line = FileLine {
                    label: if reading {
                        text!("book-file-for-reading")
                    } else {
                        text!("book-file")
                    },
                    // Not UI text: the name of a format.
                    format: "EPUB 3".to_owned(),
                    name: match original {
                        Some(o) => text!("book-file-converted-from", format = format_label(o)),
                        None => text!("book-file-converted").to_owned(),
                    },
                    note: format!("{size}{}", date.unwrap_or_default()),
                    path: file.path.clone(),
                };
                (if reading { 2 } else { 1 }, line)
            }
            None => (
                0,
                FileLine {
                    label: if converted || detail.files.len() > 1 {
                        text!("book-file-original")
                    } else {
                        text!("book-file")
                    },
                    format: format_label(file),
                    name: file.original_name.clone().unwrap_or_else(|| {
                        file.path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    }),
                    note: size,
                    path: file.path.clone(),
                },
            ),
        };
        lines.push(line);
    }
    lines.sort_by_key(|(place, _)| *place);
    lines.into_iter().map(|(_, line)| line).collect()
}

pub fn device_line(file: &DeviceFile) -> FileLine {
    FileLine {
        label: text!("book-file-on-device"),
        format: file.format.label().to_owned(),
        name: file.device_name.clone(),
        note: file
            .sent
            .map(|at| text!("book-file-sent", date = day_month_year(at)))
            .unwrap_or_default(),
        path: file.mount.clone(),
    }
}

pub fn on_device_line(files: &[DeviceFile]) -> Option<String> {
    if files.is_empty() {
        return None;
    }
    let names: Vec<String> = files.iter().map(|f| f.device_name.clone()).collect();
    Some(text!("book-on-devices", devices = join_and(&names)))
}

pub fn progress_text(percent: Option<f32>) -> String {
    percent
        .map(|p| format!("{:.0}", p.clamp(0.0, 100.0).floor()))
        .unwrap_or_default()
}

/// A value of the Details tab with its muted note: ("~880", "from the word count").
pub type NotedValue = (String, Option<String>);

pub fn language_line(detail: &BookDetail) -> Option<NotedValue> {
    let language = detail.row.languages.first()?;
    let voice = &detail.voice;
    let note = match (&voice.chosen, &voice.automatic) {
        (Some(tag), _) => Some(text!(
            "book-voice-chosen",
            voice = crate::edit::voice_name(tag)
        )),
        (None, Some(tag)) => Some(match voice.source {
            Some(source) => text!(
                "book-voice-from",
                voice = crate::edit::voice_name(tag),
                source = crate::edit::source_text(source)
            ),
            None => text!("book-voice", voice = crate::edit::voice_name(tag)),
        }),
        (None, None) => None,
    };
    Some((language_name(language).to_owned(), note))
}

pub fn pages_line(detail: &BookDetail) -> Option<NotedValue> {
    let count = detail.page_count?;
    let pages = grouped(u64::from(count));
    Some(if is_comic(detail) {
        let counted = detail.comic.as_ref().is_some_and(|c| c.pages == count);
        let note = counted.then(|| text!("book-pages-from-archive").to_owned());
        (pages, note)
    } else if detail.page_count_estimated {
        (
            crate::format::page_count_estimated(&pages),
            Some(text!("book-pages-from-word-count").to_owned()),
        )
    } else {
        (pages, None)
    })
}

pub fn words_line(detail: &BookDetail) -> Option<NotedValue> {
    let words = grouped(detail.word_count?);
    let note = detail
        .word_count_at
        .map(|at| text!("book-words-counted", date = day_month_year(at)));
    Some((words, note))
}

/// The note of the Genres row while the book has no stored genre and the rules of the 3D
/// library find one in its tags: "from the tags: Science fiction". The Filter menu and the
/// row "In the 3D library" show that genre (`BookDetailsGenreFromTags.dc.html`).
pub fn genres_note(detail: &BookDetail) -> Option<String> {
    let genre = detail.section.automatic;
    if !detail.genres.is_empty() || detail.tags.is_empty() || detail.section.is_chosen() {
        return None;
    }
    (genre != ryn_api::Genre::Other).then(|| text!("book-genres-from-tags", genre = genre.label()))
}

pub fn section_line(detail: &BookDetail) -> NotedValue {
    let section = &detail.section;
    let note = (!section.is_chosen()).then(|| text!("book-section-automatic").to_owned());
    (section.genre().path(), note)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentifierLine {
    pub scheme: String,
    pub label: String,
    pub value: String,
    pub link: Option<String>,
    pub action: String,
}

/// The identifiers that the Details tab shows, in the order of the edit details
/// sheet. The calibre UUID does not show.
pub fn identifier_lines(detail: &BookDetail) -> Vec<IdentifierLine> {
    ryn_api::edit_form::shown_identifiers(&detail.identifiers)
        .into_iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(scheme, value)| {
            let label = crate::edit::identifier_label(&scheme);
            let link = ryn_api::identifier_link(&scheme, &value);
            IdentifierLine {
                action: if link.is_some() {
                    text!("book-identifier-open", site = label.as_str())
                } else {
                    text!("book-identifier-copy").to_owned()
                },
                scheme,
                label,
                value,
                link,
            }
        })
        .collect()
}

pub fn fetched_line(detail: &BookDetail) -> NotedValue {
    match &detail.metadata_fetched {
        Some(fetch) if !fetch.sources.is_empty() => (
            join_and(&fetch.sources),
            Some(text!("book-fetched", date = day_month_year(fetch.at))),
        ),
        Some(fetch) => (
            text!("book-metadata-sources").to_owned(),
            Some(text!("book-fetched", date = day_month_year(fetch.at))),
        ),
        None => (text!("book-not-fetched").to_owned(), None),
    }
}

pub fn origin_line(detail: &BookDetail) -> NotedValue {
    let since = text!("book-since", date = day_month_year(detail.row.date_added));
    let how = match detail.origin {
        BookOrigin::Added => text!("book-origin-added").to_owned(),
        BookOrigin::Calibre { book } => text!("book-origin-calibre", book = book),
    };
    (since, Some(how))
}

/// The items of a list of names with "and" before the last (`book-list-and`): the items
/// before the last join with [`ryn_text::join_list`]. Do not write another helper that adds
/// " and ".
pub fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => ryn_text::text!(
            "book-list-and",
            rest = ryn_text::join_list(rest),
            last = last.as_str()
        ),
    }
}

/// The title and the text of the alert of "Remove from library…" (`Alerts.dc.html`).
/// `device` is the kind of the device that holds the book ("Kobo").
pub fn remove_alert(detail: &BookDetail, library: &str, device: Option<&str>) -> (String, String) {
    let title = text!(
        "book-remove-title",
        title = detail.row.title.as_str(),
        library = library
    );
    let highlights = highlight_count(detail);
    let mut goes = vec![text!("book-remove-files").to_owned()];
    if highlights > 0 {
        goes.push(text!("book-remove-highlights", count = highlights));
    }
    if detail.review.as_ref().is_some_and(|r| !r.trim().is_empty()) {
        goes.push(text!("book-remove-review").to_owned());
    }
    let mut text = text!("book-remove-go-too", items = join_and(&goes));
    if let Some(kind) = device {
        text.push_str(ryn_text::sentence_separator());
        text.push_str(&text!("book-remove-copy-stays", kind = kind));
    }
    text.push_str(ryn_text::sentence_separator());
    text.push_str(text!("book-remove-cant-undo"));
    (title, text)
}

pub fn send_label(on_device: bool) -> &'static str {
    if on_device {
        text!("book-send-again")
    } else {
        text!("book-send")
    }
}

pub fn offline_line(on: bool, detail: &BookDetail) -> String {
    let size: u64 = detail.reading_epub().map_or(0, |f| f.size);
    match (on, size) {
        (true, 0) => text!("book-offline-kept").to_owned(),
        (true, size) => text!("book-offline-kept-size", size = size_text(size)),
        (false, _) => text!("book-offline-keeps").to_owned(),
    }
}

/// What a screen reader hears once "Available offline" ends without an error: "Kept on this
/// computer" once the copy is made: the end is said, as the start is.
/// Nothing once the copy goes: the item says that it is off.
pub fn offline_said(on: bool) -> Option<&'static str> {
    on.then(|| text!("book-offline-kept"))
}

/// The description of "Send to device" for a screen reader: the device, and the format in
/// which the book goes, with the place that changes it. A Kobo takes an EPUB as KEPUB if
/// "Options for this device" on the Sync page says so; `options` is `None` until those
/// options load, and the line then names both formats. Another device, or a book without an
/// EPUB, says its device alone.
pub fn send_description(
    device: Option<&DeviceInfo>,
    options: Option<DeviceOptions>,
    detail: &BookDetail,
) -> String {
    let name = device_short_name(device);
    let kobo = device.is_some_and(|d| d.kind == DeviceKind::Kobo);
    if !kobo || !detail.row.formats.contains(&Format::Epub) {
        return name;
    }
    let device = name.as_str();
    match options.map(|o| o.convert_to_kepub) {
        Some(true) => text!("book-send-as-kepub", device = device),
        Some(false) => text!("book-send-as-epub", device = device),
        None => text!("book-send-as-either", device = device),
    }
}

/// The file that the book screen names: the EPUB that the reader reads, else the first
/// file.
pub fn shown_file(detail: &BookDetail) -> Option<&FileInfo> {
    detail.reading_epub().or(detail.files.first())
}

pub fn open_in_label(app: Option<&str>) -> String {
    match app {
        Some(app) => text!("book-open-in", app = app),
        None => text!("book-open-in-default").to_owned(),
    }
}

/// The second line of "Open in …" for the shown file: "The default app for EPUB files".
pub fn default_app_line(file: Option<&FileInfo>) -> String {
    match file {
        Some(f) => text!("book-default-app-for", format = f.format.to_string()),
        None => text!("book-default-app").to_owned(),
    }
}

/// The number of highlights of the book: the count of its row, or the loaded
/// highlights if they are more.
pub fn highlight_count(detail: &BookDetail) -> u32 {
    detail.row.highlights.max(detail.annotations.len() as u32)
}

/// The tabs of the book screen, with their labels and the count of the Highlights tab.
/// A Guest Mac sees only Overview, Details, and Accessibility. A comic has no text, so it
/// has no Highlights tab.
pub fn tabs(detail: &BookDetail, can_save: bool) -> Vec<(BookTab, &'static str, Option<u32>)> {
    let accessibility_tab = ryn_text::text!("book-accessibility-tab");
    if !can_save {
        return vec![
            (BookTab::Overview, text!("book-tab-overview"), None),
            (BookTab::Details, text!("book-tab-details"), None),
            (BookTab::Accessibility, accessibility_tab, None),
        ];
    }
    let mut tabs = vec![
        (BookTab::Overview, text!("book-tab-overview"), None),
        (
            BookTab::Highlights,
            text!("book-tab-highlights"),
            Some(highlight_count(detail)),
        ),
        (BookTab::Review, text!("book-tab-review"), None),
        (BookTab::Details, text!("book-tab-details"), None),
        (BookTab::Accessibility, accessibility_tab, None),
    ];
    if is_comic(detail) {
        tabs.retain(|(tab, _, _)| *tab != BookTab::Highlights);
    }
    tabs
}

/// One line of the "More actions" menu (`BookMenu.dc.html`, `BookMenuRemote.dc.html`).
/// `Rule` is the hairline between two groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoreAction {
    ReadPrivately,
    /// "Listen": the reader opens and listens from the reading place.
    Listen,
    /// "Status: Reading": the submenu of the statuses (`BookStatus.dc.html`).
    Status,
    /// "Add to shelf": the submenu of the shelves (`BookMenuShelf.dc.html`).
    Shelves,
    /// "Your rating: 4 of 5": the submenu of the ratings (`BookMenuRating.dc.html`).
    Rating,
    /// "Set progress…": the page of the book on the Details tab, in the progress field.
    SetProgress,
    /// "Highlights": the page of the book on the Highlights tab, on its first highlight.
    Highlights,
    /// "Share review…": the sheet of the image of the review (`BookReviewShare.dc.html`).
    /// Only a book with review text has it.
    ShareReview,
    AvailableOffline,
    EditDetails,
    FetchMetadata,
    CountWords,
    Split,
    /// "Merge with other books…": the library with this book selected, and the hint of the
    /// selection bar (`EpubMergeStart.dc.html`).
    MergeWithOthers,
    /// "Create audiobook" (`BookAudiobook.dc.html`).
    CreateAudiobook,
    SendToDevice,
    /// "Remove from device", after "Send to device again", while the book is on the
    /// connected device: the copy on the device goes, and the book stays. The same action
    /// as the button of the Details tab.
    RemoveFromDevice,
    /// "Send progress to Goodreads": one line for each connected reading service
    /// ([`crate::state::ViewState::book_progress_items`]).
    SendProgress,
    ShowInFinder,
    OpenFile,
    Remove,
    Rule,
}

/// What decides the lines of the "More actions" menu besides the book.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MoreFacts {
    /// The Admin level.
    pub admin: bool,
    /// This Mac shows the library of another Mac.
    pub remote: bool,
    /// A device is connected.
    pub device: bool,
    /// The Mac saves reading data: the status, the shelves, the rating, the progress, and
    /// the highlights.
    pub can_save: bool,
    /// The connected device holds a copy of the book.
    pub on_device: bool,
    /// A reading service is connected: the menu offers to send the progress to it.
    pub progress: bool,
}

/// The lines of the "More actions" menu, in their order (`BookMenu.dc.html`). A comic has
/// no word count, no split, no listening, no highlights, and no copy for offline reading.
/// The groups: the reading, the reading data of the user, the details of the book, the
/// device and the file, and the removal.
pub fn more_actions(detail: &BookDetail, facts: MoreFacts) -> Vec<MoreAction> {
    let readable = detail.row.readable;
    let comic = is_comic(detail);
    let mut out = Vec::new();
    let rule = |out: &mut Vec<MoreAction>| {
        if out.last().is_some_and(|a| *a != MoreAction::Rule) {
            out.push(MoreAction::Rule);
        }
    };
    if readable {
        out.push(MoreAction::ReadPrivately);
        if !comic {
            out.push(MoreAction::Listen);
        }
        rule(&mut out);
    }
    if facts.can_save {
        out.extend([
            MoreAction::Status,
            MoreAction::Shelves,
            MoreAction::Rating,
            MoreAction::SetProgress,
        ]);
        if !comic {
            out.push(MoreAction::Highlights);
        }
        if share::can_share_review(detail) {
            out.push(MoreAction::ShareReview);
        }
        rule(&mut out);
    }
    if facts.remote && !comic {
        out.push(MoreAction::AvailableOffline);
    }
    if facts.admin {
        out.extend([MoreAction::EditDetails, MoreAction::FetchMetadata]);
        if !comic {
            out.push(MoreAction::CountWords);
        }
        if !comic && readable {
            out.extend([MoreAction::Split, MoreAction::MergeWithOthers]);
        }
    }
    if !comic && readable {
        out.push(MoreAction::CreateAudiobook);
    }
    rule(&mut out);
    if facts.device {
        out.push(MoreAction::SendToDevice);
        if facts.on_device {
            out.push(MoreAction::RemoveFromDevice);
        }
    }
    if facts.admin && facts.progress {
        out.push(MoreAction::SendProgress);
    }
    if facts.remote {
        out.extend([MoreAction::OpenFile, MoreAction::ShowInFinder]);
    } else {
        out.extend([MoreAction::ShowInFinder, MoreAction::OpenFile]);
    }
    if facts.admin {
        out.extend([MoreAction::Rule, MoreAction::Remove]);
    }
    out
}

/// The item of the rating of the "More actions" menu: "Your rating: 4 of 5", "Your
/// rating: 3½ of 5", or "Your rating: Not rated".
pub fn rating_item(rating: Option<u8>) -> String {
    text!("book-menu-rating", rating = rating_text(rating))
}

/// One whole-star choice of the rating submenu (`BookMenuRating.dc.html`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatingChoice {
    /// The stars, 1 to 5.
    pub stars: u8,
    /// "5 stars", "1 star".
    pub label: String,
    /// The rating of the book is this whole rating. A rating with a part of a star checks
    /// no choice: quarter and half stars stay on the Review tab.
    pub chosen: bool,
}

impl RatingChoice {
    /// The rating in quarter stars that the choice sets.
    pub fn rating(&self) -> u8 {
        ryn_api::rating::from_whole_stars(self.stars)
    }
}

/// The choices of the rating submenu, from 5 stars to 1 star.
pub fn rating_choices(rating: Option<u8>) -> Vec<RatingChoice> {
    (1..=5u8)
        .rev()
        .map(|stars| RatingChoice {
            stars,
            label: text!("book-menu-stars", count = stars),
            chosen: rating == Some(ryn_api::rating::from_whole_stars(stars)),
        })
        .collect()
}

/// The choice of the rating submenu that has the focus as it opens: the checked rating,
/// else "5 stars" (the first).
pub fn rating_first_choice(rating: Option<u8>) -> usize {
    rating_choices(rating)
        .iter()
        .position(|c| c.chosen)
        .unwrap_or(0)
}

/// The second line of "Set progress…": "22% read · on the Details tab".
pub fn progress_item_line(percent: Option<f32>) -> String {
    text!("book-menu-progress-line", percent = whole_percent(percent))
}

/// The second line of "Highlights": "14 highlights · on the Highlights tab", or "None yet
/// · on the Highlights tab".
pub fn highlights_item_line(detail: &BookDetail) -> String {
    text!("book-menu-highlights-line", count = highlight_count(detail))
}

/// The second line of "Remove from device": "Kobo Clara 2E · stays in the library".
pub fn remove_from_device_line(device: &str) -> String {
    text!("book-menu-remove-device-line", device = device)
}

/// The day on which the last finished read of the book ended, if it has one.
pub fn last_finish(detail: &BookDetail) -> Option<Timestamp> {
    detail
        .reads
        .iter()
        .filter(|r| r.outcome == ReadOutcome::Finished)
        .filter_map(|r| r.finished)
        .max()
}

/// The toast after "Reading" of a finished book (`BookReread.dc.html`): "Started a new
/// read of Middlemarch. Your finish on 12 Oct stays in Reading history." `None` unless the
/// change goes from Read to Reading of a book with a finished read.
pub fn reread_said(
    detail: &BookDetail,
    from: Option<ReadingStatus>,
    to: Option<ReadingStatus>,
) -> Option<String> {
    if from != Some(ReadingStatus::Read) || to != Some(ReadingStatus::CurrentlyReading) {
        return None;
    }
    let finished = last_finish(detail)?;
    Some(text!(
        "book-reread-said",
        title = short_title(&detail.row.title),
        date = day_month(finished)
    ))
}

/// The name of the device in the menu: its model, else its short label.
pub fn device_short_name(device: Option<&DeviceInfo>) -> String {
    device
        .and_then(|d| d.model.clone())
        .unwrap_or_else(|| device_label(device))
}

/// The stars of a rating in quarter stars: "★★★¾" for 15.
pub fn rating_stars(rating: u8) -> String {
    let (full, part) = ryn_api::rating::split(rating);
    format!("{}{}", "★".repeat(usize::from(full)), part.sign())
}

pub fn shelf_name(text: &str) -> Option<String> {
    let name = text.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// The page of the reading place and the page count: "~p. 196 of 880".
pub fn page_of_line(detail: &BookDetail) -> Option<String> {
    reading_page(detail).map(|page| {
        text!(
            "book-page-of",
            page = page,
            pages = grouped(u64::from(detail.reading_pages().unwrap_or_default()))
        )
    })
}

/// The note under the progress field. `device` is the label of the device that holds
/// the book ("Kobo").
pub fn progress_note(comic: bool, device: Option<&str>) -> String {
    let mut note = if comic {
        text!("book-progress-note-comic")
    } else {
        text!("book-progress-note")
    }
    .to_owned();
    if let Some(device) = device {
        note.push_str(ryn_text::sentence_separator());
        note.push_str(&crate::sync::directions_whole(&text!(
            "book-progress-note-device",
            device = device
        )));
    }
    note
}

/// The value of a row of the Details tab, or "Not set": the one name of an empty value on
/// the book screen and in Edit details.
pub fn or_not_set(value: Option<String>) -> String {
    value
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| text!("book-none").to_owned())
}

/// A row of "About this edition" for a screen reader, its label and its value in one:
/// "Genres: Classics, Fiction", "Pages: ~880, from the word count". A dash or an empty
/// value says "Not set". As loose texts, the rows below the window are reached by no key,
/// and flat review reads only the visible part.
pub fn fact_spoken(label: &str, value: &str, note: Option<&str>) -> String {
    let value = match value.trim() {
        "" | "–" => text!("book-none"),
        value => value,
    };
    match note {
        Some(note) => text!(
            "book-fact-spoken-noted",
            label = label,
            value = value,
            note = note
        ),
        None => text!("book-fact-spoken", label = label, value = value),
    }
}

/// The value of the row Genres or Tags for a screen reader: "Classics, Fiction".
pub fn names_spoken(names: &[String]) -> String {
    ryn_text::join_list(names)
}

/// The name of "Change…" of the section in the 3D library, for a screen reader. The button
/// alone says only "Change…", also on Where Am I.
pub fn section_change_spoken() -> &'static str {
    text!("book-section-change-spoken")
}

pub fn noted_or_not_set(value: Option<NotedValue>) -> NotedValue {
    value.unwrap_or_else(|| (text!("book-none").to_owned(), None))
}

/// The series of the book with its number: "Discworld #3".
pub fn series_line(detail: &BookDetail) -> Option<String> {
    let series = detail.row.series.as_ref()?;
    Some(format!(
        "{} #{}",
        series.name,
        ryn_api::details::series_index_text(series.index)
    ))
}

pub fn fetch_label(detail: &BookDetail) -> &'static str {
    if detail.metadata_fetched.is_some() {
        text!("book-fetch-again")
    } else {
        text!("book-fetch-metadata")
    }
}

/// The review that the Review tab edits. It saves as the user types: a change waits
/// about a second, then the window saves the text if it differs from the saved text. The
/// draft keeps the library and the book that the text belongs to: book IDs repeat across
/// libraries, so a save that waits goes to the book that the user typed the text for,
/// also after a switch of the library.
///
/// A save can fail, for example while the other Mac cannot be reached or the disk is full.
/// The text then stays: in the field while its book is the book of the draft, else in
/// `unsaved`. It goes only once a save of it succeeds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReviewDraft {
    pub library: Option<LibraryId>,
    pub book: Option<BookId>,
    pub saved: String,
    pub dirty: bool,
    /// The texts of books that the draft left before their save succeeded. The book of the
    /// draft is never one of them.
    unsaved: HashMap<(LibraryId, BookId), String>,
}

impl ReviewDraft {
    /// True if the draft holds the review of `book` of `library`.
    pub fn is_for(&self, library: Option<&LibraryId>, book: BookId) -> bool {
        self.book == Some(book) && self.library.as_ref() == library
    }

    /// Takes the stored review of `book` of `library`. Returns the text for the field, or
    /// `None` if the field keeps its text: the user changed the review of this book and the
    /// save waits, or the field already shows the stored text (the reload after a save). The
    /// library stores a review without the white space around it, so that white space is no
    /// difference. A text of the book that did not save yet comes back instead of the stored
    /// review, and its save waits still.
    pub fn load(
        &mut self,
        library: Option<LibraryId>,
        book: BookId,
        stored: &str,
    ) -> Option<String> {
        let shown = self.saved.trim() == stored.trim();
        if self.is_for(library.as_ref(), book) && (self.dirty || shown) {
            return None;
        }
        let unsaved = library
            .clone()
            .and_then(|library| self.unsaved.remove(&(library, book)));
        let text = unsaved.unwrap_or_else(|| stored.to_owned());
        self.library = library;
        self.book = Some(book);
        self.saved = stored.to_owned();
        self.dirty = text != stored;
        Some(text)
    }

    /// The draft goes to another book, and `text` of the field is not saved: the text
    /// stays until the returned save, or a later one ([`Self::unsaved_saves`]), succeeds.
    pub fn leave(&mut self, text: &str) -> Option<ReviewSave> {
        let save = self.save_request(text)?;
        let key = (save.target.library.clone(), save.target.book);
        self.unsaved.insert(key, save.text.clone());
        Some(save)
    }

    /// The saves of all the texts that are not saved yet: the text of the field, and the
    /// texts of the books that the draft left.
    pub fn unsaved_saves(&self, field: &str) -> Vec<ReviewSave> {
        let left = self.unsaved.iter().map(|((library, book), text)| {
            let target = BookTarget {
                library: library.clone(),
                book: *book,
            };
            ReviewSave::new(target, text.clone())
        });
        left.chain(self.save_request(field)).collect()
    }

    /// [`Self::unsaved_saves`] for the end of the window or of the app, where no reply can
    /// come: the draft holds nothing unsaved after it, so a second end saves nothing.
    pub fn take_unsaved(&mut self, field: &str) -> Vec<ReviewSave> {
        let saves = self.unsaved_saves(field);
        self.unsaved.clear();
        self.saved = field.to_owned();
        self.dirty = false;
        saves
    }

    /// True if the load of `book` of `library` must first save the review of another book
    /// (of this or of another library): that review has a change that waits for its save.
    pub fn flushes_before(&self, library: Option<&LibraryId>, book: BookId) -> bool {
        self.book.is_some() && !self.is_for(library, book) && self.dirty
    }

    pub fn edited(&mut self, text: &str) -> bool {
        self.dirty = text != self.saved;
        self.dirty
    }

    pub fn to_save(&self, text: &str) -> Option<String> {
        (self.book.is_some() && text != self.saved).then(|| text.to_owned())
    }

    /// The save of `text` as the review of the book of the draft, in the library of the
    /// draft. `None` if the text did not change, or the draft has no library.
    pub fn save_request(&self, text: &str) -> Option<ReviewSave> {
        let target = BookTarget {
            library: self.library.clone()?,
            book: self.book?,
        };
        Some(ReviewSave::new(target, self.to_save(text)?))
    }

    /// The save of `text` for `target` ended. `current` is the text of the field now.
    pub fn saved(&mut self, target: &BookTarget, text: &str, current: &str) {
        if self.is_for(Some(&target.library), target.book) {
            self.saved = text.to_owned();
            self.dirty = current != text;
        }
        let key = (target.library.clone(), target.book);
        // A newer text of the book stays for its own save.
        if self
            .unsaved
            .get(&key)
            .is_some_and(|unsaved| unsaved == text)
        {
            self.unsaved.remove(&key);
        }
    }
}

#[cfg(test)]
#[path = "mod_more_menu_tests.rs"]
mod more_menu_tests;
#[cfg(test)]
#[path = "mod_notebook_after_reader_tests.rs"]
mod notebook_after_reader_tests;
#[cfg(test)]
#[path = "mod_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "mod_review_reload_tests.rs"]
mod review_reload_tests;
#[cfg(test)]
#[path = "mod_review_unsaved_tests.rs"]
mod review_unsaved_tests;
#[cfg(test)]
#[path = "mod_tests.rs"]
pub(crate) mod tests;
