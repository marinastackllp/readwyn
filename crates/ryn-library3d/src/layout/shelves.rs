use std::ops::Range;

use crate::capacity::{FILL, SHELF_LENGTH, footprint};
use crate::physical::{BookSize, ShelfJitter};

use super::bay::{BAY_WIDTH, SIDE};

pub const BOOKEND: f64 = 0.014;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShelfRef {
    pub bay: usize,
    pub shelf: usize,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Item {
    pub size: BookSize,
    pub jitter: ShelfJitter,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    pub shelf: ShelfRef,
    pub x: f64,
    pub lean: f64,
    pub tight: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct SectionRun {
    pub text: String,
    pub range: Range<usize>,
}

#[derive(Debug, Clone)]
pub(crate) struct PlacedSection {
    pub text: String,
    pub range: Range<usize>,
}

pub(crate) fn shelf_length(items: &[Item]) -> f64 {
    items.iter().map(|i| footprint(&i.size)).sum()
}

pub(crate) fn section_shelves(items: &[Item], fill: f64) -> usize {
    ((shelf_length(items) / (SHELF_LENGTH * fill)) - 1e-9)
        .ceil()
        .max(1.0) as usize
}

pub(crate) const SHELF_FILL: f64 = FILL;

fn tight_footprint(size: &BookSize) -> f64 {
    size.thickness + size.height * 0.5f64.to_radians().sin() + 0.0009
}

fn place(item: &Item, shelf: ShelfRef, cursor: f64, tight: bool) -> (Placed, f64) {
    let lean = item.jitter.lean(tight);
    let footprint = item.size.thickness + item.size.height * lean.sin().abs();
    let gap = item.jitter.gap(tight);
    (
        Placed {
            shelf,
            x: cursor + gap + footprint / 2.0,
            lean,
            tight,
        },
        footprint + gap,
    )
}

#[derive(Debug, Clone)]
pub(crate) struct NookPacking {
    pub placed: Vec<Placed>,
    pub bookends: Vec<(ShelfRef, f64)>,
    pub labels: Vec<(ShelfRef, f64, String)>,
}

fn layout_nook(
    items: &[Item],
    sections: &[SectionRun],
    shelves: &[ShelfRef],
    tight: bool,
) -> Option<NookPacking> {
    let fp = |i: &Item| {
        if tight {
            tight_footprint(&i.size)
        } else {
            footprint(&i.size)
        }
    };
    let start = SIDE + if tight { 0.004 } else { 0.02 };
    let end = BAY_WIDTH - SIDE;
    let mut placed = Vec::with_capacity(items.len());
    let mut bookends = Vec::new();
    let mut labels = Vec::new();
    let mut si = 0;
    let mut cursor = start;
    for sec in sections {
        let books = &items[sec.range.clone()];
        if books.is_empty() {
            continue;
        }
        let len: f64 = books.iter().map(fp).sum();
        let spare = if tight { 0.012 } else { (len * 0.25).max(0.07) };
        let full = cursor + len + BOOKEND + spare > end;
        if cursor > start + 0.01 && full {
            let first_fits = cursor + fp(&books[0]) + BOOKEND <= end;
            if !tight || !first_fits {
                si += 1;
                if si >= shelves.len() {
                    return None;
                }
                cursor = start;
            }
        }
        labels.push((
            shelves[si],
            cursor + len.min(0.12) / 2.0 + 0.01,
            sec.text.clone(),
        ));
        for item in books {
            let (mut p, mut w) = place(item, shelves[si], cursor, tight);
            if cursor + w > end {
                si += 1;
                if si >= shelves.len() {
                    return None;
                }
                cursor = start;
                (p, w) = place(item, shelves[si], cursor, tight);
            }
            placed.push(p);
            cursor += w;
        }
        if cursor + BOOKEND + 0.006 <= end {
            bookends.push((shelves[si], cursor + 0.002));
        }
        cursor += BOOKEND + 0.004 + spare;
    }
    Some(NookPacking {
        placed,
        bookends,
        labels,
    })
}

pub(crate) fn pack_nook(
    items: &[Item],
    sections: &[SectionRun],
    shelves: &[ShelfRef],
) -> Option<NookPacking> {
    layout_nook(items, sections, shelves, false)
        .or_else(|| layout_nook(items, sections, shelves, true))
}

pub(crate) fn layout_run(items: &[Item], shelves: &[ShelfRef], out: &mut Vec<Placed>) {
    let total = shelf_length(items);
    let n = shelves.len();
    let per_shelf = (SHELF_LENGTH * 0.9).min(total / (n as f64 - 0.5).max(1.0));
    let start = SIDE + 0.004;
    let mut k = 0;
    let mut cursor = start;
    let mut used = 0.0;
    let mut acc = 0.0;
    for item in items {
        let f = footprint(&item.size);
        let goal = per_shelf * (k + 1) as f64;
        if used > 0.0 && k + 1 < n && (acc + f / 2.0 > goal || used + f > SHELF_LENGTH) {
            k += 1;
            cursor = start;
            used = 0.0;
        }
        let (p, w) = place(item, shelves[k], cursor, false);
        out.push(p);
        cursor += w;
        used += w;
        acc += f;
    }
}

pub(crate) fn layout_shelf_sections(
    items: &[Item],
    sections: &[SectionRun],
    shelves: &[ShelfRef],
    fill: f64,
) -> Option<(Vec<Placed>, Vec<PlacedSection>)> {
    let mut k = 0;
    let mut placed = Vec::with_capacity(items.len());
    let mut parts = Vec::with_capacity(sections.len());
    for sec in sections {
        let books = &items[sec.range.clone()];
        let n = section_shelves(books, fill);
        if k + n > shelves.len() {
            return None;
        }
        layout_run(books, &shelves[k..k + n], &mut placed);
        parts.push(PlacedSection {
            text: sec.text.clone(),
            range: sec.range.clone(),
        });
        k += n;
    }
    Some((placed, parts))
}

pub(crate) fn top_down(bays: impl IntoIterator<Item = (usize, usize)>) -> Vec<ShelfRef> {
    bays.into_iter()
        .flat_map(|(bay, shelves)| (0..shelves).rev().map(move |shelf| ShelfRef { bay, shelf }))
        .collect()
}

#[cfg(test)]
#[path = "shelves_tests.rs"]
mod tests;
