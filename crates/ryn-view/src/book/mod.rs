pub mod accessibility;
pub mod actions;
pub mod dialog;
pub mod highlights;
mod loading;
pub mod pending;
pub mod picked_colours;
pub mod send_progress;
pub mod share;
pub mod state;
pub mod sync_first;

pub use dialog::{AnnotationsReloaded, AnnotationsRequest, HighlightsDialog, TypedNote};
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
use std::sync::atomic::{AtomicU64, Ordering};

use ryn_api::{
    BookDetail, BookId, BookOrigin, DeviceFile, DeviceInfo, DeviceKind, DeviceOptions, FileInfo,
    Format, GuestSees, LibraryId, PageNumber, ReadOutcome, ReadRecord, ReadingStatus, ReviewStep,
    ServiceInfo, Timestamp, WaitingNote, join_notes, review_text,
};

use crate::state::{
    BookTab, day_month_year, device_label, duration, grouped, language_name, whole_percent,
};
use ryn_text::text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stat {
    pub value: String,
    pub label: String,
    pub tip: Option<&'static str>,
}

impl Stat {
    /// As two loose texts, flat review reads all the labels on one line and all the values on
    /// another.
    pub fn spoken(&self) -> String {
        text!(
            "book-stat-spoken",
            value = self.value.as_str(),
            label = self.label.as_str()
        )
    }
}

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

pub fn size_text(bytes: u64) -> String {
    ryn_api::server::size_label(bytes)
}

pub fn page_at(percent: Option<f32>, pages: Option<u32>) -> Option<String> {
    PageNumber::estimated_at(percent.unwrap_or(0.0), pages?).map(|page| page.label())
}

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

