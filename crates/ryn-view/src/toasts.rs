//! The held toasts of the library window: each holds a change for the backend that has not
//! run yet, and offers Undo (`docs/ui/components.md`, "The toast stack"). The front end
//! keeps the change and the timer; this list keeps what the toasts show.

/// The most held toasts that show at one time. A new toast past this number pushes out the
/// oldest, and the change of the oldest goes at once.
pub const MAX_HELD: usize = 3;

/// One held toast: its id and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldToast {
    pub id: u64,
    pub text: String,
}

/// The held toasts, oldest first.
#[derive(Debug, Clone, Default)]
pub struct HeldToasts {
    toasts: Vec<HeldToast>,
    next: u64,
}

impl HeldToasts {
    /// Adds a toast with `text`. Returns its id, and the id of the oldest toast that it
    /// pushed out when [`MAX_HELD`] toasts showed already: the caller ends that one now.
    pub fn hold(&mut self, text: String) -> (u64, Option<u64>) {
        let out = (self.toasts.len() >= MAX_HELD).then(|| self.toasts.remove(0).id);
        self.next += 1;
        let id = self.next;
        self.toasts.push(HeldToast { id, text });
        (id, out)
    }

    /// Removes the toast `id`. True if it showed.
    pub fn release(&mut self, id: u64) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|t| t.id != id);
        self.toasts.len() != before
    }

    /// The ids of the toasts, oldest first.
    pub fn ids(&self) -> Vec<u64> {
        self.toasts.iter().map(|t| t.id).collect()
    }

    /// The toasts, oldest first.
    pub fn toasts(&self) -> &[HeldToast] {
        &self.toasts
    }

    pub fn is_empty(&self) -> bool {
        self.toasts.is_empty()
    }
}

#[cfg(test)]
#[path = "toasts_tests.rs"]
mod tests;
