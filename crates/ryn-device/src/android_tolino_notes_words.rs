//! The words of `notes.txt` in each language and firmware of an Android Tolino: the words
//! of the kinds, the page phrase, the phrases before the date, and the form of the date.
//! This table is the only place of the data of a language (`docs/devices/kobo.md`, "The
//! Android Tolinos").
//!
//! The words follow the private note `tolino.md`. A new language or a new firmware form is
//! a new row, and no other code changes.

use ryn_api::Timestamp;

use super::EntryKind;

/// The order of the day and the month of a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DateOrder {
    DayMonthYear,
    MonthDayYear,
}

/// The words of one language, in the firmware versions of `firmware`.
pub(super) struct Language {
    /// The language and the firmware versions of the row, for the tests and the docs.
    #[allow(dead_code)]
    pub name: &'static str,
    /// The words that start the line of facts of a highlight, a note, and a bookmark.
    pub highlight: &'static str,
    pub note: &'static str,
    pub bookmark: &'static str,
    /// The phrase between the kind word and the page.
    pub page: &'static str,
    /// The phrase before the date of a new entry, and of a saved change of a highlight.
    pub added: &'static str,
    pub changed: &'static str,
    pub date_order: DateOrder,
    /// The character between the numbers of the date.
    pub date_mark: char,
    /// The text between the date and the time.
    pub time_mark: &'static str,
}

// Not UI text: the words of the export file of a device, data that the app reads.
pub(super) const LANGUAGES: &[Language] = &[
    Language {
        name: "English",
        highlight: "Highlight",
        note: "Note",
        bookmark: "Bookmark",
        page: "\u{a0}on page\u{a0}",
        added: "Added on\u{a0}",
        changed: "Changed on\u{a0}",
        date_order: DateOrder::MonthDayYear,
        date_mark: '/',
        time_mark: " | ",
    },
    Language {
        name: "German",
        highlight: "Markierung",
        note: "Notiz",
        bookmark: "Lesezeichen",
        page: "\u{a0}auf Seite\u{a0}",
        added: "Hinzugefügt am\u{a0}",
        changed: "Geändert am\u{a0}",
        date_order: DateOrder::DayMonthYear,
        date_mark: '.',
        time_mark: " | ",
    },
    Language {
        name: "French",
        highlight: "Surlignement",
        note: "Note",
        bookmark: "Signet",
        page: "\u{a0}en page\u{a0}",
        added: "Ajouté le\u{a0}",
        changed: "Modifié le\u{a0}",
        date_order: DateOrder::DayMonthYear,
        date_mark: '.',
        time_mark: " | ",
    },
    Language {
        name: "Spanish",
        highlight: "Selección",
        note: "Nota",
        bookmark: "Marcadores",
        page: "\u{a0}en la página\u{a0}",
        added: "Agregado el\u{a0}",
        changed: "Modificado el\u{a0}",
        date_order: DateOrder::DayMonthYear,
        date_mark: '.',
        time_mark: " | ",
    },
    Language {
        name: "Italian, 1.6.0 to 1.7.2",
        highlight: "Contrassegno",
        note: "Appunto",
        bookmark: "Segnalibro",
        page: "\u{a0}a pagina\u{a0}",
        added: "Aggiunto il\u{a0}",
        changed: "Modificato il\u{a0}",
        date_order: DateOrder::DayMonthYear,
        date_mark: '.',
        time_mark: " | ",
    },
    Language {
        name: "Italian, from 1.8.0",
        highlight: "Evidenziazione",
        note: "Nota",
        bookmark: "Segnalibro",
        page: "\u{a0}a pagina\u{a0}",
        added: "Aggiunto il\u{a0}",
        changed: "Modificato il\u{a0}",
        date_order: DateOrder::DayMonthYear,
        date_mark: '.',
        time_mark: " | ",
    },
    Language {
        name: "Dutch",
        highlight: "Markering",
        note: "Notitie",
        bookmark: "Bladwijzer",
        page: "\u{a0}op pagina\u{a0}",
        added: "Toegevoegd op\u{a0}",
        changed: "Gewijzigd op\u{a0}",
        date_order: DateOrder::DayMonthYear,
        date_mark: '/',
        time_mark: " | ",
    },
    Language {
        name: "Dutch (Belgium), 1.6.0 to 1.7.2",
        highlight: "Markering",
        note: "Notitie",
        bookmark: "Bladwijzer",
        page: "op pagina",
        added: "Toegevoegd aan",
        changed: "Gewijzigd op",
        date_order: DateOrder::DayMonthYear,
        date_mark: '/',
        time_mark: " \u{2014} ",
    },
    Language {
        name: "Dutch (Belgium), 1.8.0 to 13.2.1",
        highlight: "Markering",
        note: "Notitie",
        bookmark: "Bladwijzer",
        page: "\u{a0}op pagina\u{a0}",
        added: "Toegevoegd op\u{a0}",
        changed: "Gewijzigd op\u{a0}",
        date_order: DateOrder::DayMonthYear,
        date_mark: '/',
        time_mark: " \u{2014} ",
    },
];

