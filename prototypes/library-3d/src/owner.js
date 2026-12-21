// The 22 books of the owner. The data and the covers stay in the ignored folder
// .design-cache/spines/data/; the page reads them from there and never copies them.

import { splitName } from './order.js';
import { rngFor } from './rng.js';

export const DATA_URL = new URL('../../../.design-cache/spines/data/', import.meta.url);

// The prototype does not run the genre rules. It uses these fixed genres, and a format
// and a spine material for each book.
export const FIXED = {
  'a-little-life': ['Literary fiction', 'trade', 'paper'],
  heaven: ['Literary fiction', 'trade', 'paper'],
  'south-of-the-border-west-of-the-sun': ['Literary fiction', 'trade', 'paper'],
  'white-nights': ['Literary fiction', 'pocket', 'paper'],
  'no-longer-human': ['Literary fiction', 'trade', 'paper'],
  'the-great-graveyard': ['Literary fiction', 'trade', 'paper'],
  'the-thorn-birds': ['Historical fiction', 'mass', 'paper'],
  'mythos-a-retelling-of-the-myths-of-ancie': ['Myth & legend', 'trade', 'paper'],
  heroes: ['Myth & legend', 'trade', 'paper'],
  troy: ['Myth & legend', 'hardcover', 'paper'],
  odyssey: ['Myth & legend', 'hardcover', 'paper'],
  'the-song-of-achilles': ['Myth & legend', 'trade', 'paper'],
  circe: ['Myth & legend', 'hardcover', 'cloth'],
  foundation: ['Science fiction', 'mass', 'paper'],
  'foundation-and-empire': ['Science fiction', 'mass', 'paper'],
  'second-foundation': ['Science fiction', 'mass', 'paper'],
  'flowers-for-algernon': ['Science fiction', 'mass', 'paper'],
  'shadow-slave-vol-1-child-of-shadows': ['Fantasy', 'trade', 'paper'],
  'the-ballad-of-songbirds-and-snakes-large': ['Young adult', 'large', 'paper'],
  'sunrise-on-the-reaping-a-hunger-games-no': ['Young adult', 'hardcover', 'paper'],
  'tuesdays-with-morrie': ['Biography & memoir', 'hardcover', 'cloth'],
  'letters-to-milena': ['Biography & memoir', 'trade', 'paper'],
};

// The spine faces of the owner's books, by index into FONTS of spines.js.
const FONT = {
  'a-little-life': 4, heaven: 5, 'south-of-the-border-west-of-the-sun': 2, 'white-nights': 1,
  'no-longer-human': 0, 'the-great-graveyard': 3, 'the-thorn-birds': 5, 'mythos-a-retelling-of-the-myths-of-ancie': 7,
  heroes: 7, troy: 7, odyssey: 7, 'the-song-of-achilles': 1, circe: 1, foundation: 6,
  'foundation-and-empire': 6, 'second-foundation': 6, 'flowers-for-algernon': 2,
  'shadow-slave-vol-1-child-of-shadows': 3, 'the-ballad-of-songbirds-and-snakes-large': 4,
  'sunrise-on-the-reaping-a-hunger-games-no': 4, 'tuesdays-with-morrie': 0, 'letters-to-milena': 2,
};

// A spine shows the short title: the part before a colon or a bracket.
export function spineTitle(title) {
  return title.replace(/\s*\((?:Large Print|A Hunger Games Novel)\)/i, '').replace(/\s*[:(].*$/, '').trim();
}

function toHex(rgb) {
  return '#' + rgb.map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, '0')).join('');
}

// Samples the colours of a cover with a small k-means. Returns the clusters, largest first.
function sampleColours(img) {
  const w = 36, h = 54;
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  const ctx = c.getContext('2d', { willReadFrequently: true });
  ctx.drawImage(img, 0, 0, w, h);
  const data = ctx.getImageData(0, 0, w, h).data;
  const px = [];
  for (let i = 0; i < data.length; i += 4) px.push([data[i], data[i + 1], data[i + 2]]);
  const k = 5;
  const rng = rngFor('kmeans');
  let centres = Array.from({ length: k }, () => px[Math.floor(rng.next() * px.length)].slice());
  let assign = new Array(px.length).fill(0);
  for (let iter = 0; iter < 10; iter++) {
    for (let i = 0; i < px.length; i++) {
      let best = 0, bd = Infinity;
      for (let j = 0; j < k; j++) {
        const d = (px[i][0] - centres[j][0]) ** 2 + (px[i][1] - centres[j][1]) ** 2 + (px[i][2] - centres[j][2]) ** 2;
        if (d < bd) { bd = d; best = j; }
      }
      assign[i] = best;
    }
    const sums = Array.from({ length: k }, () => [0, 0, 0, 0]);
    for (let i = 0; i < px.length; i++) {
      const s = sums[assign[i]];
      s[0] += px[i][0]; s[1] += px[i][1]; s[2] += px[i][2]; s[3]++;
    }
    centres = sums.map((s, j) => (s[3] ? [s[0] / s[3], s[1] / s[3], s[2] / s[3]] : centres[j]));
  }
  const sizes = new Array(k).fill(0);
  for (const a of assign) sizes[a]++;
  return centres.map((c, j) => ({ rgb: c, n: sizes[j] })).sort((a, b) => b.n - a.n);
}

function lum(rgb) {
  const c = rgb.map((v) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
}

function loadImage(url) {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error('cannot load ' + url));
    img.src = url;
  });
}

export async function loadOwnerBooks() {
  const res = await fetch(new URL('books.json', DATA_URL));
  if (!res.ok) throw new Error('cannot read .design-cache/spines/data/books.json (' + res.status + ')');
  const raw = await res.json();
  return Promise.all(raw.map(async (r) => {
    const fixed = FIXED[r.id];
    if (!fixed) throw new Error('no fixed genre for ' + r.id);
    const [genre, format, material] = fixed;
    const { given, surname } = splitName(r.author);
    const coverUrl = new URL(r.cover, DATA_URL).href;
    const img = await loadImage(coverUrl);
    const clusters = sampleColours(img);
    const main = clusters[0].rgb;
    const ml = lum(main);
    const contrast = clusters.slice(1).find((c) => c.n > 40 && Math.abs(lum(c.rgb) - ml) > 0.18);
    const text = ml < 0.22 ? (material === 'cloth' ? '#d6b46a' : '#f6f1e6') : '#1b1b1b';
    return {
      id: r.id,
      title: r.title,
      spineTitle: spineTitle(r.title),
      author: r.author,
      given, surname, genre, format, material,
      series: r.series, seriesIndex: r.seriesIndex,
      year: r.year, pages: r.pages,
      status: r.status, progress: (r.percentRead ?? 0) / 100,
      color: toHex(main),
      accent: contrast ? toHex(contrast.rgb) : text,
      text,
      foil: material === 'cloth' && ml < 0.22,
      band: 0,
      font: FONT[r.id] ?? 0,
      caps: false,
      cover: coverUrl,
      coverImage: img,
      owner: true,
    };
  }));
}
