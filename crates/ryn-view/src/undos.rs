use crate::book::{UndoDelete, deleted_highlight_text};
use crate::health::NotDuplicatesRequest;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub enum Undo {
    Delete(Box<UndoDelete>),
    NotDuplicates(NotDuplicatesRequest),
}

impl From<UndoDelete> for Undo {
    fn from(undo: UndoDelete) -> Self {
        Self::Delete(Box::new(undo))
    }
}

impl From<NotDuplicatesRequest> for Undo {
    fn from(marked: NotDuplicatesRequest) -> Self {
        Self::NotDuplicates(marked)
    }
}

impl Undo {
    fn text(&self) -> &'static str {
        match self {
            Self::Delete(undo) => deleted_highlight_text(Some(&undo.annotation)),
            Self::NotDuplicates(_) => ryn_text::text!("health-rules-marked-not-duplicates"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PendingUndo {
    pub undo: Undo,
    pub error: Option<String>,
    /// `None` while the Undo waits: it shows again after the later toast that took its place.
    message: Option<u64>,
    after_failure: bool,
}

/// Oldest first. Only the last one can be in the toast that shows.
#[derive(Debug, Clone, Default)]
pub struct Undos(Vec<PendingUndo>);

impl Undos {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn offer(&mut self, undo: impl Into<Undo>, message: u64) {
        self.0.push(PendingUndo {
            undo: undo.into(),
            error: None,
            message: Some(message),
            after_failure: false,
        });
    }

    pub fn offer_again(&mut self, undo: Undo, error: Option<String>, message: u64) {
        self.0.push(PendingUndo {
            undo,
            error,
            message: Some(message),
            after_failure: true,
        });
    }

    pub fn keep(&mut self, undo: impl Into<Undo>, error: Option<String>) {
        let shown = self.0.pop_if(|last| last.message.is_some());
        self.0.push(PendingUndo {
            undo: undo.into(),
            error,
            message: None,
            after_failure: true,
        });
        self.0.extend(shown);
    }

    pub fn take_delete(&mut self) -> Option<UndoDelete> {
        match self.take_if(|undo| matches!(undo, Undo::Delete(_)))? {
            Undo::Delete(undo) => Some(*undo),
            Undo::NotDuplicates(_) => None,
        }
    }

    pub fn take_not_duplicates(&mut self) -> Option<NotDuplicatesRequest> {
        match self.take_if(|undo| matches!(undo, Undo::NotDuplicates(_)))? {
            Undo::NotDuplicates(marked) => Some(marked),
            Undo::Delete(_) => None,
        }
    }

    fn take_if(&mut self, kind: impl FnOnce(&Undo) -> bool) -> Option<Undo> {
        self.0
            .pop_if(|last| last.message.is_some() && kind(&last.undo))
            .map(|last| last.undo)
    }

    /// A failure never destroys data, so the Undo waits under the toast of an error.
    pub fn toast_replaced(&mut self, by_error: bool) {
        if by_error || self.0.last().is_some_and(|last| last.error.is_some()) {
            self.wait();
        }
        self.toast_ended();
    }

    fn wait(&mut self) {
        if let Some(last) = self.0.last_mut() {
            last.message = None;
        }
    }

    pub fn hold(&mut self) -> bool {
        let holds = self
            .0
            .last()
            .is_some_and(|last| last.message.is_some() && last.after_failure);
        if holds {
            self.wait();
        }
        holds
    }

    pub fn toast_ended(&mut self) {
        self.take_if(|_| true);
    }
}

impl ViewState {
    pub fn offered_undo(&self, message: u64) -> Option<&Undo> {
        self.undos
            .0
            .last()
            .filter(|last| last.message == Some(message) && self.notices.message.is_some())
            .map(|last| &last.undo)
    }

    /// The failure of the Undo in the toast.
    pub fn undo_error(&self, message: u64) -> Option<&str> {
        self.offered_undo(message)?;
        self.undos.0.last()?.error.as_deref()
    }

    pub fn undo_offered(&self, message: u64) -> bool {
        self.offered_undo(message).is_some()
    }

    pub fn take_waiting_undo(&mut self) -> Option<PendingUndo> {
        if self.notices.message.is_some() {
            return None;
        }
        let waiting = self.undos.0.pop_if(|last| last.message.is_none())?;
        self.say_undo(&waiting.undo, waiting.error.as_deref());
        Some(waiting)
    }

    pub fn say_undo(&mut self, undo: &Undo, error: Option<&str>) {
        match error {
            Some(error) => self.notices.error_of_undo(error),
            None => self.notices.info(undo.text()),
        }
    }
}

#[cfg(test)]
#[path = "undos_tests.rs"]
mod tests;
