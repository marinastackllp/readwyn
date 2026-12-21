//! Plans a directed sync of one book between the library and a device.
//!
//! A sync has a source and a target; one of them is the library. The target takes the
//! source's value wherever the two differ. Planning is a pure function: it compares two
//! sides and returns the changes. It reads and writes nothing.
//!
//! - A highlight on the source that the target lacks is added.
//! - A highlight on both sides with another note, colour, or text takes the source's
//!   version. The text counts only if both sides give it (a highlight from
//!   `My Clippings.txt`), whitespace ignored.
//! - A highlight on both sides with the same note and colour but another modification
//!   time, to the second, takes the source's time ([`Change::Date`]).
//! - A highlight that only the target has is kept when merging and deleted when
//!   replacing ([`Change::OnlyOnTarget`]). If the source did not read its highlights
//!   ([`Side::unread_highlights`]), no highlight of the target is "only on the target":
//!   highlights that do not read are not highlights that the source deleted.
//! - Status, progress, rating, and time spent are set to the source's value, also if
//!   that moves the progress back. A value that the source does not have changes
//!   nothing.

use std::collections::{HashMap, HashSet};

use ryn_api::{HighlightColor, ReadingStatus, Timestamp};

#[derive(Debug, Clone, PartialEq)]
pub struct Highlight {
    pub id: String,
    pub note: Option<String>,
    /// `None` for a device without colours: its colour is unknown.
    pub color: Option<HighlightColor>,
    pub modified: Option<Timestamp>,
    /// The words of the highlight, if they can change under the same ID (a highlight from
    /// `My Clippings.txt` that the reader extended or shortened). The plan compares the
    /// words only if both sides give them, whitespace ignored ([`crate::squeeze`]).
    pub text: Option<String>,
}

/// The reading state of a book, in the terms that a Kobo knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadState {
    Unread,
    Reading,
    Finished,
}

impl ReadState {
    /// The state of a device's `ReadStatus`: 0 unread, 1 reading, 2 finished.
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

    /// The state of a library status. "To read", "Next up", and "Did not finish" are not
    /// reading on a device. A book without a status has no value.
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

/// The device's stars (1 to 5) for a rating in quarter stars (1 to 20). A part of a star
/// rounds up: 3¼ stars are 4 stars (`ryn_api::rating::whole_stars_up`).
pub fn stars(quarters: u8) -> u8 {
    ryn_api::rating::whole_stars_up(quarters).clamp(1, 5)
}

/// The rating in quarter stars of the device's stars.
pub fn quarters(stars: u8) -> u8 {
    ryn_api::rating::from_whole_stars(stars.clamp(1, 5))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    /// 0 to 100, in whole percent.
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
    /// True if the side did not read its highlights (a Kobo whose `Bookmark` table does not
    /// read): `highlights` is not all that it has.
    pub unread_highlights: bool,
    pub reading: Reading,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    /// The source's highlight `id` goes to the target.
    Add {
        id: String,
    },
    /// The target's highlight `id` takes the source's note, colour, and text. `target_newer` is
    /// true if the target's version has the later modification time; it is a hint only.
    Update {
        id: String,
        target_newer: bool,
    },
    /// The target's highlight `id` has the source's note and colour but another
    /// modification time: it takes the source's time.
    Date {
        id: String,
    },
    /// A highlight that only the target has. Merging keeps it; replacing deletes it.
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
    /// True if the change applies with the merge option `merge`: a highlight that only
    /// the target has is deleted only when replacing.
    pub fn applies(&self, merge: bool) -> bool {
        !(merge && matches!(self, Change::OnlyOnTarget { .. }))
    }
}

/// Plans the changes that make `target` take the values of `source`. The highlights of each
/// side are found by their IDs in a map, the first of an ID counts: a book of many
/// highlights costs no walk of one side for each highlight of the other
/// (`docs/security.md`).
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
                let color_differs = highlight.color.is_some() && highlight.color != on_target.color;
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
    // A source that did not read its highlights deletes none on the target.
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
        && from.progress.is_none_or(|p| !same_progress(p, progress))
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

/// An empty note is no note.
fn note(text: &Option<String>) -> Option<&str> {
    text.as_deref().map(str::trim).filter(|n| !n.is_empty())
}

/// A time to the second: a Kobo stores some times without milliseconds.
fn second(t: Option<Timestamp>) -> Option<i64> {
    t.map(|t| t.0.div_euclid(1000))
}

fn same_progress(a: Progress, b: Progress) -> bool {
    a.percent == b.percent && second(a.last_read) == second(b.last_read)
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "plan_many_highlights_tests.rs"]
mod plan_many_highlights_tests;