/// What the line of facts gives.
#[derive(Debug, PartialEq)]
pub(super) struct Facts<'a> {
    pub kind: EntryKind,
    /// The first and the last page of the device, if the line has a page part.
    pub pages: Option<(u32, u32)>,
    /// The text after the page part (after its colon and its space), or right after the
    /// kind word if the line has no page part: the first line of the note text, or the
    /// bookmark name in its quotation marks.
    pub rest: &'a str,
}

/// The facts of the line of facts `line`: a kind word of a row, then the page part of the
/// same row (its page phrase, the page or the page range, a colon, and a space), if the
/// line has one. A row whose page part the line has comes before a row with only the kind
/// word. `None` if no kind word of the table starts the line.
pub(super) fn facts(line: &str) -> Option<Facts<'_>> {
    let mut bare = None;
    for language in LANGUAGES {
        let kinds = [
            (language.highlight, EntryKind::Highlight),
            (language.note, EntryKind::Note),
            (language.bookmark, EntryKind::Bookmark),
        ];
        for (word, kind) in kinds {
            let Some(after) = line.strip_prefix(word) else {
                continue;
            };
            if let Some((pages, rest)) = after.strip_prefix(language.page).and_then(page_part) {
                return Some(Facts {
                    kind,
                    pages: Some(pages),
                    rest,
                });
            }
            // The longest kind word that starts the line, if no row has a page part.
            if bare.as_ref().is_none_or(|(len, _)| word.len() > *len) {
                bare = Some((
                    word.len(),
                    Facts {
                        kind,
                        pages: None,
                        rest: after,
                    },
                ));
            }
        }
    }
    bare.map(|(_, facts)| facts)
}

/// The page or the page range at the start of `text` (`12` or `12-13`, without spaces),
/// then the colon and the space, and the text after them. The device trims nothing, but a
/// program on a computer can cut the space at the end of the line: a colon at the end
/// counts too.
fn page_part(text: &str) -> Option<((u32, u32), &str)> {
    let digits = |s: &str| s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let len = digits(text);
    let first: u32 = text[..len].parse().ok()?;
    let mut after = &text[len..];
    let mut last = first;
    if let Some(range) = after.strip_prefix('-') {
        let len = digits(range);
        last = range[..len].parse().ok()?;
        after = &range[len..];
    }
    let rest = after
        .strip_prefix(": ")
        .or_else(|| (after == ":").then_some(""))?;
    Some(((first, last.max(first)), rest))
}

/// The date of the date line `line`: the added or the changed phrase of a row, then the
/// date and the time in the form of the same row. The time is in the time zone of this
/// computer: the device writes its local time without a zone. `None` if no row gives the
/// phrase and the form of the line.
pub(super) fn date_line(line: &str) -> Option<Timestamp> {
    LANGUAGES.iter().find_map(|language| {
        [language.added, language.changed]
            .into_iter()
            .find_map(|phrase| date_of(language, line.strip_prefix(phrase)?))
    })
}

/// The date of `text` in the form of `language`: two digits of the day and two of the month
/// in the order of the language, four digits of the year, the time mark, the hour from 0 to
/// 23, a colon, and two digits of the minutes.
fn date_of(language: &Language, text: &str) -> Option<Timestamp> {
    let (date, time) = text.split_once(language.time_mark)?;
    let number = |s: &str, lens: &[usize]| -> Option<i64> {
        (lens.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse().ok())
            .flatten()
    };
    let parts: Vec<&str> = date.split(language.date_mark).collect();
    let [a, b, year] = parts.as_slice() else {
        return None;
    };
    let (a, b, year) = (number(a, &[2])?, number(b, &[2])?, number(year, &[4])?);
    let (month, day) = match language.date_order {
        DateOrder::DayMonthYear => (b, a),
        DateOrder::MonthDayYear => (a, b),
    };
    let (hour, minute) = time.split_once(':')?;
    let (hour, minute) = (number(hour, &[1, 2])?, number(minute, &[2])?);
    let small = |n: i64| i8::try_from(n).ok();
    let local = jiff::civil::DateTime::new(
        i16::try_from(year).ok()?,
        small(month)?,
        small(day)?,
        small(hour)?,
        small(minute)?,
        0,
        0,
    )
    .ok()?;
    let zoned = local.to_zoned(jiff::tz::TimeZone::system()).ok()?;
    Some(Timestamp(zoned.timestamp().as_millisecond()))
}
