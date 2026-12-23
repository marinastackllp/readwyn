//! The sample data of the Library health boards (`HealthDuplicates.dc.html`,
//! `HealthMerge.dc.html`, `HealthChecks.dc.html`, `HealthFixCase.dc.html`,
//! `HealthOneName.dc.html`) and of the review of "Add books"
//! (`ImportDuplicates.dc.html`).

use std::path::PathBuf;

use ryn_api::health::*;
use ryn_api::{BookId, BookRow, Format, ReadingStatus, Timestamp};

use super::rows_for;

fn at(date: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{date}T10:00:00Z")).unwrap()
}

fn row(title: &str) -> BookRow {
    rows_for("")
        .into_iter()
        .find(|r| r.title == title)
        .unwrap_or_else(|| panic!("no book {title}"))
}

#[allow(clippy::too_many_arguments)]
fn book(
    id: u64,
    title: &str,
    author: &str,
    formats: Vec<Format>,
    size: u64,
    added: &str,
    status: Option<ReadingStatus>,
    percent: Option<f32>,
    highlights: u32,
    shelves: &[&str],
) -> DuplicateBook {
    let mut row = row(title);
    row.id = BookId(id);
    row.authors = vec![author.into()];
    row.formats = formats;
    row.date_added = at(added);
    row.status = status;
    row.percent_read = percent;
    row.highlights = highlights;
    row.shelves = shelves.iter().map(|s| (*s).to_owned()).collect();
    DuplicateBook { row, size }
}

pub fn groups() -> Vec<DuplicateGroup> {
    use Format::{Epub, Mobi, Pdf};
    use ReadingStatus::{CurrentlyReading, Read, ToRead};
    vec![
        DuplicateGroup {
            strength: MatchStrength::SameEdition,
            reason: ryn_text::text!("core-health-same-isbn", isbn = "9780141439549"),
            books: vec![
                book(
                    1,
                    "Middlemarch",
                    "George Eliot",
                    vec![Epub],
                    1_800_000,
                    "2026-10-03",
                    Some(CurrentlyReading),
                    Some(42.0),
                    14,
                    &["Classics", "Book club"],
                ),
                book(
                    21,
                    "Middlemarch",
                    "Eliot, George",
                    vec![Epub, Mobi],
                    3_700_000,
                    "2019-03-12",
                    Some(Read),
                    None,
                    3,
                    &["Victorian"],
                ),
            ],
        },
        DuplicateGroup {
            strength: MatchStrength::SameText,
            reason: ryn_text::text!("core-health-same-text").into(),
            books: vec![
                book(
                    11,
                    "Jane Eyre",
                    "Charlotte Brontë",
                    vec![Epub],
                    1_100_000,
                    "2026-08-20",
                    Some(ToRead),
                    None,
                    0,
                    &[],
                ),
                {
                    let mut b = book(
                        22,
                        "Jane Eyre",
                        "Currer Bell",
                        vec![Pdf],
                        6_400_000,
                        "2021-02-02",
                        None,
                        None,
                        41,
                        &["Gothic"],
                    );
                    b.row.title = "Jane Eyre: An Autobiography".into();
                    b
                },
            ],
        },
        DuplicateGroup {
            strength: MatchStrength::OtherEdition,
            reason: ryn_text::text!("core-health-same-title").into(),
            books: vec![
                book(
                    4,
                    "Persuasion",
                    "Jane Austen",
                    vec![Epub, Mobi],
                    900_000,
                    "2025-06-14",
                    Some(Read),
                    None,
                    22,
                    &["Favourites"],
                ),
                book(
                    23,
                    "Persuasion",
                    "Austen, Jane",
                    vec![Epub],
                    700_000,
                    "2026-09-01",
                    None,
                    None,
                    0,
                    &[],
                ),
            ],
        },
    ]
}

