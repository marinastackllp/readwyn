// The physical size of a book: the height comes from its format, the thickness from its page count.

import { rngFor } from './rng.js';

// Heights and depths in metres. `paper` is the thickness of one page in mm. `cover` is the
// thickness of both covers together in mm.
export const FORMATS = {
  pocket: { h: 0.165, d: 0.105, paper: 0.056, cover: 0.8, hard: false },
  mass: { h: 0.176, d: 0.108, paper: 0.055, cover: 0.8, hard: false },
  trade: { h: 0.208, d: 0.137, paper: 0.058, cover: 0.9, hard: false },
  hardcover: { h: 0.237, d: 0.160, paper: 0.060, cover: 4.6, hard: true },
  large: { h: 0.262, d: 0.190, paper: 0.075, cover: 4.8, hard: true },
  manga: { h: 0.182, d: 0.128, paper: 0.060, cover: 0.9, hard: false },
  comic: { h: 0.262, d: 0.172, paper: 0.090, cover: 1.2, hard: false },
  picture: { h: 0.250, d: 0.215, paper: 0.160, cover: 5.0, hard: true },
};

export const DEFAULT_PAGES = 300;

// Sets b.w (thickness), b.h (height), and b.d (depth from spine to fore-edge), in metres.
export function measure(b) {
  const f = FORMATS[b.format];
  if (!f) throw new Error(`unknown format: ${b.format}`);
  const rng = rngFor(b.id, 'size');
  const pages = b.pages ?? DEFAULT_PAGES;
  b.h = Math.min(0.268, f.h * (1 + rng.range(-0.025, 0.025)));
  b.d = f.d * (1 + rng.range(-0.03, 0.03));
  b.w = (pages * f.paper + f.cover) / 1000;
  b.hard = f.hard;
  return b;
}
