//! The words and numbers that every screen shows: dates, durations, counts, and labels.
//! Pure functions, except that a date reads the time zone of this computer
//! ([`ryn_api::local_offset`]). The words are messages of `locales/en/format.ftl`. The
//! parts of one date join with no-break spaces (U+00A0), so that a line never breaks
//! inside a date ("20 / Oct"): "20 Oct". The month of a date is joined too
//! ("8\u{2060}月", `ryn_api::text_units::joined`). `ryn_view::stats::range_title` gives the
//! rule of a range of dates.

use ryn_api::{BookRow, DeviceInfo, Level, ReadingStatus, Timestamp};
use ryn_text::text;

pub use ryn_api::group_digits as grouped;
pub use ryn_api::{ChangeKind, FacetKind, PrimaryAction, language_name};

pub fn pages(count: Option<u32>, estimated: bool) -> Option<String> {
    count.map(|p| {
        if estimated {
            text!("format-pages-estimated", count = p)
        } else {
            text!("format-pages", count = p)
        }
    })
}

/// An estimated count of pages alone, the value of a row: "~880", "約880" in Japanese.
/// `pages` is the count with its group separator. Each estimate of pages takes it: do not
/// write `format!("~{n}")`. A field that shows the estimate reads that form back
/// (`ryn_api::details::parse_page_count`).
pub fn page_count_estimated(pages: &str) -> String {
    text!("format-page-count-estimated", pages = pages)
}

/// The name of a language in that language, for the Filter menu and its chips: "தமிழ்",
/// "Français".
/// A language without one here takes its English name.
pub fn own_language_name(code: &str) -> &str {
    match code {
        "eng" | "en" => text!("format-language-own-eng"),
        "tam" | "ta" => text!("format-language-own-tam"),
        "fra" | "fre" | "fr" => text!("format-language-own-fra"),
        "deu" | "ger" | "de" => text!("format-language-own-deu"),
        "spa" | "es" => text!("format-language-own-spa"),
        "ita" | "it" => text!("format-language-own-ita"),
        "por" | "pt" => text!("format-language-own-por"),
        "nld" | "dut" | "nl" => text!("format-language-own-nld"),
        "rus" | "ru" => text!("format-language-own-rus"),
        "jpn" | "ja" => text!("format-language-own-jpn"),
        "zho" | "chi" | "zh" => text!("format-language-own-zho"),
        "hin" | "hi" => text!("format-language-own-hin"),
        "mal" | "ml" => text!("format-language-own-mal"),
        "tel" | "te" => text!("format-language-own-tel"),
        "kan" | "kn" => text!("format-language-own-kan"),
        "ben" | "bn" => text!("format-language-own-ben"),
        "ara" | "ar" => text!("format-language-own-ara"),
        "kor" | "ko" => text!("format-language-own-kor"),
        "swe" | "sv" => text!("format-language-own-swe"),
        "pol" | "pl" => text!("format-language-own-pol"),
        "ces" | "cze" | "cs" => text!("format-language-own-ces"),
        "fin" | "fi" => text!("format-language-own-fin"),
        "lat" | "la" => text!("format-language-own-lat"),
        "grc" | "ell" | "gre" | "el" => text!("format-language-own-ell"),
        other => language_name(other),
    }
}

pub fn time_read(seconds: Option<u64>) -> Option<String> {
    seconds
        .filter(|s| *s >= 60)
        .map(|s| text!("format-time-read", duration = duration(Some(s))))
}

pub fn time_left(seconds: Option<u64>) -> Option<String> {
    let s = seconds?;
    Some(if s >= 3600 {
        text!(
            "format-time-left-hours",
            hours = s.saturating_add(1800) / 3600
        )
    } else {
        text!("format-time-left-minutes", minutes = (s / 60).max(1))
    })
}

/// A whole percent in the form of the language: "22%", "22 %" in German
/// ([`ryn_text::percent`]).
pub fn whole_percent(value: Option<f32>) -> String {
    ryn_text::percent(format!("{:.0}", value.unwrap_or(0.0).floor()))
}

