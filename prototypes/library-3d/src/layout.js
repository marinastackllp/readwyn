// Puts the sorted books on the shelves of the bays. The functions here do not use three.js: a
// shelf is a plain object {bay, index, y}, so that Node can check the layouts (check.mjs).

import { BAY, USABLE, FILL } from './dims.js';
import { rngFor } from './rng.js';
import { familyName } from './genres.js';

const DEG = Math.PI / 180;
const BOOKEND = 0.014;

// The place of one book on a shelf. `cursor` is the left edge of the free space, in bay-local x.
// A tight shelf (a full nook) has books that stand almost straight, with small gaps.
function place(book, shelf, cursor, tight = false) {
  const r = rngFor(book.id, 'place');
  const reading = book.status === 'reading';
  const limit = tight ? 0.5 : 2.2;
  const lean = reading ? 0 : Math.max(-limit, Math.min(limit, r.normal(0, tight ? 0.2 : 0.7))) * DEG;
  const footprint = book.w + book.h * Math.abs(Math.sin(lean));
  const gap = tight ? 0.0003 + r.next() * 0.0006 : 0.0006 + r.next() * 0.0022;
  return {
    placement: {
      book, bay: shelf.bay, shelf,
      x: cursor + gap + footprint / 2,
      lean,
      inset: reading ? 0.012 : r.range(0.005, 0.02),
      pull: reading ? 0.04 : 0,
    },
    width: footprint + gap,
  };
}

const footprintOf = (b) => b.w + b.h * Math.sin(1.0 * DEG) + 0.0018;
const tightFootprintOf = (b) => b.w + b.h * Math.sin(0.5 * DEG) + 0.0009;

// The consecutive runs of sorted books that share a key: the genre families, or the genres.
export function groupSections(books, key) {
  const sections = [];
  for (const b of books) {
    const k = key(b);
    if (!sections.length || sections[sections.length - 1].key !== k) sections.push({ key: k, books: [] });
    sections[sections.length - 1].books.push(b);
  }
  return sections;
}

// The nook: each genre family is one section, closed by a bookend, with a brass label on the
// shelf edge. `shelves` lists the shelves to use, in order. A section shares a shelf with the one
// before if it fits there with its spare space; else it starts on the next shelf. A section that
// is longer than the rest of its shelf runs on to the next shelf. A tight layout (for a nook
// that is nearly full) gives each section a small spare space, starts a section on the same
// shelf when its first book fits, and lets the books stand almost straight. Returns null if the
// books do not fit on the shelves.
export function layoutNook(books, shelves, { onePerShelf = false, tight = false } = {}) {
  const placements = [];
  const bookends = [];
  const labels = [];
  const sections = groupSections(books, (b) => familyName(b.genre));
  const fp = tight ? tightFootprintOf : footprintOf;
  const start = BAY.side + (tight ? 0.004 : 0.02);
  const end = BAY.width - BAY.side;
  let si = 0;
  let shelf = shelves[si];
  let cursor = start;
  const next = () => {
    si++;
    if (si >= shelves.length) return false;
    shelf = shelves[si];
    cursor = start;
    return true;
  };
  for (const sec of sections) {
    const len = sec.books.reduce((s, b) => s + fp(b), 0);
    const spare = tight ? 0.012 : Math.max(0.07, len * 0.25);
    const full = cursor + len + BOOKEND + spare > end;
    if (cursor > start + 0.01 && (onePerShelf || full)) {
      const firstFits = cursor + fp(sec.books[0]) + BOOKEND <= end;
      if ((!tight || !firstFits || onePerShelf) && !next()) return null;
    }
    labels.push({ shelf, x: cursor + Math.min(len, 0.12) / 2 + 0.01, text: sec.key, count: sec.books.length });
    for (const b of sec.books) {
      let p = place(b, shelf, cursor, tight);
      if (cursor + p.width > end) {
        if (!next()) return null;
        p = place(b, shelf, cursor, tight);
      }
      placements.push(p.placement);
      cursor += p.width;
    }
    if (cursor + BOOKEND + 0.006 <= end) bookends.push({ shelf, x: cursor + 0.002 });
    cursor += BOOKEND + 0.004 + spare;
  }
  return { placements, bookends, labels, shelvesUsed: si + 1, tight };
}

// The nook layout, tight if the books do not fit with the full spare space.
export function packNook(books, shelves) {
  const res = layoutNook(books, shelves) ?? layoutNook(books, shelves, { tight: true });
  if (!res) throw new Error(`${books.length} books do not fit on ${shelves.length} shelves`);
  return res;
}

// A run of shelves in reading order. The books spread evenly over the shelves, so that each shelf
// keeps some room; the last shelf of the section is about half full, which keeps spare space at
// the end of the section.
export function layoutRun(books, shelves, ao = () => 1) {
  const total = books.reduce((s, b) => s + footprintOf(b), 0);
  const n = shelves.length;
  const perShelf = Math.min(USABLE * 0.9, total / Math.max(1, n - 0.5));
  const placements = [];
  let k = 0;
  let cursor = BAY.side + 0.004;
  let used = 0;
  let acc = 0;
  for (const b of books) {
    const f = footprintOf(b);
    // Moves to the next shelf when this book would end past the goal of the shelf, or past its end.
    const goal = perShelf * (k + 1);
    if (used > 0 && k < n - 1 && (acc + f / 2 > goal || used + f > USABLE)) {
      k++;
      cursor = BAY.side + 0.004;
      used = 0;
    }
    if (used + f > USABLE + 0.002) throw new Error('shelf overflow');
    const p = place(b, shelves[k], cursor);
    p.placement.ao = ao(shelves[k]);
    placements.push(p.placement);
    cursor += p.width;
    used += p.width;
    acc += f;
  }
  return { placements, shelvesUsed: k + 1, fill: total / (USABLE * n) };
}

// The length of shelf that a list of books needs.
export function shelfLength(books) {
  return books.reduce((s, b) => s + footprintOf(b), 0);
}

// The length of books that one bay takes, with room on each shelf.
export const BAY_CAPACITY = BAY.shelves * USABLE * FILL;

// The number of whole bays that a section takes (grand hall).
export const sectionBays = (books) => Math.max(1, Math.ceil(shelfLength(books) / BAY_CAPACITY));

// The number of whole shelves that a section takes (home library, gallery library).
export const sectionShelves = (books, fill = FILL) => Math.max(1, Math.ceil(shelfLength(books) / (USABLE * fill)));

// Sections that take whole shelves: each section starts on a new shelf and spreads its books
// evenly over its shelves (layoutRun). Returns null if the shelves run out.
export function layoutShelfSections(sections, shelves, { fill = FILL, ao = () => 1 } = {}) {
  let k = 0;
  const placements = [];
  const parts = [];
  for (const sec of sections) {
    const n = sectionShelves(sec.books, fill);
    if (k + n > shelves.length) return null;
    const run = shelves.slice(k, k + n);
    const res = layoutRun(sec.books, run, ao);
    placements.push(...res.placements);
    parts.push({ ...sec, shelves: run, first: k, count: n, placements: res.placements });
    k += n;
  }
  return { placements, sections: parts, shelvesUsed: k };
}
