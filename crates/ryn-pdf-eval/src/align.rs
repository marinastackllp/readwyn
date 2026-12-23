//! An anchor needs a run of matching words: a single matching word can be a moved word, for example
//! a page number.

use std::collections::HashMap;

/// The most cells of one Levenshtein table, one byte each. A larger part is split at anchors.
const MAX_CELLS: usize = 30_000_000;
const ANCHOR_RUN: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aligned {
    Match(usize),
    Substitute(usize),
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alignment {
    pub reference: Vec<Aligned>,
    pub edits: usize,
}

impl Alignment {
    pub fn matched(&self, i: usize) -> Option<usize> {
        match self.reference.get(i)? {
            Aligned::Match(j) => Some(*j),
            _ => None,
        }
    }

    pub fn aligned(&self, i: usize) -> Option<usize> {
        match self.reference.get(i)? {
            Aligned::Match(j) | Aligned::Substitute(j) => Some(*j),
            Aligned::Delete => None,
        }
    }
}

pub fn align(a: &[u32], b: &[u32]) -> Alignment {
    let mut out = Alignment {
        reference: vec![Aligned::Delete; a.len()],
        edits: 0,
    };
    let mut stack = vec![(0, a.len(), 0, b.len())];
    while let Some((mut a0, mut a1, mut b0, mut b1)) = stack.pop() {
        while a0 < a1 && b0 < b1 && a[a0] == b[b0] {
            out.reference[a0] = Aligned::Match(b0);
            a0 += 1;
            b0 += 1;
        }
        while a0 < a1 && b0 < b1 && a[a1 - 1] == b[b1 - 1] {
            out.reference[a1 - 1] = Aligned::Match(b1 - 1);
            a1 -= 1;
            b1 -= 1;
        }
        if a0 == a1 || b0 == b1 {
            out.edits += (a1 - a0) + (b1 - b0);
            continue;
        }
        let (n, m) = (a1 - a0, b1 - b0);
        if n.saturating_mul(m) <= MAX_CELLS {
            levenshtein(&a[a0..a1], &b[b0..b1], a0, b0, &mut out);
            continue;
        }
        let all = unique_anchors(&a[a0..a1], &b[b0..b1]);
        let robust: Vec<(usize, usize)> = all
            .iter()
            .copied()
            .filter(|&(i, j)| run_length(&a[a0..a1], &b[b0..b1], i, j) >= ANCHOR_RUN)
            .collect();
        let anchors = if robust.is_empty() { all } else { robust };
        if !anchors.is_empty() {
            let (mut pa, mut pb) = (a0, b0);
            for (ia, ib) in anchors {
                let (ia, ib) = (a0 + ia, b0 + ib);
                stack.push((pa, ia, pb, ib));
                out.reference[ia] = Aligned::Match(ib);
                pa = ia + 1;
                pb = ib + 1;
            }
            stack.push((pa, a1, pb, b1));
            continue;
        }
        for i in 0..n.min(m) {
            out.reference[a0 + i] = Aligned::Substitute(b0 + i);
        }
        out.edits += n.max(m);
    }
    out
}

fn run_length(a: &[u32], b: &[u32], i: usize, j: usize) -> usize {
    let mut before = 0;
    while before < i && before < j && a[i - before - 1] == b[j - before - 1] {
        before += 1;
    }
    let mut after = 0;
    while i + after < a.len() && j + after < b.len() && a[i + after] == b[j + after] {
        after += 1;
    }
    before + after
}

fn unique_anchors(a: &[u32], b: &[u32]) -> Vec<(usize, usize)> {
    let mut count: HashMap<u32, (u32, u32, usize, usize)> = HashMap::new();
    for (i, &w) in a.iter().enumerate() {
        let e = count.entry(w).or_insert((0, 0, 0, 0));
        e.0 += 1;
        e.2 = i;
    }
    for (j, &w) in b.iter().enumerate() {
        if let Some(e) = count.get_mut(&w) {
            e.1 += 1;
            e.3 = j;
        }
    }
    let mut pairs: Vec<(usize, usize)> = count
        .values()
        .filter(|e| e.0 == 1 && e.1 == 1)
        .map(|e| (e.2, e.3))
        .collect();
    pairs.sort_unstable();
    longest_increasing(&pairs)
}

fn longest_increasing(pairs: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut tails: Vec<usize> = Vec::new();
    let mut previous: Vec<Option<usize>> = vec![None; pairs.len()];
    for (i, &(_, b)) in pairs.iter().enumerate() {
        let k = tails.partition_point(|&t| pairs[t].1 < b);
        previous[i] = k.checked_sub(1).map(|k| tails[k]);
        if k == tails.len() {
            tails.push(i);
        } else {
            tails[k] = i;
        }
    }
    let mut chain = Vec::with_capacity(tails.len());
    let mut at = tails.last().copied();
    while let Some(i) = at {
        chain.push(pairs[i]);
        at = previous[i];
    }
    chain.reverse();
    chain
}

fn levenshtein(a: &[u32], b: &[u32], a0: usize, b0: usize, out: &mut Alignment) {
    let (n, m) = (a.len(), b.len());
    let mut moves = vec![0u8; (n + 1) * (m + 1)];
    let mut previous: Vec<u32> = (0..=m as u32).collect();
    let mut current = vec![0u32; m + 1];
    for slot in &mut moves[1..=m] {
        *slot = 2;
    }
    for i in 1..=n {
        current[0] = i as u32;
        moves[i * (m + 1)] = 1;
        for j in 1..=m {
            let diagonal = previous[j - 1] + u32::from(a[i - 1] != b[j - 1]);
            let up = previous[j] + 1;
            let left = current[j - 1] + 1;
            let (cost, mv) = if diagonal <= up && diagonal <= left {
                (diagonal, 0)
            } else if up <= left {
                (up, 1)
            } else {
                (left, 2)
            };
            current[j] = cost;
            moves[i * (m + 1) + j] = mv;
        }
        std::mem::swap(&mut previous, &mut current);
    }
    out.edits += previous[m] as usize;
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        match moves[i * (m + 1) + j] {
            0 if i > 0 && j > 0 => {
                out.reference[a0 + i - 1] = if a[i - 1] == b[j - 1] {
                    Aligned::Match(b0 + j - 1)
                } else {
                    Aligned::Substitute(b0 + j - 1)
                };
                i -= 1;
                j -= 1;
            }
            1 if i > 0 => {
                out.reference[a0 + i - 1] = Aligned::Delete;
                i -= 1;
            }
            _ => j -= 1,
        }
    }
}

#[cfg(test)]
#[path = "align_tests.rs"]
mod tests;