pub fn read_label(row: &BookRow) -> &'static str {
    if row.in_progress() {
        text!("format-continue-reading")
    } else {
        text!("format-read")
    }
}

pub fn device_label(device: Option<&DeviceInfo>) -> String {
    if device.is_some_and(|d| d.kind == ryn_api::DeviceKind::Kindle) {
        // Not UI text: the name of a device, the same in each language.
        return "Kindle".to_owned();
    }
    device
        .and_then(|d| d.model.as_deref())
        .and_then(|m| m.split_whitespace().next())
        .map(str::to_owned)
        .unwrap_or_else(|| text!("format-device").to_owned())
}

pub fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

pub fn month_year(at: Timestamp) -> String {
    match date_parts(at) {
        Some((_, month, year)) => format!("{month}\u{a0}{year}"),
        None => at.date_string(),
    }
}

pub fn day_month_year(at: Timestamp) -> String {
    match date_parts(at) {
        Some((day, month, year)) => format!("{day}\u{a0}{month}\u{a0}{year}"),
        None => at.date_string(),
    }
}

/// A date that is a day already (midnight UTC), for example the date read of a reading
/// service: "27 Nov 2026" by its UTC date, in each time zone.
pub fn date_of_day(at: Timestamp) -> String {
    match utc_date_parts(at) {
        Some((day, month, year)) => format!("{day}\u{a0}{month}\u{a0}{year}"),
        None => at.date_string(),
    }
}

/// A date in a list, as near as it is to `now`: "Today", "Yesterday", "9 Oct" this
/// year, "2 Dec 2025" before it, "–" for none. Days are the days of this computer
/// ([`Timestamp::local_day`]), the days that Stats counts.
pub fn short_date(value: Option<Timestamp>, now: Timestamp) -> String {
    let Some(at) = value else {
        return "–".to_owned();
    };
    let days = local_day(now) - local_day(at);
    match (days, date_parts(at), date_parts(now)) {
        (0, ..) => text!("format-today").to_owned(),
        (1, ..) => text!("format-yesterday").to_owned(),
        (_, Some((day, month, year)), Some((_, _, this_year))) if year == this_year => {
            format!("{day}\u{a0}{month}")
        }
        (_, Some((day, month, year)), _) => format!("{day}\u{a0}{month}\u{a0}{year}"),
        _ => at.date_string(),
    }
}

/// A date as a day of this computer, without the words of today and yesterday: "28 Nov"
/// this year, "2 Dec 2025" before it.
pub fn day_and_month(at: Timestamp, now: Timestamp) -> String {
    match (date_parts(at), date_parts(now)) {
        (Some((day, month, year)), Some((_, _, this_year))) if year == this_year => {
            format!("{day}\u{a0}{month}")
        }
        (Some((day, month, year)), _) => format!("{day}\u{a0}{month}\u{a0}{year}"),
        _ => at.date_string(),
    }
}

/// A date in a list of times that the caller already moved to the clock of a time zone:
/// [`short_date`] by UTC days.
pub(crate) fn short_date_on_clock(value: Option<Timestamp>, now: Timestamp) -> String {
    let Some(at) = value else {
        return "–".to_owned();
    };
    const DAY: i64 = 86_400_000;
    let days = now.0.div_euclid(DAY) - at.0.div_euclid(DAY);
    match (days, utc_date_parts(at), utc_date_parts(now)) {
        (0, ..) => text!("format-today").to_owned(),
        (1, ..) => text!("format-yesterday").to_owned(),
        (_, Some((day, month, year)), Some((_, _, this_year))) if year == this_year => {
            format!("{day}\u{a0}{month}")
        }
        (_, Some((day, month, year)), _) => format!("{day}\u{a0}{month}\u{a0}{year}"),
        _ => at.date_string(),
    }
}

