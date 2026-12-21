// The order of the books, the same in every scene:
// genre family, genre, author by surname, then the blocks of one author by year.
// A series is one block (with the year of its first book). Single books stand between the blocks.

import { familyIndex, genreOrder } from './genres.js';

const collator = new Intl.Collator('en', { sensitivity: 'base', numeric: true });

// Splits "Given Names Surname" into the two parts. A single name is the surname.
export function splitName(author) {
  const first = author.split(/\s*(?:,|&| and )\s*/)[0].trim();
  const words = first.split(/\s+/);
  if (words.length === 1) return { given: '', surname: words[0] };
  return { given: words.slice(0, -1).join(' '), surname: words[words.length - 1] };
}

const yearKey = (y) => (y == null ? Number.POSITIVE_INFINITY : y);

// A series stays in the genre of its first book.
export function unifySeriesGenres(books) {
  const first = new Map();
  for (const b of books) {
    if (!b.series) continue;
    const key = b.surname + '|' + b.given + '|' + b.series;
    const cur = first.get(key);
    if (!cur || (b.seriesIndex ?? 1e9) < (cur.seriesIndex ?? 1e9)) first.set(key, b);
  }
  for (const b of books) {
    if (!b.series) continue;
    b.genre = first.get(b.surname + '|' + b.given + '|' + b.series).genre;
  }
}

export function sortBooks(books) {
  unifySeriesGenres(books);
  // The year of each series block is the year of its first book.
  const seriesYear = new Map();
  for (const b of books) {
    if (!b.series) continue;
    const key = b.surname + '|' + b.given + '|' + b.series;
    const cur = seriesYear.get(key);
    if (!cur || (b.seriesIndex ?? 1e9) < cur.index) {
      seriesYear.set(key, { index: b.seriesIndex ?? 1e9, year: yearKey(b.year) });
    }
  }
  const keyed = books.map((b) => {
    const blockYear = b.series
      ? seriesYear.get(b.surname + '|' + b.given + '|' + b.series).year
      : yearKey(b.year);
    return {
      b,
      family: familyIndex(b.genre),
      genre: genreOrder(b.genre),
      blockYear,
      block: b.series ? 's:' + b.series : 'b:' + b.title,
    };
  });
  keyed.sort((x, y) =>
    x.family - y.family ||
    x.genre - y.genre ||
    collator.compare(x.b.surname, y.b.surname) ||
    collator.compare(x.b.given, y.b.given) ||
    x.blockYear - y.blockYear ||
    collator.compare(x.block, y.block) ||
    (x.b.seriesIndex ?? 0) - (y.b.seriesIndex ?? 0) ||
    collator.compare(x.b.title, y.b.title));
  return keyed.map((k) => k.b);
}
