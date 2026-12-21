//! The fixes of Library health with their previews: "Fix case", "Use one name", and
//! "Move to series" (`docs/library/health.md`, "Fixes"). A fix never applies without a
//! preview: the preview gives each change, and the save writes only the ticked ones.

use ryn_text::text;
use std::collections::{BTreeMap, HashMap};

use ryn_api::health::{FixChange, FixField, FixPreview, FixRequest, NameSpelling};
use ryn_api::{ApiError, ApiResult, BookId, SeriesRef};
use ryn_store::{Event, HealthRow};

use super::checks::{finding_name, ranked, spellings_of};
use super::names::{author_key, file_name_like, name_case, one_case, series_in_title, title_case};

const JOIN: &str = " & ";

fn series_text(series: Option<&SeriesRef>) -> String {
    match series {
        Some(s) => text!(
            "core-health-series-book",
            series = s.name.as_str(),
            number = s.index.to_string()
        ),
        None => String::new(),
    }
}

fn case_changes(row: &HealthRow) -> Vec<FixChange> {
    let mut changes = Vec::new();
    if !file_name_like(&row.title) && one_case(&row.title).is_some() {
        changes.push(FixChange {
            book: row.id,
            title: row.title.clone(),
            field: FixField::Title,
            before: row.title.clone(),
            after: title_case(&row.title),
            authors: Vec::new(),
            series: None,
        });
    }
    if row.authors.iter().any(|a| one_case(a).is_some()) {
        let authors: Vec<String> = row
            .authors
            .iter()
            .map(|a| {
                if one_case(a).is_some() {
                    name_case(a)
                } else {
                    a.clone()
                }
            })
            .collect();
        changes.push(FixChange {
            book: row.id,
            title: row.title.clone(),
            field: FixField::Authors,
            before: row.authors.join(JOIN),
            after: authors.join(JOIN),
            authors,
            series: None,
        });
    }
    changes.retain(|c| c.before != c.after);
    changes
}

/// The changes of "Move to series" for one row: the title without the series
/// information, and the series. A title whose series has no name gives none: the user
/// names the series in Edit details.
fn series_changes(row: &HealthRow) -> Vec<FixChange> {
    if row.series.is_some() {
        return Vec::new();
    }
    let Some(found) = series_in_title(&row.title) else {
        return Vec::new();
    };
    let Some(name) = found.series else {
        return Vec::new();
    };
    let series = SeriesRef {
        name,
        index: found.index,
    };
    vec![
        FixChange {
            book: row.id,
            title: row.title.clone(),
            field: FixField::Title,
            before: row.title.clone(),
            after: found.title,
            authors: Vec::new(),
            series: None,
        },
        FixChange {
            book: row.id,
            title: row.title.clone(),
            field: FixField::Series,
            before: String::new(),
            after: series_text(Some(&series)),
            authors: Vec::new(),
            series: Some(series),
        },
    ]
}

