//! Deterministic random values for one book. The
//! same book ID and the same salt give the same values on every run and every Mac.

use ryn_api::BookId;

/// A small random generator (SplitMix64). It is fast, and it has no state other than one
/// number, so a book gets its values without a table.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    /// The generator of one book. `salt` separates the values of different uses, for
    /// example "size" and "place", so that they do not depend on each other.
    pub fn for_book(id: BookId, salt: &str) -> Rng {
        // FNV-1a over the ID, "#", and the salt.
        let mut hash = ryn_hash::Fnv1a64::new();
        hash.write(&id.0.to_le_bytes());
        hash.write(b"#");
        hash.write(salt.as_bytes());
        Rng::new(hash.finish())
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A value in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A value in [lo, hi).
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }

    /// An integer in [lo, hi].
    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as i64
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.next_f64() < p
    }

    pub fn normal(&mut self, mean: f64, sd: f64) -> f64 {
        let u = self.next_f64().max(1e-12);
        let v = self.next_f64();
        mean + sd * (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }

    /// One item of `list`, picked in proportion to its weight. `list` must not be empty.
    pub fn weighted<T: Copy>(&mut self, list: &[(T, f64)]) -> T {
        let total: f64 = list.iter().map(|(_, w)| w).sum();
        let mut r = self.next_f64() * total;
        for (item, w) in list {
            if r < *w {
                return *item;
            }
            r -= w;
        }
        list[list.len() - 1].0
    }

    /// One item of `list`. `list` must not be empty.
    pub fn pick<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        &list[(self.next_u64() % list.len() as u64) as usize]
    }
}

#[cfg(test)]
#[path = "rng_tests.rs"]
mod tests;
