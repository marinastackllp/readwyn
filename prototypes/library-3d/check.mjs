// Checks the data rules of the prototype without a browser:
//   node prototypes/library-3d/check.mjs
// The order check needs the owner's books in .design-cache/spines/data/books.json. The plans of
// the four spaces (src/plan.js) are checked for 22 to 60,000 generated books.

import { existsSync, readFileSync } from 'node:fs';
import { generateBooks } from './src/generate.js';
import { sortBooks, splitName } from './src/order.js';
import { FIXED } from './src/owner.js';
import { GENRES, familyName } from './src/genres.js';
import { measure } from './src/physical.js';
import { BAY } from './src/dims.js';
import { tierFor, planNook, planHome, planGallery, planHall, galleryAisles, hallPath, hallFloorOf, HALL } from './src/plan.js';

let failures = 0;
const check = (ok, message) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${message}`);
  if (!ok) failures++;
};

// The generated books.
const a = generateBooks();
const b = generateBooks();
check(a.length === 10000, 'the generator makes 10,000 books');
check(JSON.stringify(a) === JSON.stringify(b), 'the same seed gives the same books');
check(a.every((x) => x.title && x.author && x.genre && x.year && x.pages && x.status), 'each book has a title, an author, a genre, a year, a page count, and a status');
const genres = new Set(a.map((x) => x.genre));
check(GENRES.every((g) => genres.has(g)), `all ${GENRES.length} genres have books`);
const series = new Map();
for (const x of a) if (x.series) {
  const key = x.author + '|' + x.series;
  if (!series.has(key)) series.set(key, new Set());
  series.get(key).add(x.genre);
}
check([...series.values()].every((s) => s.size === 1), 'each series stays in one genre');
const share = a.filter((x) => x.series).length / a.length;
check(share > 0.25 && share < 0.5, `about a third of the books are in a series (${(share * 100).toFixed(0)} %)`);
const perAuthor = new Map();
for (const x of a) perAuthor.set(x.author, (perAuthor.get(x.author) ?? 0) + 1);
const counts = [...perAuthor.values()];
check(counts.filter((n) => n === 1).length / counts.length > 0.35 && Math.max(...counts) >= 30, `most authors have few books and some have dozens (${perAuthor.size} authors, at most ${Math.max(...counts)} books)`);
const reading = a.filter((x) => x.status === 'reading').length;
check(reading > 0 && reading < 20, `a few books are being read (${reading})`);
for (const x of a) measure(x);
check(a.every((x) => x.w > 0.002 && x.h <= 0.27 && x.h > 0.15), 'each book has a thickness and a height that fits a shelf');

// The order of the owner's 22 books.
const dataUrl = new URL('../../.design-cache/spines/data/books.json', import.meta.url);
if (!existsSync(dataUrl)) {
  console.log('skip the order of the 22 books: .design-cache/spines/data/books.json is missing');
} else {
  const raw = JSON.parse(readFileSync(dataUrl, 'utf8'));
  const books = sortBooks(raw.map((r) => ({ ...r, ...splitName(r.author), genre: FIXED[r.id][0], format: FIXED[r.id][1] })));
  const expected = [
    'No Longer Human', 'White Nights', 'Heaven', 'South of the Border, West of the Sun', 'THE GREAT GRAVEYARD', 'A Little Life',
    'The Thorn Birds',
    'Mythos: A Retelling of the Myths of Ancient Greece', 'Heroes', 'Troy', 'Odyssey', 'The Song of Achilles', 'Circe',
    'Foundation', 'Foundation and Empire', 'Second Foundation', 'Flowers for Algernon',
    'Shadow Slave - Vol. 1 - Child of Shadows',
    'The Ballad of Songbirds and Snakes (Large Print): A Hunger Games Novel', 'Sunrise on the Reaping (A Hunger Games Novel)',
    'Tuesdays With Morrie', 'Letters to Milena',
  ];
  const got = books.map((x) => x.title);
  check(JSON.stringify(got) === JSON.stringify(expected), 'the 22 books stand in the order of the plan');
  if (JSON.stringify(got) !== JSON.stringify(expected)) console.log(got);
  const fam = {};
  for (const x of books) fam[familyName(x.genre)] = (fam[familyName(x.genre)] ?? 0) + 1;
  check(JSON.stringify(fam) === JSON.stringify({ Fiction: 13, Speculative: 5, 'Young readers': 2, Nonfiction: 2 }), `four family sections: ${JSON.stringify(fam)}`);
  const nlh = books.find((x) => x.title === 'No Longer Human');
  check(nlh.status === 'reading' && nlh.percentRead === 7, 'No Longer Human is being read, at 7 %');
  check(books.filter((x) => x.status === 'unread').length === 5, '5 books are unread');
  for (const x of books) measure(x);
  const nook = planNook(books);
  check(nook.shelvesUsed === 2 && nook.placements[0].shelf.index === 4 && !nook.tight, 'the 22 books stand on shelf 5 of the nook and the shelf below');
  const home = planHome(books);
  const homeBays = [...new Set(home.placements.map((p) => p.bay.info.index))];
  check(homeBays.length === 1 && homeBays[0] === 1 && home.placements[0].shelf.index === 6, 'the 22 books stand in the left middle bay of the home library, from shelf 7 down');
}

// --- The plans of the four spaces ---

const PLANS = { nook: planNook, home: planHome, gallery: planGallery, hall: planHall };
const EXPECTED_TIER = { 22: 'nook', 200: 'nook', 201: 'home', 600: 'home', 1200: 'home', 1201: 'gallery', 3000: 'gallery', 5000: 'gallery', 5001: 'hall', 10000: 'hall', 40000: 'hall', 60000: 'hall' };
const DEG = Math.PI / 180;

// Every book has one place, in the order of the books, and the places follow the reading order
// of the shelves: shelf by shelf, left to right on each shelf. No book sticks out of its shelf.
function checkPlaces(label, books, plan) {
  const ids = plan.placements.map((p) => p.book.id);
  check(ids.length === books.length && new Set(ids).size === books.length, `${label}: every book has one place (${ids.length})`);
  check(ids.every((id, i) => id === books[i].id), `${label}: the places follow the order of the books`);
  const rank = new Map(plan.shelfOrder.map((sh, i) => [sh, i]));
  let ok = true, inside = true, prev = null;
  for (const p of plan.placements) {
    const r = rank.get(p.shelf);
    if (r === undefined) ok = false;
    else if (prev && (r < prev.r || (r === prev.r && p.x <= prev.x))) ok = false;
    prev = { r, x: p.x };
    const half = (p.book.w + p.book.h * Math.abs(Math.sin(p.lean))) / 2;
    if (p.x - half < BAY.side - 1e-4 || p.x + half > BAY.width - BAY.side + 1e-4) inside = false;
  }
  check(ok, `${label}: the places follow the reading order of the shelves`);
  check(inside, `${label}: no book sticks out of its shelf`);
}

const galleryLengths = [];
for (const n of Object.keys(EXPECTED_TIER).map(Number)) {
  const books = sortBooks(generateBooks(undefined, n));
  for (const x of books) measure(x);
  const tier = tierFor(n);
  check(tier === EXPECTED_TIER[n], `${n} books: the tier is ${tier}`);
  const plan = PLANS[tier](books);
  checkPlaces(`${n} books`, books, plan);
  const withBooks = new Set(plan.placements.map((p) => p.bay));
  if (tier === 'nook') {
    check(plan.bays.length === 1 && withBooks.size === 1, `${n} books: one bay, ${plan.shelvesUsed} shelves${plan.tight ? ' (tight)' : ''}`);
    const order = plan.shelfOrder.map((sh) => sh.index);
    check(JSON.stringify(order) === '[4,3,2,1,0,5,6]', `${n} books: the books start at shelf 5 of 7, then go down, then up`);
  } else if (tier === 'home') {
    const lower = plan.bays.filter((b) => withBooks.has(b)).map((b) => b.info.index);
    const upper = plan.tierBays.filter((b) => withBooks.has(b)).length;
    const middle = plan.need <= 28;
    check(middle ? lower.every((k) => k >= 1 && k <= 4) : lower.length === 6, `${n} books: books in bays ${lower.join(', ')}${upper ? ` and ${upper} columns of the upper tier` : ''} (${plan.need} shelves)`);
    check(!upper || lower.length === 6, `${n} books: the upper tier holds books only when the 6 lower bays are full`);
    const first = plan.placements[0];
    check(first.shelf.index === 6, `${n} books: the books start at the top shelf that the user can reach (shelf 7)`);
  } else if (tier === 'gallery') {
    check(plan.bays.every((b) => withBooks.has(b)), `${n} books: no bay is empty (${plan.bays.length} bays in ${plan.runs.length} runs)`);
    const narrowest = galleryAisles(plan)[0];
    check(narrowest.width >= 2.5, `${n} books: the narrowest aisle is ${narrowest.width.toFixed(2)} m (${narrowest.between.join(' – ')})`);
    check(plan.geometry.halfWidth * 2 === 9, `${n} books: the room is 9 m wide and ${plan.geometry.length.toFixed(1)} m long`);
    const sides = plan.runs.map((r) => r.side);
    check(sides.indexOf(-1) === -1 || sides.lastIndexOf(1) < sides.indexOf(-1), `${n} books: the left wall comes first, then the right wall`);
    const lz = plan.runs.filter((r) => r.side > 0).map((r) => r.z), rz = plan.runs.filter((r) => r.side < 0).map((r) => r.z);
    check(lz.every((z, i) => !i || z > lz[i - 1]) && rz.every((z, i) => !i || z < rz[i - 1]), `${n} books: the left wall runs from the entrance inward, the right wall back to the entrance`);
    check(plan.runs.every((r) => r.label && r.sections.length), `${n} books: each run has a sign`);
    galleryLengths.push([n, plan.geometry.length, plan.bays.length]);
  } else {
    const H = plan.geometry;
    check(plan.bays.length === plan.slotCount && plan.stocked.every((r) => r.bays.length), `${n} books: no bay is empty, no room without books among the stocked rooms`);
    const floorsWanted = Math.ceil(plan.stockedRooms / (2 * HALL.maxPerSide));
    check(plan.floors === Math.max(1, floorsWanted), `${n} books: ${plan.slotCount} bays in ${plan.stockedRooms} rooms on ${plan.floors} floor(s)`);
    check(plan.perSide >= 5 && plan.perSide <= 15 && plan.perSide === Math.max(5, Math.ceil(plan.stockedRooms / (2 * plan.floors))), `${n} books: ${plan.perSide} rooms on each side of each floor; the hall is ${H.z1.toFixed(1)} m long`);
    const perFloorSide = new Map();
    for (const r of plan.rooms) perFloorSide.set(`${r.floor}${r.side}`, (perFloorSide.get(`${r.floor}${r.side}`) ?? 0) + 1);
    check([...perFloorSide.values()].every((c) => c === plan.perSide), `${n} books: every floor has the same plan`);
    const firstReading = plan.rooms.findIndex((r) => !r.bays.length);
    check(firstReading === -1 || plan.rooms.slice(firstReading).every((r) => !r.bays.length), `${n} books: the ground floor fills first, then the floor above, each from the entrance`);
    check(plan.directory.length === plan.floors && plan.directory.every((d) => d.rooms.every((r) => r.floor === d.floor)), `${n} books: a directory for each floor`);
    if (n === 10000) check(plan.stockedRooms === 9 && plan.floors === 1 && plan.slotCount === 70, '10,000 books: 70 bays in 9 rooms on one floor, as accepted');
    if (n === 60000) check(plan.floors === 2, '60,000 books: two floors');
    if (n === 40000) console.log(`note 40,000 books need ${plan.stockedRooms} rooms; ${plan.stockedRooms > 30 ? 'more than 30, so two floors' : 'one floor'}`);
    if (plan.floors > 1) {
      check(H.rise <= 0.18 && H.gallery >= 3, `${n} books: steps of ${(H.rise * 100).toFixed(0)} cm, galleries ${H.gallery} m wide`);
      // A glide from the entrance to a room on the top floor, and back to the ground floor, goes by the stair.
      const top = plan.stocked.filter((r) => r.floor === plan.floors - 1).at(-1);
      const eye = 1.65;
      const up = hallPath(plan, [0, eye, 1.6], top, null, eye);
      const end = up.at(-1);
      const byStair = (pts) => pts.filter((p, i) => i && Math.abs(p[1] - pts[i - 1][1]) > 0.01).every((p) => p[2] >= H.zBridge - 0.1 && Math.abs(p[0]) <= H.stairHalf + 0.1);
      check(hallFloorOf(H, end[1]) === top.floor && byStair([[0, eye, 1.6], ...up]), `${n} books: a glide to room ${top.number} on the top floor climbs the stair`);
      const down = hallPath(plan, end, plan.stocked[0], null, eye);
      check(hallFloorOf(H, down.at(-1)[1]) === 0 && byStair([end, ...down]), `${n} books: a glide back to room 1 descends the stair`);
    }
  }
}
galleryLengths.sort((a, b) => a[0] - b[0]);
check(galleryLengths.every(([, L], i) => !i || L > galleryLengths[i - 1][1]), `the gallery grows longer with more books: ${galleryLengths.map(([n, L, b]) => `${n} → ${b} bays, ${L.toFixed(1)} m`).join('; ')}`);
const g1201 = galleryLengths.find(([n]) => n === 1201)[2], g5000 = galleryLengths.find(([n]) => n === 5000)[2];
check(g1201 >= 7 && g1201 <= 10 && g5000 >= 27 && g5000 <= 33, `the gallery has about 8 bays for 1,201 books (${g1201}) and about 30 for 5,000 (${g5000})`);

console.log(failures ? `${failures} check(s) failed` : 'all checks passed');
process.exit(failures ? 1 : 0);