/// The counts of the checks: 14 findings, as on the boards.
pub fn health() -> LibraryHealth {
    let counts = [
        (Check::MissingDetails, 6, 2),
        (Check::SmallCover, 2, 0),
        (Check::InvalidIsbn, 1, 0),
        (Check::SeriesGap, 1, 0),
        (Check::SeriesSameNumber, 0, 0),
        (Check::SeriesOrder, 0, 0),
        (Check::SeriesInTitle, 1, 0),
        (Check::Case, 2, 0),
        (Check::AuthorSpellings, 1, 0),
        (Check::DidNotConvert, 0, 0),
        (Check::PartlyConverted, 0, 0),
        (Check::BrokenEpub, 0, 0),
        (Check::Drm, 0, 0),
    ];
    LibraryHealth {
        duplicates: groups(),
        duplicate_count: 3,
        checks: counts
            .into_iter()
            .map(|(check, count, ignored)| CheckCount {
                check,
                count,
                ignored,
            })
            .collect(),
        fields: vec![
            DetailField::Cover,
            DetailField::Description,
            DetailField::Isbn,
            DetailField::Genre,
            DetailField::Pages,
        ],
        unchecked: 0,
    }
}

/// The detail of a finding of Missing details, as `crates/ryn-health/src/checks.rs` words it: "No
/// description, ISBN".
fn missing(fields: &[DetailField]) -> String {
    let words: Vec<&str> = fields.iter().map(|f| f.missing()).collect();
    ryn_text::text!("core-health-missing", fields = ryn_text::join_list(&words))
}

pub fn findings(check: Check) -> Findings {
    use DetailField::{Cover, Description, Genre, Isbn, Pages};
    let rows: Vec<(&str, String)> = match check {
        Check::MissingDetails => vec![
            ("Frankenstein", missing(&[Description, Isbn])),
            ("Project Hail Mary", missing(&[Pages])),
            ("Klara and the Sun", missing(&[Description])),
            ("Tomorrow, and Tomorrow, and Tomorrow", missing(&[Genre])),
            ("Station Eleven", missing(&[Cover, Isbn])),
            ("Piranesi", missing(&[Isbn])),
        ],
        // `HealthSmallCoverSettled`: one more book had no taller cover.
        Check::SmallCover => vec![
            (
                "Klara and the Sun",
                ryn_text::text!("core-health-small-cover", height = 500),
            ),
            (
                "Piranesi",
                ryn_text::text!("core-health-small-cover", height = 640),
            ),
        ],
        Check::Case => vec![
            (
                "Middlemarch",
                ryn_text::text!("core-health-title-case", case = "upper"),
            ),
            (
                "The Remains of the Day",
                [
                    ryn_text::text!("core-health-title-case", case = "lower"),
                    ryn_text::text!(
                        "core-health-author-case",
                        case = "upper",
                        author = "KAZUO ISHIGURO"
                    ),
                ]
                .join(" · "),
            ),
        ],
        _ => Vec::new(),
    };
    let mut findings: Vec<Finding> = rows
        .into_iter()
        .map(|(title, detail)| Finding {
            row: row(title),
            detail,
        })
        .collect();
    // `HealthOneName.dc.html`: The Hobbit, whose author has two spellings.
    if check == Check::AuthorSpellings {
        let mut hobbit = row("Middlemarch");
        hobbit.id = BookId(31);
        hobbit.title = "The Hobbit".into();
        hobbit.authors = vec!["Tolkien, J.R.R.".into()];
        hobbit.cover_path = None;
        hobbit.thumb_path = None;
        findings.push(Finding {
            row: hobbit,
            detail: ryn_text::text!(
                "core-health-spelling",
                name = "Tolkien, J.R.R.",
                main = "J. R. R. Tolkien"
            ),
        });
    }
    let total = findings.len() as u32;
    // `HealthChecksIgnored.dc.html`: the two ignored findings of Missing details.
    let ignored_findings: Vec<Finding> = match check {
        Check::MissingDetails => vec![
            ("The Remains of the Day", missing(&[DetailField::Genre])),
            ("Middlemarch", missing(&[DetailField::Isbn])),
        ],
        _ => Vec::new(),
    }
    .into_iter()
    .map(|(title, detail)| Finding {
        row: row(title),
        detail,
    })
    .collect();
    Findings {
        check,
        findings,
        total,
        ignored: ignored_findings.len() as u32,
        settled: u32::from(check == Check::SmallCover),
        ignored_findings,
    }
}

