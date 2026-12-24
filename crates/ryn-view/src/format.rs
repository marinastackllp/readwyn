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

/// `ryn_api::details::parse_page_count` reads this form back.
pub fn page_count_estimated(pages: &str) -> String {
    text!("format-page-count-estimated", pages = pages)
}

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
        "ell" | "gre" | "el" => text!("format-language-own-ell"),
        "grc" => text!("format-language-own-grc"),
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

/// `at` is a day already (midnight UTC), so its UTC date is right in each time zone.
pub fn date_of_day(at: Timestamp) -> String {
    match utc_date_parts(at) {
        Some((day, month, year)) => format!("{day}\u{a0}{month}\u{a0}{year}"),
        None => at.date_string(),
    }
}

pub fn short_date(value: Option<Timestamp>, now: Timestamp) -> String {
    let Some(at) = value else {
        return "–".to_owned();
    };
    match (days_between(at, now), date_parts(at), date_parts(now)) {
        (0, ..) => text!("format-today").to_owned(),
        (1, ..) => text!("format-yesterday").to_owned(),
        (_, Some((day, month, year)), Some((_, _, this_year))) if year == this_year => {
            format!("{day}\u{a0}{month}")
        }
        (_, Some((day, month, year)), _) => format!("{day}\u{a0}{month}\u{a0}{year}"),
        _ => at.date_string(),
    }
}

pub fn day_and_month(at: Timestamp, now: Timestamp) -> String {
    match (date_parts(at), date_parts(now)) {
        (Some((day, month, year)), Some((_, _, this_year))) if year == this_year => {
            format!("{day}\u{a0}{month}")
        }
        (Some((day, month, year)), _) => format!("{day}\u{a0}{month}\u{a0}{year}"),
        _ => at.date_string(),
    }
}

/// The caller already moved both times to the clock of a time zone, so the days are UTC days.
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

pub(crate) fn days_between(at: Timestamp, now: Timestamp) -> i64 {
    local_day(now) - local_day(at)
}

fn local_day(at: Timestamp) -> i64 {
    at.local_day(ryn_api::local_offset)
}

pub(crate) fn date_parts(at: Timestamp) -> Option<(u32, &'static str, String)> {
    utc_date_parts(Timestamp(local_day(at).saturating_mul(86_400_000)))
}

fn utc_date_parts(at: Timestamp) -> Option<(u32, &'static str, String)> {
    let date = at.date_string();
    let month = date
        .get(5..7)
        .and_then(|m| m.parse::<usize>().ok())
        .and_then(month_short)?;
    let day = date.get(8..10)?.parse::<u32>().ok()?;
    Some((day, month, date.get(..4)?.to_owned()))
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Star(pub u8);

impl Star {
    pub const FULL: Star = Star(ryn_api::rating::QUARTERS);
    pub const EMPTY: Star = Star(0);

    pub fn is_full(self) -> bool {
        self.0 >= ryn_api::rating::QUARTERS
    }

    pub fn is_part(self) -> bool {
        self.0 > 0 && !self.is_full()
    }

    pub fn share(self) -> f32 {
        f32::from(self.0.min(ryn_api::rating::QUARTERS)) / f32::from(ryn_api::rating::QUARTERS)
    }
}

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

pub fn spoken_line(line: &str) -> String {
    line.replace(" · ", ", ")
}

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
