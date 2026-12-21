//! The numbers of the requests of one kind. Every load, count, search, and speech of a state
//! runs off the UI thread, so a reply can come after a newer request, or after a switch of
//! the library. A state holds one [`Asks`] for each kind, its request carries the number of
//! [`Asks::ask`], and its apply method takes a reply only if [`Asks::is_latest`] is true.

/// The number of the last request of one kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Asks {
    last: u64,
}

impl Asks {
    /// The state after `last` requests.
    #[cfg(test)]
    pub(crate) fn at(last: u64) -> Asks {
        Asks { last }
    }

    /// Numbers a new request. Every earlier request is stale.
    pub fn ask(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    /// Makes every request stale, without a new one: what the requests read has changed, or
    /// nothing waits for a reply.
    pub fn end_all(&mut self) {
        self.last += 1;
    }

    /// The number that a reply needs now. A request that only reads along with the last one
    /// (a poll, the context of the hits of a search) carries it.
    pub fn last(&self) -> u64 {
        self.last
    }

    /// True if the request `seq` is not stale.
    pub fn is_latest(&self, seq: u64) -> bool {
        self.last == seq
    }
}

#[cfg(test)]
#[path = "asks_tests.rs"]
mod tests;