pub fn plan(keep: BookId) -> MergePlan {
    let (kept, other) = (BookId(1), BookId(21));
    let file = |book, size, added: &str| MergeFile {
        book,
        size,
        added: Some(at(added)),
    };
    MergePlan {
        keep,
        formats: vec![
            MergeFormat {
                format: Format::Epub,
                files: vec![
                    file(kept, 1_800_000, "2026-10-03"),
                    file(other, 1_600_000, "2019-03-12"),
                ],
            },
            MergeFormat {
                format: Format::Mobi,
                files: vec![file(other, 2_100_000, "2019-03-12")],
            },
        ],
        shelves: vec!["Victorian".into()],
        reads: 1,
        highlights: 3,
        identifiers: vec!["goodreads".into()],
        reading: Vec::new(),
    }
}

fn change(book: u64, title: &str, field: FixField, before: &str, after: &str) -> FixChange {
    FixChange {
        book: BookId(book),
        title: title.into(),
        field,
        before: before.into(),
        after: after.into(),
        authors: if field == FixField::Authors {
            vec![after.into()]
        } else {
            Vec::new()
        },
        series: None,
    }
}

pub fn preview(request: &FixRequest) -> FixPreview {
    match request {
        FixRequest::Case { .. } => FixPreview {
            changes: vec![
                change(
                    1,
                    "MIDDLEMARCH",
                    FixField::Title,
                    "MIDDLEMARCH",
                    "Middlemarch",
                ),
                change(
                    12,
                    "the remains of the day",
                    FixField::Title,
                    "the remains of the day",
                    "The Remains of the Day",
                ),
                change(
                    12,
                    "the remains of the day",
                    FixField::Authors,
                    "KAZUO ISHIGURO",
                    "Kazuo Ishiguro",
                ),
            ],
            ..FixPreview::default()
        },
        FixRequest::OneName { keep, .. } => FixPreview {
            changes: vec![
                change(
                    31,
                    "The Hobbit",
                    FixField::Authors,
                    "Tolkien, J.R.R.",
                    "J. R. R. Tolkien",
                ),
                change(
                    32,
                    "The Silmarillion",
                    FixField::Authors,
                    "Tolkien, J.R.R.",
                    "J. R. R. Tolkien",
                ),
            ],
            spellings: vec![
                NameSpelling {
                    name: "J. R. R. Tolkien".into(),
                    books: 4,
                },
                NameSpelling {
                    name: "Tolkien, J.R.R.".into(),
                    books: 2,
                },
            ],
            keep: Some(keep.clone().unwrap_or_else(|| "J. R. R. Tolkien".into())),
        },
        FixRequest::MoveToSeries { .. } => FixPreview::default(),
    }
}

/// The add report of `ImportDuplicates.dc.html`: three books in, two files that wait.
pub fn add_report() -> ryn_api::AddReport {
    let mut persuasion = row("Persuasion");
    persuasion.formats = vec![Format::Mobi];
    persuasion.date_added = at("2025-06-14");
    let mut station = row("Station Eleven");
    station.date_added = at("2026-10-03");
    ryn_api::AddReport {
        added: vec![BookId(4), BookId(5), BookId(6)],
        review: vec![
            AddMatch {
                path: PathBuf::from("/Users/admin/Downloads/Persuasion.epub"),
                title: "Persuasion".into(),
                authors: vec!["Jane Austen".into()],
                format: Format::Epub,
                book: persuasion,
                strength: MatchStrength::SameEdition,
                can_add_to: true,
            },
            AddMatch {
                path: PathBuf::from("/Users/admin/Downloads/Station Eleven.epub"),
                title: "Station Eleven".into(),
                authors: vec!["Emily St. John Mandel".into()],
                format: Format::Epub,
                book: station,
                strength: MatchStrength::SameText,
                can_add_to: false,
            },
        ],
        ..ryn_api::AddReport::default()
    }
}

