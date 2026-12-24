//! A reply can come after a newer request or after a switch of the library, so an apply method
//! takes it only if [`Asks::is_latest`] is true.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Asks {
    last: u64,
}

impl Asks {
    pub const fn new() -> Asks {
        Asks { last: 0 }
    }

    #[cfg(test)]
    pub(crate) fn at(last: u64) -> Asks {
        Asks { last }
    }

    pub fn ask(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    pub fn end_all(&mut self) {
        self.last += 1;
    }

    pub fn last(&self) -> u64 {
        self.last
    }

    pub fn is_latest(&self, seq: u64) -> bool {
        self.last == seq
    }
}

#[cfg(test)]
#[path = "asks_tests.rs"]
mod tests;