/// The preview of a fix. `shown` are the books whose finding of the check shows (not
/// ignored), for a fix of every finding.
pub(crate) fn preview(
    rows: &[HealthRow],
    request: &FixRequest,
    shown: &dyn Fn(ryn_api::health::Check, BookId) -> bool,
) -> ApiResult<FixPreview> {
    use ryn_api::health::Check;
    let mut sorted: Vec<&HealthRow> = rows.iter().collect();
    sorted.sort_by_key(|r| r.id.0);
    match request {
        FixRequest::Case { book } => Ok(FixPreview {
            changes: sorted
                .iter()
                .filter(|r| book.map_or_else(|| shown(Check::Case, r.id), |b| b == r.id))
                .flat_map(|r| case_changes(r))
                .collect(),
            ..FixPreview::default()
        }),
        FixRequest::MoveToSeries { book } => Ok(FixPreview {
            changes: sorted
                .iter()
                .filter(|r| book.map_or_else(|| shown(Check::SeriesInTitle, r.id), |b| b == r.id))
                .flat_map(|r| series_changes(r))
                .collect(),
            ..FixPreview::default()
        }),
        FixRequest::OneName { book, keep } => {
            let row = rows
                .iter()
                .find(|r| r.id == *book)
                // Not UI text: an error for developers: the app names only a book of the check.
                .ok_or_else(|| ApiError::not_found(format!("no book {book}")))?;
            let spellings = spellings_of(rows);
            // The spellings of the name of the finding of the book; else, for a book
            // whose authors all have the main spelling, of its first name with two
            // spellings.
            let names: &BTreeMap<String, Vec<BookId>> = finding_name(row, &spellings)
                .map(|(_, names)| names)
                .or_else(|| {
                    row.authors
                        .iter()
                        .find_map(|a| spellings.get(&author_key(a)))
                })
                // Not UI text: an error for developers: the app offers the fix only for two spellings.
                .ok_or_else(|| ApiError::invalid("the authors of the book have one spelling"))?;
            let ranked = ranked(names);
            let keep = match keep {
                Some(name) if names.contains_key(name) => name.clone(),
                Some(name) => {
                    return Err(ApiError::invalid(format!(
                        // Not UI text: an error for developers: the app offers only the spellings.
                        "“{name}” is not one of the spellings"
                    )));
                }
                None => ranked[0].0.clone(),
            };
            let by_id: HashMap<u64, &HealthRow> = rows.iter().map(|r| (r.id.0, r)).collect();
            let mut books: Vec<BookId> = names
                .iter()
                .filter(|(name, _)| **name != keep)
                .flat_map(|(_, books)| books.iter().copied())
                .collect();
            books.sort();
            books.dedup();
            let changes = books
                .into_iter()
                .filter_map(|b| by_id.get(&b.0))
                .filter_map(|r| {
                    let mut authors: Vec<String> = Vec::new();
                    for a in &r.authors {
                        let name = if names.contains_key(a) {
                            keep.clone()
                        } else {
                            a.clone()
                        };
                        if !authors.contains(&name) {
                            authors.push(name);
                        }
                    }
                    (authors != r.authors).then(|| FixChange {
                        book: r.id,
                        title: r.title.clone(),
                        field: FixField::Authors,
                        before: r.authors.join(JOIN),
                        after: authors.join(JOIN),
                        authors,
                        series: None,
                    })
                })
                .collect();
            Ok(FixPreview {
                changes,
                spellings: ranked
                    .iter()
                    .map(|(name, books)| NameSpelling {
                        name: (*name).clone(),
                        books: books.len() as u32,
                    })
                    .collect(),
                keep: Some(keep),
            })
        }
    }
}

/// The records of the ticked changes. A change whose field no longer has `before` is an
/// error: the book changed since the preview.
pub(crate) fn events(rows: &[HealthRow], changes: &[FixChange]) -> ApiResult<Vec<Event>> {
    let by_id: HashMap<u64, &HealthRow> = rows.iter().map(|r| (r.id.0, r)).collect();
    let mut events = Vec::new();
    for change in changes {
        let row = by_id
            .get(&change.book.0)
            // Not UI text: an error for developers: the app names only a book of the check.
            .ok_or_else(|| ApiError::not_found(format!("no book {}", change.book)))?;
        let now = match change.field {
            FixField::Title => row.title.clone(),
            FixField::Authors => row.authors.join(JOIN),
            FixField::Series => series_text(row.series.as_ref()),
        };
        if now != change.before {
            return Err(ApiError::invalid(text!(
                "core-health-changed-since-preview",
                title = row.title.as_str()
            )));
        }
        events.push(match change.field {
            FixField::Title => {
                if change.after.trim().is_empty() {
                    return Err(ApiError::invalid(text!("core-health-title-needed")));
                }
                Event::TitleSet {
                    book: change.book,
                    title: change.after.clone(),
                }
            }
            FixField::Authors => Event::AuthorsSet {
                book: change.book,
                authors: change.authors.clone(),
            },
            FixField::Series => Event::SeriesSet {
                book: change.book,
                series: change.series.clone(),
            },
        });
    }
    Ok(events)
}

#[cfg(test)]
#[path = "fix_series_text_keeps_the_number_tests.rs"]
mod fix_series_text_keeps_the_number_tests;
