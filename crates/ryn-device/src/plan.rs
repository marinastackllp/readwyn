use std::collections::{HashMap, HashSet};

use ryn_api::{HighlightColor, ReadingStatus, Timestamp};

#[derive(Debug, Clone, PartialEq)]
pub struct Highlight {
    pub id: String,
    pub note: Option<String>,
    pub color: Option<HighlightColor>,
    pub modified: Option<Timestamp>,
    /// Only if the words can change under the same ID (a highlight from `My Clippings.txt`).
    pub text: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadState {
    Unread,
    Reading,
    Finished,
}

impl ReadState {
    pub fn from_device(read_status: i64) -> ReadState {
        match read_status {
            2 => ReadState::Finished,
            1 => ReadState::Reading,
            _ => ReadState::Unread,
        }
    }

    pub fn to_device(self) -> i64 {
        match self {
            ReadState::Unread => 0,
            ReadState::Reading => 1,
            ReadState::Finished => 2,
        }
    }

    pub fn from_library(status: Option<ReadingStatus>) -> Option<ReadState> {
        Some(match status? {
            ReadingStatus::Read => ReadState::Finished,
            ReadingStatus::CurrentlyReading => ReadState::Reading,
            ReadingStatus::ToRead | ReadingStatus::NextUp | ReadingStatus::DidNotFinish => {
                ReadState::Unread
            }
        })
    }

    pub fn to_library(self) -> ReadingStatus {
        match self {
            ReadState::Unread => ReadingStatus::ToRead,
            ReadState::Reading => ReadingStatus::CurrentlyReading,
            ReadState::Finished => ReadingStatus::Read,
        }
    }
}

pub fn stars(quarters: u8) -> u8 {
    ryn_api::rating::whole_stars_up(quarters).clamp(1, 5)
}

pub fn quarters(stars: u8) -> u8 {
    ryn_api::rating::from_whole_stars(stars.clamp(1, 5))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    pub percent: u8,
    pub last_read: Option<Timestamp>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reading {
    pub state: Option<ReadState>,
    pub progress: Option<Progress>,
    /// Stars, 1 to 5.
    pub rating: Option<u8>,
    pub time_spent_seconds: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Side {
    pub highlights: Vec<Highlight>,
    /// True if the side did not read its highlights: `highlights` is not all that it has.
    pub unread_highlights: bool,
    pub reading: Reading,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Add {
        id: String,
    },
    Update {
        id: String,
        target_newer: bool,
    },
    Date {
        id: String,
    },
    OnlyOnTarget {
        id: String,
    },
    Status {
        from: Option<ReadState>,
        to: ReadState,
    },
    Progress {
        from: Option<Progress>,
        to: Progress,
    },
    Rating {
        from: Option<u8>,
        to: u8,
    },
    TimeSpent {
        from: Option<u64>,
        to: u64,
    },
}

impl Change {
    pub fn applies(&self, merge: bool) -> bool {
        !(merge && matches!(self, Change::OnlyOnTarget { .. }))
    }
}

pub fn plan_book(source: &Side, target: &Side) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut on_target: HashMap<&str, &Highlight> = HashMap::new();
    for highlight in &target.highlights {
        on_target.entry(highlight.id.as_str()).or_insert(highlight);
    }
    let on_source: HashSet<&str> = source.highlights.iter().map(|s| s.id.as_str()).collect();
    for highlight in &source.highlights {
        match on_target.get(highlight.id.as_str()).copied() {
            None => changes.push(Change::Add {
                id: highlight.id.clone(),
            }),
            Some(on_target) => {
                let note_differs = note(&highlight.note) != note(&on_target.note);
                let color_differs = matches!(
                    (highlight.color, on_target.color),
                    (Some(a), Some(b)) if a != b
                );
                let text_differs = matches!(
                    (&highlight.text, &on_target.text),
                    (Some(a), Some(b)) if crate::squeeze(a) != crate::squeeze(b)
                );
                if note_differs || color_differs || text_differs {
                    changes.push(Change::Update {
                        id: highlight.id.clone(),
                        target_newer: matches!(
                            (on_target.modified, highlight.modified),
                            (Some(t), Some(s)) if t > s
                        ),
                    });
                } else if highlight.modified.is_some()
                    && second(highlight.modified) != second(on_target.modified)
                {
                    changes.push(Change::Date {
                        id: highlight.id.clone(),
                    });
                }
            }
        }
    }
    let only_on_target = target
        .highlights
        .iter()
        .filter(|_| !source.unread_highlights);
    for highlight in only_on_target {
        if !on_source.contains(highlight.id.as_str()) {
            changes.push(Change::OnlyOnTarget {
                id: highlight.id.clone(),
            });
        }
    }

    let (from, to) = (&target.reading, &source.reading);
    if let Some(state) = to.state
        && from.state != Some(state)
    {
        changes.push(Change::Status {
            from: from.state,
            to: state,
        });
    }
    if let Some(progress) = to.progress
        && from.progress.is_none_or(|p| progress_differs(progress, p))
    {
        changes.push(Change::Progress {
            from: from.progress,
            to: progress,
        });
    }
    if let Some(rating) = to.rating
        && from.rating != Some(rating)
    {
        changes.push(Change::Rating {
            from: from.rating,
            to: rating,
        });
    }
    if let Some(seconds) = to.time_spent_seconds
        && from.time_spent_seconds != Some(seconds)
    {
        changes.push(Change::TimeSpent {
            from: from.time_spent_seconds,
            to: seconds,
        });
    }
    changes
}

fn note(text: &Option<String>) -> Option<&str> {
    text.as_deref().map(str::trim).filter(|n| !n.is_empty())
}

/// A Kobo stores some times without milliseconds.
pub fn second(t: Option<Timestamp>) -> Option<i64> {
    t.map(|t| t.0.div_euclid(1000))
}

/// A source without a last-read time does not know when the reader read.
fn progress_differs(source: Progress, target: Progress) -> bool {
    source.percent != target.percent
        || (source.last_read.is_some() && second(source.last_read) != second(target.last_read))
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "plan_many_highlights_tests.rs"]
mod plan_many_highlights_tests;