/// The run of "Fetch missing details" of `HealthMissingFound.dc.html` and
/// `HealthMissingReview.dc.html`: 6 details for 4 of the 6 books. No source has the
/// page count of Project Hail Mary or the genre of Tomorrow, and Tomorrow, and Tomorrow.
pub fn found_details() -> FoundDetails {
    let field = |field, value, source_name: &str| FoundField {
        field,
        value,
        source: if source_name == "Google Books" {
            "google"
        } else {
            "openlibrary"
        }
        .into(),
        source_name: source_name.into(),
    };
    let text = |t: &str| FoundValue::Text(t.into());
    let change = |title: &str, fields| {
        let row = row(title);
        DetailsChange {
            book: row.id,
            title: row.title.clone(),
            authors: row.authors.clone(),
            // Station Eleven has no cover: it gets one.
            thumb: (title != "Station Eleven")
                .then_some(row.thumb_path)
                .flatten(),
            fields,
        }
    };
    let kept = |title: &str| {
        let row = row(title);
        KeptDetails {
            book: row.id,
            title: row.title,
            reason: DetailsKept::NoValues,
        }
    };
    FoundDetails {
        job: Some(ryn_api::JobId(7)),
        books: 6,
        changes: vec![
            change(
                "Frankenstein",
                vec![
                    field(
                        DetailField::Description,
                        text(
                            "Victor Frankenstein builds a creature from dead matter and gives it life, then flees from what he made. The creature, alone and rejected, turns on its maker.",
                        ),
                        "Open Library",
                    ),
                    field(DetailField::Isbn, text("9780141439471"), "Open Library"),
                ],
            ),
            change(
                "Klara and the Sun",
                vec![field(
                    DetailField::Description,
                    text(
                        "Klara, an Artificial Friend, watches the street from a shop window and waits to be chosen.",
                    ),
                    "Google Books",
                )],
            ),
            change(
                "Station Eleven",
                vec![
                    field(
                        DetailField::Cover,
                        FoundValue::Cover {
                            file: super::cover_of("Station Eleven").unwrap_or_default(),
                            size: ryn_api::CoverSize {
                                width: 540,
                                height: 810,
                            },
                        },
                        "Open Library",
                    ),
                    field(DetailField::Isbn, text("9780804172448"), "Open Library"),
                ],
            ),
            change(
                "Piranesi",
                vec![field(
                    DetailField::Isbn,
                    text("9781635575637"),
                    "Google Books",
                )],
            ),
        ],
        kept: vec![
            kept("Project Hail Mary"),
            kept("Tomorrow, and Tomorrow, and Tomorrow"),
        ],
    }
}

/// The run of "Fetch missing details" of `HealthMissingNone.dc.html`: it found no value for
/// the 6 books. No source knows 4 of them, and Google Books was busy for the other 2.
pub fn none_details() -> FoundDetails {
    let busy = ryn_text::text!("core-source-busy", source = "Google Books");
    let kept = |title: &str, reason: DetailsKept| {
        let row = row(title);
        KeptDetails {
            book: row.id,
            title: row.title,
            reason,
        }
    };
    FoundDetails {
        job: Some(ryn_api::JobId(7)),
        books: 6,
        changes: Vec::new(),
        kept: vec![
            kept("Frankenstein", DetailsKept::NotFound),
            kept("Project Hail Mary", DetailsKept::NotFound),
            kept("Klara and the Sun", DetailsKept::NotFound),
            kept(
                "Tomorrow, and Tomorrow, and Tomorrow",
                DetailsKept::NotFound,
            ),
            kept("Station Eleven", DetailsKept::Failed(busy.clone())),
            kept("Piranesi", DetailsKept::Failed(busy.clone())),
        ],
    }
}
