/// A toast past this number pushes out the oldest, and the change of the oldest goes at once.
pub const MAX_HELD: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldToast {
    pub id: u64,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct HeldToasts {
    toasts: Vec<HeldToast>,
    next: u64,
}

impl HeldToasts {
    /// The second ID is the toast that this one pushed out: the caller must run its change now.
    pub fn hold(&mut self, text: String) -> (u64, Option<u64>) {
        let out = (self.toasts.len() >= MAX_HELD).then(|| self.toasts.remove(0).id);
        self.next += 1;
        let id = self.next;
        self.toasts.push(HeldToast { id, text });
        (id, out)
    }

    pub fn release(&mut self, id: u64) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|t| t.id != id);
        self.toasts.len() != before
    }

    pub fn ids(&self) -> Vec<u64> {
        self.toasts.iter().map(|t| t.id).collect()
    }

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