/// The day of `at` on this computer, in days since 1970-01-01.
fn local_day(at: Timestamp) -> i64 {
    at.local_day(ryn_api::local_offset)
}

/// The day, the short month, and the year of `at` on this computer.
pub(crate) fn date_parts(at: Timestamp) -> Option<(u32, &'static str, String)> {
    utc_date_parts(Timestamp(local_day(at).saturating_mul(86_400_000)))
}

/// The day, the short month, and the year of the UTC date of `at`.
fn utc_date_parts(at: Timestamp) -> Option<(u32, &'static str, String)> {
    let date = at.date_string();
    let month = date
        .get(5..7)
        .and_then(|m| m.parse::<usize>().ok())
        .and_then(month_short)?;
    let day = date.get(8..10)?.parse::<u32>().ok()?;
    Some((day, month, date.get(..4)?.to_owned()))
}

/// The short name of `month` (1 to 12): "Jan". A line never breaks inside it
/// (`ryn_api::text_units::joined`): "8月" stays whole in a date.
fn month_short(month: usize) -> Option<&'static str> {
    Some(ryn_api::text_units::joined(match month {
        1 => text!("format-month-short-1"),
        2 => text!("format-month-short-2"),
        3 => text!("format-month-short-3"),
        4 => text!("format-month-short-4"),
        5 => text!("format-month-short-5"),
        6 => text!("format-month-short-6"),
        7 => text!("format-month-short-7"),
        8 => text!("format-month-short-8"),
        9 => text!("format-month-short-9"),
        10 => text!("format-month-short-10"),
        11 => text!("format-month-short-11"),
        12 => text!("format-month-short-12"),
        _ => return None,
    }))
}

/// Where an image of `image_width` x `image_height` goes to cover a box of `width` x
/// `height`, cropped at its centre: its left and top in the box, and its size.
pub fn cover_crop(
    image_width: f32,
    image_height: f32,
    width: f32,
    height: f32,
) -> (f32, f32, f32, f32) {
    if image_width <= 0. || image_height <= 0. {
        return (0., 0., width, height);
    }
    let scale = (width / image_width).max(height / image_height);
    let (w, h) = (image_width * scale, image_height * scale);
    ((width - w) / 2., (height - h) / 2., w, h)
}

/// One of the five stars of a rating: the quarters of the star that are on, 0 to 4. A
/// star in part is on from its left edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Star(pub u8);

impl Star {
    pub const FULL: Star = Star(ryn_api::rating::QUARTERS);
    pub const EMPTY: Star = Star(0);

    pub fn is_full(self) -> bool {
        self.0 >= ryn_api::rating::QUARTERS
    }

    /// The star is on in part: a quarter, a half, or three quarters.
    pub fn is_part(self) -> bool {
        self.0 > 0 && !self.is_full()
    }

    /// The share of the width of the star that is on, from its left edge: 0.75 for three
    /// quarters.
    pub fn share(self) -> f32 {
        f32::from(self.0.min(ryn_api::rating::QUARTERS)) / f32::from(ryn_api::rating::QUARTERS)
    }
}

/// The five stars of a rating in quarter stars: 15 is three full stars, three quarters of
/// a star, and an empty star.
pub fn stars(rating: Option<u8>) -> [Star; 5] {
    ryn_api::rating::fills(rating).map(Star)
}

pub fn percent(value: Option<f32>) -> String {
    match value {
        Some(p) if p.fract() == 0.0 => ryn_text::percent(format!("{p:.0}")),
        Some(p) => ryn_text::percent(format!("{p:.1}")),
        None => "–".to_owned(),
    }
}

pub fn date(value: Option<Timestamp>) -> String {
    value
        .map(Timestamp::date_string)
        .unwrap_or_else(|| "–".to_owned())
}

pub fn duration(seconds: Option<u64>) -> String {
    match seconds {
        Some(s) if s >= 3600 => text!(
            "format-duration-hours",
            hours = s / 3600,
            minutes = (s % 3600) / 60
        ),
        Some(s) => text!("format-duration-minutes", minutes = s / 60),
        None => "–".to_owned(),
    }
}