pub fn stats(detail: &BookDetail) -> Vec<Stat> {
    let row = &detail.row;
    let mut out = progress_stats(detail);
    let read = detail
        .time_spent_seconds
        .filter(|s| *s >= 60)
        .map(|s| duration(Some(s)))
        .unwrap_or_else(|| "–".to_owned());
    out.push(stat(read, text!("book-stat-time-read").into()));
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

fn stat(value: String, label: String) -> Stat {
    Stat {
        value,
        label,
        tip: None,
    }
}

fn progress_stats(detail: &BookDetail) -> Vec<Stat> {
    let mut out = vec![stat(
        whole_percent(detail.row.percent_read),
        text!("book-stat-read").into(),
    )];
    if let Some(page) = reading_page(detail) {
        let of = detail.reading_pages().unwrap_or_default();
        out.push(Stat {
            tip: (!is_comic(detail)).then(|| text!("book-page-estimated-tip")),
            ..stat(page, text!("book-stat-of", pages = grouped(u64::from(of))))
        });
    }
    out
}

pub fn guest_stats(detail: &BookDetail, sees: GuestSees) -> Vec<Stat> {
    let status = detail.row.status.filter(|_| sees.status);
    let mut out: Vec<Stat> = status
        .map(|status| stat(status.label().to_owned(), text!("book-stat-status").into()))
        .into_iter()
        .collect();
    if sees.progress {
        out.extend(progress_stats(detail));
    }
    out
}

/// The menu of the book says the words of the book alone, so they do not tell that a page opened.
/// After the authors, "Next up" without the word "status" sounds like a part of the names.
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

pub fn short_title(title: &str) -> &str {
    [" / ", ": "]
        .iter()
        .filter_map(|separator| title.find(separator))
        .min()
        .map(|end| title[..end].trim())
        .filter(|short| !short.is_empty())
        .unwrap_or(title.trim())
}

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

pub fn status_button_spoken(status: Option<ReadingStatus>) -> String {
    match status {
        Some(_) => status_button(status),
        None => text!("book-set-status-spoken").to_owned(),
    }
}

pub fn status_said(status: Option<ReadingStatus>) -> String {
    match status {
        Some(status) => text!("book-status-button", status = status.label()),
        None => text!("book-said-no-status").to_owned(),
    }
}

pub fn shelf_said(shelf: &str, on: bool) -> String {
    if on {
        text!("book-said-shelf-on", shelf = shelf)
    } else {
        text!("book-said-shelf-off", shelf = shelf)
    }
}

pub fn progress_said(percent: f32) -> String {
    let percent = if percent.fract() == 0.0 {
        format!("{percent:.0}")
    } else {
        format!("{percent:.1}")
    };
    text!("book-said-progress", percent = percent)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusChoice {
    pub status: Option<ReadingStatus>,
    pub label: &'static str,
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

/// The second line of Read, "Finished today, 9 Oct", sounds like a fact of the book, not like what
/// the choice does.
pub fn status_choice_description(choice: &StatusChoice, today: Timestamp) -> Option<String> {
    let Some(status) = choice.status else {
        return choice.sub.clone();
    };
    Some(match status {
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

pub fn book_status_choices(row: &ryn_api::BookRow, today: Timestamp) -> Vec<StatusChoice> {
    book_status_choices_after(row, None, today)
}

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

pub fn rating_text(rating: Option<u8>) -> String {
    use ryn_api::rating::{Part, split};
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
    pub note: Option<&'static str>,
}

pub fn read_dates(read: &ReadRecord) -> String {
    match (read.started, read.finished) {
        (Some(start), None) => text!("book-read-since", date = day_month_year(start)),
        (None, Some(end)) => day_month_year(end),
        (Some(start), Some(end)) if year_of(start) == year_of(end) => {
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

pub fn rating_read_line(status: Option<ReadingStatus>, reads: &[ReadRecord]) -> Option<String> {
    let last = reads.iter().max_by_key(|read| read.number)?;
    match last.outcome {
        ReadOutcome::Finished if matches!(status, None | Some(ReadingStatus::Read)) => {
            Some(match last.finished {
                Some(at) => text!("book-rating-of-read", date = day_month_year(at)),
                None => text!("book-rating-of-last-read").to_owned(),
            })
        }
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
    detail.review.as_ref()?;
    let service = services.iter().find(|s| s.connected)?;
    let name = service.name.as_str();
    let title = text!("book-review-goes-to", name = name);
    let on_service = detail
        .service_reviews
        .iter()
        .find(|r| r.service == service.id);
    if on_service.is_some_and(|r| r.unchanged_here) {
        return None;
    }
    let text = match on_service {
        Some(review) => text!(
            "book-review-updated",
            name = name,
            date = day_month_year(review.updated)
        ),
        None => text!("book-review-sync-shows").to_owned(),
    };
    Some(ReviewNotice {
        service: service.id.clone(),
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

pub type NotedValue = (String, Option<String>);

pub fn language_line(
    detail: &BookDetail,
    voice_names: &HashMap<String, String>,
) -> Option<NotedValue> {
    let language = detail.row.languages.first()?;
    let voice = &detail.voice;
    let note = match (&voice.chosen, &voice.automatic) {
        (Some(id), _) if ryn_api::listen::is_voice_id(id) => voice_names
            .get(id)
            .map(|name| text!("book-voice-chosen", voice = name.as_str())),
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

pub fn offline_said(on: bool) -> Option<&'static str> {
    on.then(|| text!("book-offline-kept"))
}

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

pub fn shown_file(detail: &BookDetail) -> Option<&FileInfo> {
    detail.shown_file()
}

pub fn open_in_label(app: Option<&str>) -> String {
    match app {
        Some(app) => text!("book-open-in", app = app),
        None => text!("book-open-in-default").to_owned(),
    }
}

pub fn default_app_line(file: Option<&FileInfo>) -> String {
    match file {
        Some(f) => text!("book-default-app-for", format = f.format.to_string()),
        None => text!("book-default-app").to_owned(),
    }
}

pub fn highlight_count(detail: &BookDetail) -> u32 {
    detail.row.highlights.max(detail.annotations.len() as u32)
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoreAction {
    ReadPrivately,
    Listen,
    Status,
    Shelves,
    Rating,
    SetProgress,
    Highlights,
    ShareReview,
    AvailableOffline,
    EditDetails,
    FetchMetadata,
    CountWords,
    Split,
    MergeWithOthers,
    CreateAudiobook,
    SendToDevice,
    RemoveFromDevice,
    SendProgress,
    ShowInFinder,
    OpenFile,
    Remove,
    Rule,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MoreFacts {
    pub admin: bool,
    pub remote: bool,
    pub device: bool,
    pub can_save: bool,
    pub on_device: bool,
    pub progress: bool,
}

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

pub fn rating_item(rating: Option<u8>) -> String {
    text!("book-menu-rating", rating = rating_text(rating))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatingChoice {
    pub stars: u8,
    pub label: String,
    pub chosen: bool,
}

impl RatingChoice {
    pub fn rating(&self) -> u8 {
        ryn_api::rating::from_whole_stars(self.stars)
    }
}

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

pub fn rating_first_choice(rating: Option<u8>) -> usize {
    rating_choices(rating)
        .iter()
        .position(|c| c.chosen)
        .unwrap_or(0)
}

pub fn progress_item_line(percent: Option<f32>) -> String {
    text!("book-menu-progress-line", percent = whole_percent(percent))
}

pub fn highlights_item_line(detail: &BookDetail) -> String {
    text!("book-menu-highlights-line", count = highlight_count(detail))
}

pub fn remove_from_device_line(device: &str) -> String {
    text!("book-menu-remove-device-line", device = device)
}

pub fn last_finish(detail: &BookDetail) -> Option<Timestamp> {
    detail
        .reads
        .iter()
        .filter(|r| r.outcome == ReadOutcome::Finished)
        .filter_map(|r| r.finished)
        .max()
}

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

pub fn device_short_name(device: Option<&DeviceInfo>) -> String {
    device
        .and_then(|d| d.model.clone())
        .unwrap_or_else(|| device_label(device))
}

pub fn rating_stars(rating: u8) -> String {
    let (full, part) = ryn_api::rating::split(rating);
    format!("{}{}", "★".repeat(usize::from(full)), part.sign())
}

pub fn page_of_line(detail: &BookDetail) -> Option<String> {
    reading_page(detail).map(|page| {
        text!(
            "book-page-of",
            page = page,
            pages = grouped(u64::from(detail.reading_pages().unwrap_or_default()))
        )
    })
}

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

pub fn or_not_set(value: Option<String>) -> String {
    value
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| text!("book-none").to_owned())
}

/// As loose texts, the rows below the window are reached by no key, and flat review reads only the
/// visible part.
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

pub fn names_spoken(names: &[String]) -> String {
    ryn_text::join_list(names)
}

pub fn section_change_spoken() -> &'static str {
    text!("book-section-change-spoken")
}

pub fn noted_or_not_set(value: Option<NotedValue>) -> NotedValue {
    value.unwrap_or_else(|| (text!("book-none").to_owned(), None))
}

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

/// Book IDs repeat across libraries, so a save that waits needs the library too.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReviewDraft {
    number: u64,
    pub library: Option<LibraryId>,
    pub book: Option<BookId>,
    pub saved: String,
    pub dirty: bool,
    /// The texts of books that the draft left before their save succeeded. The book of the draft is
    /// never one of them.
    unsaved: HashMap<(LibraryId, BookId), Left>,
    /// The books with a save that did not succeed yet. The library can hold its text also after a
    /// failure, which can be a lost reply.
    sent: HashMap<(LibraryId, BookId), SentSave>,
    /// The books whose text the late check of a quit has. Not in `sent`: a save can run beside it.
    /// `true`: a save of the book began since.
    in_check: Option<HashMap<(LibraryId, BookId), bool>>,
    pub(crate) waiting: Vec<WaitingNote>,
    undecided: Option<Undecided>,
    /// The review of the last load that its library did not take yet, below the ones that it replaces.
    unstored: Vec<WaitingNote>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Left {
    text: String,
    saved: String,
    undecided: Option<Undecided>,
}

impl Left {
    fn save(&self, target: BookTarget, draft: u64) -> ReviewSave {
        let Some(undecided) = &self.undecided else {
            return ReviewSave::new(target, draft, Some(self.saved.clone()), self.text.clone());
        };
        let stored = Some(undecided.stored.clone());
        let mut save = ReviewSave::new(target, draft, stored, self.text.clone());
        if self.is_taken_back() {
            save.review = review_text(Some(&undecided.stored)).map(str::to_owned);
            save.beside.clone_from(&undecided.waiting);
        } else {
            save.over.clone_from(&undecided.waiting);
        }
        save
    }

    fn is_taken_back(&self) -> bool {
        self.undecided.is_some() && self.text == self.saved
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Undecided {
    stored: String,
    waiting: Vec<WaitingNote>,
}

impl Undecided {
    fn shown(&self) -> String {
        let stored = review_text(Some(&self.stored)).map(str::to_owned);
        let mut texts = (self.waiting.iter()).map(|note| review_text(note.text.as_deref()));
        texts
            .try_fold(stored, |shown, text| {
                Some(join_notes(shown.as_deref(), text))
            })
            .flatten()
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SentSave {
    Runs,
    Failed,
    RunsAgain,
    /// A check of a quit ended meanwhile, and its text can be the later one.
    RunsBesideCheck,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewLine {
    Saved,
    Saving,
    NotSaved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewSaved {
    Done,
    Edited,
    Next(ReviewSave),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OtherReview {
    Waits {
        field: Option<String>,
        waiting: Vec<WaitingNote>,
    },
    Edited,
    Next(ReviewSave),
}

impl ReviewDraft {
    pub fn is_for(&self, library: Option<&LibraryId>, book: BookId) -> bool {
        self.book == Some(book) && self.library.as_ref() == library
    }

    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    pub(crate) fn shows_loaded_text(&self, target: &BookTarget) -> bool {
        self.is_for(Some(&target.library), target.book) && !self.dirty
    }

    pub fn load(
        &mut self,
        library: Option<LibraryId>,
        book: BookId,
        stored: &str,
    ) -> Option<String> {
        static LAST: AtomicU64 = AtomicU64::new(0);
        if self.number == 0 {
            self.number = LAST.fetch_add(1, Ordering::Relaxed) + 1;
        }
        let mut waiting = std::mem::take(&mut self.waiting);
        waiting.retain(|note| {
            let library = library.as_ref();
            library.is_some_and(|library| note.is_of(library, book, None))
        });
        let newest =
            waiting.pop_if(|newest| newest.review_step(Some(stored)) != ReviewStep::KeepBoth);
        let mut unstored = Vec::new();
        if let Some(newest) = newest {
            unstored = waiting
                .extract_if(.., |older| newest.is_over(older))
                .collect();
            unstored.push(newest);
        }
        self.unstored.clear();
        let stored =
            (unstored.last()).map_or(stored, |note| note.text.as_deref().unwrap_or_default());
        let undecided = (!waiting.is_empty()).then(|| Undecided {
            stored: stored.to_owned(),
            waiting,
        });
        let stored = (undecided.as_ref()).map_or_else(|| stored.to_owned(), Undecided::shown);
        let shown = self.saved.trim() == stored.trim() && unstored.is_empty();
        if self.is_for(library.as_ref(), book) && (self.dirty || shown) {
            if !self.dirty {
                self.undecided = undecided;
            }
            return None;
        }
        let key = library.clone().map(|library| (library, book));
        let unsaved = key.as_ref().and_then(|key| self.unsaved.remove(key));
        if let (Some(key), None, Some(in_check)) = (&key, &unsaved, &mut self.in_check) {
            in_check.remove(key);
        }
        if let (Some(key), None, false) = (&key, &unsaved, unstored.is_empty()) {
            self.sent.entry(key.clone()).or_insert(SentSave::Failed);
            self.unstored = unstored;
        }
        let shown = unsaved.unwrap_or_else(|| Left {
            text: stored.clone(),
            saved: stored,
            undecided,
        });
        self.library = library;
        self.book = Some(book);
        self.saved = shown.saved;
        self.undecided = shown.undecided;
        self.dirty = self.differs(&shown.text);
        Some(shown.text)
    }

    pub fn unstored(&self) -> &[WaitingNote] {
        &self.unstored
    }

    pub fn leave(&mut self, text: &str) -> Option<ReviewSave> {
        let save = self.save_request(text)?;
        let key = (save.target.library.clone(), save.target.book);
        self.unsaved.insert(key, self.left(text));
        Some(save)
    }

    fn left(&self, text: &str) -> Left {
        Left {
            text: text.to_owned(),
            saved: self.saved.clone(),
            undecided: self.undecided.clone(),
        }
    }

    pub fn unsaved_saves(&self, field: &str) -> Vec<ReviewSave> {
        let left = self.unsaved.iter().map(|((library, book), left)| {
            let target = BookTarget {
                library: library.clone(),
                book: *book,
            };
            left.save(target, self.number)
        });
        left.chain(self.save_request(field)).collect()
    }

    /// Only for the end of the window or of the app, where no reply can come.
    pub fn take_unsaved(&mut self, field: &str) -> Vec<ReviewSave> {
        let saves = self.unsaved_saves(field);
        self.unsaved.clear();
        self.sent.clear();
        self.in_check = None;
        self.saved = field.to_owned();
        self.dirty = false;
        self.undecided = None;
        saves
    }

    pub fn flushes_before(&self, library: Option<&LibraryId>, book: BookId) -> bool {
        self.book.is_some() && !self.is_for(library, book) && self.dirty
    }

    pub fn edited(&mut self, text: &str) -> bool {
        self.dirty = self.differs(text);
        self.dirty
    }

    pub fn waits_for_decision(&self) -> bool {
        self.undecided.is_some() && !self.dirty
    }

    fn differs(&self, text: &str) -> bool {
        let key = self.library.clone().zip(self.book);
        let is_sent = |key| self.sent.contains_key(&key) || self.check_has(&key);
        text != self.saved || key.is_some_and(is_sent)
    }

    pub fn to_save(&self, text: &str) -> Option<String> {
        let is_changed = !self.waits_for_decision() && self.differs(text);
        (self.book.is_some() && is_changed).then(|| text.to_owned())
    }

    pub fn begin_check(&mut self, field: &str) {
        let saves = self.unsaved_saves(field).into_iter();
        let books = saves.map(|save| ((save.target.library, save.target.book), false));
        self.in_check = Some(books.collect());
    }

    /// `false`: the check was not late, or it had no review.
    pub fn end_check(&mut self) -> bool {
        self.in_check.take().is_some_and(|books| !books.is_empty())
    }

    fn check_has(&self, key: &(LibraryId, BookId)) -> bool {
        let books = self.in_check.as_ref();
        books.is_some_and(|books| books.contains_key(key))
    }

    /// Also `true` if the check was not late: no field changed since.
    pub(crate) fn takes_check_of(&self, target: &BookTarget) -> bool {
        self.in_check.is_none() || self.check_has(&(target.library.clone(), target.book))
    }

    /// The replies of a save and of a check do not tell which text the library took last. If both ran,
    /// or if the check got no reply, the text of the user goes again.
    pub fn end_check_of(
        &mut self,
        in_library: &[ReviewSave],
        without_reply: &[ReviewSave],
        current: &str,
    ) -> (Vec<(BookTarget, ReviewSaved)>, bool) {
        let mut ended = Vec::new();
        let in_library = in_library.iter().map(|save| (save, true));
        let without_reply = without_reply.iter().map(|save| (save, false));
        for (save, has_reply) in in_library.chain(without_reply) {
            let target = &save.target;
            if !self.takes_check_of(target) {
                continue;
            }
            let key = (target.library.clone(), target.book);
            let in_check = self.in_check.as_ref();
            let began = in_check.is_some_and(|books| books.get(&key) == Some(&true));
            let runs = (self.sent.get(&key)).is_some_and(|sent| *sent != SentSave::Failed);
            if runs || began || !has_reply {
                self.sent.insert(key.clone(), SentSave::RunsBesideCheck);
            }
            if has_reply && !runs {
                ended.push((target.clone(), self.saved(target, &save.text, current)));
                continue;
            }
            if has_reply {
                self.library_took(&key, &save.text);
            }
            if !runs {
                self.end_sent(&key);
            }
        }
        (ended, self.end_check())
    }

    fn library_took(&mut self, key: &(LibraryId, BookId), text: &str) {
        let (saved, undecided) = if self.is_for(Some(&key.0), key.1) {
            (&mut self.saved, &mut self.undecided)
        } else if let Some(left) = self.unsaved.get_mut(key) {
            (&mut left.saved, &mut left.undecided)
        } else {
            return;
        };
        let is_taken_back = undecided.is_some() && saved == text;
        if !is_taken_back {
            text.clone_into(saved);
            *undecided = None;
        }
    }

    /// `true`: the library can have another text than the one of this save.
    fn end_sent(&mut self, key: &(LibraryId, BookId)) -> bool {
        let is_beside_check = self.sent.remove(key) == Some(SentSave::RunsBesideCheck);
        let has_text = self.is_for(Some(&key.0), key.1) || self.unsaved.contains_key(key);
        if is_beside_check && has_text {
            self.sent.insert(key.clone(), SentSave::Failed);
        }
        is_beside_check && has_text
    }

    /// `false` while a save of the book runs.
    pub fn begin_save(&mut self, save: &ReviewSave) -> bool {
        let key = (save.target.library.clone(), save.target.book);
        let next = match self.sent.get(&key) {
            None => SentSave::Runs,
            Some(SentSave::Failed) => SentSave::RunsAgain,
            Some(SentSave::Runs | SentSave::RunsAgain | SentSave::RunsBesideCheck) => return false,
        };
        if let Some(began) = (self.in_check.as_mut()).and_then(|books| books.get_mut(&key)) {
            *began = true;
        }
        self.sent.insert(key, next);
        true
    }

    pub fn save_failed(&mut self, target: &BookTarget) {
        let key = (target.library.clone(), target.book);
        self.sent.insert(key, SentSave::Failed);
    }

    pub fn line(&self) -> ReviewLine {
        let key = self.library.clone().zip(self.book);
        match key.and_then(|key| self.sent.get(&key)) {
            Some(SentSave::Failed | SentSave::RunsAgain) => ReviewLine::NotSaved,
            _ if self.dirty => ReviewLine::Saving,
            _ if self.waits_for_decision() => ReviewLine::NotSaved,
            _ => ReviewLine::Saved,
        }
    }

    pub fn save_request(&self, text: &str) -> Option<ReviewSave> {
        let target = BookTarget {
            library: self.library.clone()?,
            book: self.book?,
        };
        Some(self.left(&self.to_save(text)?).save(target, self.number))
    }

    pub fn save_not_sent(&mut self, target: &BookTarget, current: &str) -> bool {
        self.sent.remove(&(target.library.clone(), target.book));
        self.is_for(Some(&target.library), target.book) && self.edited(current)
    }

    pub fn saved(&mut self, target: &BookTarget, text: &str, current: &str) -> ReviewSaved {
        let key = (target.library.clone(), target.book);
        let is_unsure = self.end_sent(&key);
        self.library_took(&key, text);
        if self.is_for(Some(&target.library), target.book) {
            self.dirty = is_unsure || current != text;
            return if self.dirty {
                ReviewSaved::Edited
            } else {
                ReviewSaved::Done
            };
        }
        match self.unsaved.get(&key) {
            Some(newer) if is_unsure || newer.text != text => {
                ReviewSaved::Next(newer.save(target.clone(), self.number))
            }
            _ => {
                self.unsaved.remove(&key);
                ReviewSaved::Done
            }
        }
    }

    pub(crate) fn other_review(
        &mut self,
        target: &BookTarget,
        sent: &str,
        review: Option<String>,
        waiting: Vec<WaitingNote>,
        current: &str,
    ) -> OtherReview {
        let key = (target.library.clone(), target.book);
        let has_failed = matches!(
            self.sent.remove(&key),
            Some(SentSave::RunsAgain | SentSave::RunsBesideCheck)
        ) || self.check_has(&key);
        let is_open = self.is_for(Some(&target.library), target.book);
        let mut left = if is_open {
            self.left(current)
        } else if let Some(left) = self.unsaved.get(&key) {
            left.clone()
        } else {
            let field = None;
            return OtherReview::Waits { field, waiting };
        };
        let is_taken_back = left.text == left.saved;
        let has_sent = waiting.is_empty()
            && left.undecided.is_some()
            && !(sent.trim().is_empty() || sent == left.saved);
        let waiting = if left.text == sent {
            waiting
        } else if is_taken_back && !has_failed && !has_sent {
            left.undecided.map_or_else(Vec::new, |shown| shown.waiting)
        } else {
            if has_sent {
                left.saved = sent.to_owned();
                left.undecided = None;
            }
            return self.after_other_review(target, left, is_open);
        };
        if !is_open {
            self.unsaved.remove(&key);
            let field = None;
            return OtherReview::Waits { field, waiting };
        }
        // This review is newer than the text of a check that still runs.
        if let Some(in_check) = &mut self.in_check {
            in_check.remove(&key);
        }
        let undecided = Undecided {
            stored: review.unwrap_or_default(),
            waiting,
        };
        let waiting = undecided.waiting.clone();
        self.saved = undecided.shown();
        self.undecided = (!waiting.is_empty()).then_some(undecided);
        self.dirty = false;
        OtherReview::Waits {
            field: Some(self.saved.clone()),
            waiting,
        }
    }

    fn after_other_review(
        &mut self,
        target: &BookTarget,
        left: Left,
        is_open: bool,
    ) -> OtherReview {
        let key = (target.library.clone(), target.book);
        self.sent.insert(key.clone(), SentSave::Failed);
        if is_open {
            self.saved = left.saved;
            self.undecided = left.undecided;
            self.dirty = true;
            return OtherReview::Edited;
        }
        let save = left.save(target.clone(), self.number);
        self.unsaved.insert(key, left);
        OtherReview::Next(save)
    }

    pub(crate) fn of_library(&self) -> &str {
        (self.undecided.as_ref()).map_or(&self.saved, |undecided| &undecided.stored)
    }

    pub(crate) fn waiting_in_field(&self) -> Vec<WaitingNote> {
        (self.undecided.as_ref()).map_or_else(Vec::new, |undecided| undecided.waiting.clone())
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
#[path = "mod_review_undecided_tests.rs"]
mod review_undecided_tests;
#[cfg(test)]
#[path = "mod_review_unsaved_tests.rs"]
mod review_unsaved_tests;
#[cfg(test)]
#[path = "mod_tests.rs"]
pub(crate) mod tests;
