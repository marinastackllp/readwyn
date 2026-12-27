use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, BookId, HighlightColor, LibraryId};

use super::state::{BookTarget, NoteEdit};

type Highlight = (LibraryId, BookId, String);

#[derive(Debug, Default)]
struct Picks {
    not_stored: Vec<(u64, HighlightColor)>,
    stored: Option<HighlightColor>,
}

#[derive(Debug, Default)]
struct List {
    serial: u64,
    of: HashMap<Highlight, Picks>,
}

/// The colours that the user picked, for the whole app: the reader and the page of the book show
/// the old colour until they load the book again after the store.
#[derive(Debug, Clone, Default)]
pub struct PickedColours(Arc<Mutex<List>>);

#[must_use]
pub struct ColourPick {
    number: u64,
    highlight: Highlight,
    colours: PickedColours,
}

impl PickedColours {
    /// The colour that the library gets last from the user. A refused pick does not count.
    pub fn last(&self, of: &BookTarget, id: &str) -> Option<HighlightColor> {
        let list = self.0.lock();
        let picks = list.of.get(&highlight(of, id))?;
        let not_stored = picks.not_stored.last().map(|(_, colour)| *colour);
        not_stored.or(picks.stored)
    }

    pub fn begin(&self, of: &BookTarget, edit: &NoteEdit) -> ColourPick {
        let highlight = highlight(of, &edit.id);
        let mut list = self.0.lock();
        list.serial += 1;
        let number = list.serial;
        if let Some(colour) = edit.change.color {
            let picks = list.of.entry(highlight.clone()).or_default();
            picks.not_stored.push((number, colour));
        }
        ColourPick {
            number,
            highlight,
            colours: self.clone(),
        }
    }
}

impl ColourPick {
    pub fn store<T>(self, store: impl FnOnce() -> ApiResult<T>) -> ApiResult<T> {
        let result = store();
        let mut list = self.colours.0.lock();
        if let Some(picks) = list.of.get_mut(&self.highlight) {
            let is_this = |(number, _): &mut (u64, _)| *number == self.number;
            let ended = picks.not_stored.extract_if(.., is_this).next();
            if let Some((_, colour)) = ended.filter(|_| result.is_ok()) {
                picks.stored = Some(colour);
            }
        }
        result
    }
}

fn highlight(of: &BookTarget, id: &str) -> Highlight {
    (of.library.clone(), of.book, id.to_owned())
}

/// A pick of the colour that the page shows is a change if the user picked another colour last.
pub fn is_new_colour(
    shown: HighlightColor,
    last: Option<HighlightColor>,
    picked: HighlightColor,
) -> bool {
    shown != picked || last.is_some_and(|last| last != picked)
}

#[cfg(test)]
#[path = "picked_colours_tests.rs"]
mod tests;