pub fn status_label(status: Option<ReadingStatus>) -> &'static str {
    status
        .map(ReadingStatus::label)
        .unwrap_or(text!("format-no-status"))
}

/// A drawn line in words: a comma for each middle dot ("21 books, 13 MB").
pub fn spoken_line(line: &str) -> String {
    line.replace(" · ", ", ")
}

/// A count of books: "1 book", "1,204 books". Do not write another helper that adds "s".
pub fn books_text(n: u64) -> String {
    text!("format-books", count = n, shown = grouped(n))
}

pub fn switcher_line(
    connection: &ryn_api::Connection,
    books: Option<u64>,
    had_books: bool,
) -> String {
    if connection.shows_another_mac() {
        let level = connection.effective_level();
        return format!("{} · {}", connection.name, level_label(level));
    }
    books_line(books, had_books)
}

pub fn books_line(books: Option<u64>, had_books: bool) -> String {
    match books {
        Some(0) if had_books => text!("format-no-books").into(),
        Some(0) => text!("format-no-books-yet").into(),
        Some(n) => books_text(n),
        None => String::new(),
    }
}

pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = |w: &str| {
        w.chars()
            .next()
            .map(|c| c.to_uppercase().collect::<String>())
    };
    match words.as_slice() {
        [] => String::new(),
        [one] => first(one).unwrap_or_default(),
        [a, b, ..] => format!(
            "{}{}",
            first(a).unwrap_or_default(),
            first(b).unwrap_or_default()
        ),
    }
}

pub fn level_label(level: Level) -> &'static str {
    level.label()
}

pub fn ago(then: Timestamp, now: Timestamp) -> String {
    let minutes = now.0.saturating_sub(then.0).max(0) / 60_000;
    match minutes {
        0 => text!("format-just-now").to_owned(),
        1..=59 => text!("format-minutes-ago", minutes = minutes),
        60..=1439 => text!("format-hours-ago", hours = minutes / 60),
        _ => text!("format-days-ago", days = minutes / 1440),
    }
}

pub fn macs_connected(count: u32) -> String {
    text!("format-macs-connected", count = count)
}

/// A rating in words, for a screen reader: "3.75 of 5 stars", "4.5 of 5 stars", or "No
/// rating".
pub fn rating_words(rating: Option<u8>) -> String {
    match rating
        .map(|r| r.min(ryn_api::rating::MAX))
        .filter(|r| *r > 0)
    {
        None => text!("format-no-rating").to_owned(),
        Some(quarters) => text!(
            "format-rating-stars",
            stars = ryn_api::rating::stars_number(quarters)
        ),
    }
}

/// The name of a book for a screen reader: "Title, by Author, Reading, 34 %"
/// ("Middlemarch, by George Eliot, Reading, 34 %"). A book of the grid or the list says it.
/// The status and the share read come only if the book has them.
pub fn book_spoken(
    title: &str,
    authors: &[String],
    status: Option<ReadingStatus>,
    percent_read: Option<f32>,
) -> String {
    let mut out = title.to_owned();
    if let Some((first, rest)) = authors.split_first() {
        let names = rest.iter().fold(first.clone(), |names, author| {
            text!(
                "format-book-spoken-authors-and",
                authors = names,
                author = author.as_str()
            )
        });
        out = text!("format-book-spoken-by", title = out, authors = names);
    }
    if let Some(status) = status {
        out = text!(
            "format-book-spoken-status",
            book = out,
            status = status.label()
        );
    }
    if let Some(percent) = percent_read.filter(|p| *p > 0.0 && *p < 100.0) {
        out = text!(
            "format-book-spoken-percent",
            book = out,
            percent = percent.round().to_string()
        );
    }
    out
}

#[cfg(test)]
#[path = "format_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "format_spoken_tests.rs"]
mod spoken_tests;
