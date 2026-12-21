// The plans of the four spaces, without three.js: which tier a library gets, where each bay
// stands, and where each book goes. The scenes build their geometry from these plans; check.mjs
// checks them in Node.
//
// A bay of a plan is {origin, right, normal, info, shelves}: `origin` is the front-left-bottom
// corner in world space, `right` runs along the shelves, `normal` points out of the front (plain
// arrays of 3). A shelf is {bay, index, y, clear}; `y` is the top of the shelf board in bay-local y.

import { BAY, shelfY } from './dims.js';
import { familyName } from './genres.js';
import { groupSections, packNook, layoutShelfSections, layoutRun, sectionBays, sectionShelves } from './layout.js';

// --- Tiers ---

export const TIERS = [
  { name: 'nook', title: 'Reading nook', max: 200 },
  { name: 'home', title: 'Home library', max: 1200 },
  { name: 'gallery', title: 'Gallery library', max: 5000 },
  { name: 'hall', title: 'Grand hall', max: Infinity },
];

// The tier for a number of books: 1–200 nook, 201–1,200 home, 1,201–5,000 gallery, 5,001+ hall.
export function tierFor(count) {
  return TIERS.find((t) => count <= t.max).name;
}

// --- Bays ---

const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

export function planBay(origin, right, normal, info = {}, shelfYs = null) {
  const bay = { origin, right, normal, info, shelves: [] };
  const ys = shelfYs ?? Array.from({ length: BAY.shelves }, (_, i) => shelfY(i));
  ys.forEach((y, i) => {
    const top = i + 1 < ys.length ? ys[i + 1] - BAY.board : BAY.height - BAY.board;
    bay.shelves.push({ bay, index: i, y, clear: top - y });
  });
  return bay;
}

// A world point of a plan bay, from bay-local coordinates.
export function bayPoint(bay, x, y, z) {
  const up = cross(bay.normal, bay.right);
  return [0, 1, 2].map((k) => bay.origin[k] + bay.right[k] * x + up[k] * y + bay.normal[k] * z);
}

// The floor rectangle of a bay: [x0, z0, x1, z1].
export function bayRect(bay) {
  const pts = [[0, 0], [BAY.width, 0], [0, -BAY.depth], [BAY.width, -BAY.depth]].map(([x, z]) => bayPoint(bay, x, 0, z));
  return [Math.min(...pts.map((p) => p[0])), Math.min(...pts.map((p) => p[2])), Math.max(...pts.map((p) => p[0])), Math.max(...pts.map((p) => p[2]))];
}

const topDown = (bay) => [...bay.shelves].reverse();

// The label of a section at its first shelf, and the bookend after its last book.
function labelsAndBookends(sections) {
  const labels = [], bookends = [];
  for (const sec of sections) {
    const first = sec.placements[0];
    const last = sec.placements[sec.placements.length - 1];
    labels.push({ shelf: first.shelf, x: BAY.side + 0.07, text: sec.key, count: sec.books.length });
    const x = last.x + last.book.w / 2 + 0.004;
    if (x + 0.02 < BAY.width - BAY.side) bookends.push({ shelf: last.shelf, x });
  }
  return { labels, bookends };
}

// The first letter of the surname, or the first two letters when one letter is not enough to
// tell two places apart.
const initial = (b, two = false) => {
  const s = (b.surname || b.author).normalize('NFD').replace(/[̀-ͯ]/g, '');
  return two ? s[0].toUpperCase() + s[1].toLowerCase() : s[0].toUpperCase();
};

// The signs of a list of places (rooms or runs) in order: each place names its genres, and the
// author range of a genre that spans places. `place.sections` is [{genre, books, split}].
export function signLabels(places) {
  places.forEach((place, k) => {
    const prev = places[k - 1]?.sections.at(-1);
    const next = places[k + 1]?.sections[0];
    place.label = place.sections.map((sec) => {
      if (!sec.split) return sec.genre;
      const first = sec.books[0], last = sec.books[sec.books.length - 1];
      const twoFirst = prev && prev.genre === sec.genre && initial(prev.books.at(-1)) === initial(first);
      const twoLast = next && next.genre === sec.genre && initial(next.books[0]) === initial(last);
      return `${sec.genre} ${initial(first, twoFirst)}–${initial(last, twoLast)}`;
    }).join(' · ');
  });
}

// Splits the books of each section into the places (rooms or runs) where they stand.
function sectionsByPlace(sections, placeOf) {
  for (const sec of sections) {
    const parts = new Map();
    for (const pl of sec.placements) {
      const place = placeOf(pl.bay);
      if (!parts.has(place)) parts.set(place, []);
      parts.get(place).push(pl.book);
    }
    for (const [place, part] of parts) place.sections.push({ genre: sec.key, books: part, split: parts.size > 1 });
  }
}

// --- Reading nook (1 to 200 books) ---

// One bay. The books start on the shelf at eye height (shelf 5 of 7), then go to the shelves
// below it, then to the shelves above it.
export const NOOK_SHELVES = [4, 3, 2, 1, 0, 5, 6];

export function planNook(books) {
  const bay = planBay(null, null, null, { name: 'nook bay' });
  const shelfOrder = NOOK_SHELVES.map((i) => bay.shelves[i]);
  const layout = packNook(books, shelfOrder);
  return { tier: 'nook', bays: [bay], shelfOrder, ...layout };
}

// --- Home library (201 to 1,200 books) ---

// The upper tier above the 6 bays: three shelves in each column, at 2.2, 2.6, and 3.0 m. Its
// columns are bays whose origin is 2.12 m up.
export const HOME_TIER = { base: 2.12, shelves: [0.08, 0.48, 0.88] };

// Each genre family is one section, with a label. The sections run from the left bay to the right
// bay; in each bay, the books start at the top shelf that the user can reach (shelf 7) and go down.
// Sections take whole shelves. The 6 lower bays fill first, the upper tier only when they are full.
// With few books (when the sections fit in 4 bays), the books stand in the 4 middle bays and the
// outer bays hold only objects.
export function planHome(books) {
  const bays = Array.from({ length: 6 }, (_, k) => planBay(null, null, null, { index: k }));
  const tier = Array.from({ length: 6 }, (_, k) => planBay(null, null, null, { index: k, tier: true }, HOME_TIER.shelves));
  const sections = groupSections(books, (b) => familyName(b.genre));
  const need = sections.reduce((s, sec) => s + sectionShelves(sec.books), 0);
  let shelfOrder;
  if (need <= 4 * BAY.shelves) shelfOrder = bays.slice(1, 5).flatMap(topDown);
  else if (need <= 6 * BAY.shelves) shelfOrder = bays.flatMap(topDown);
  else shelfOrder = [...bays.flatMap(topDown), ...tier.flatMap(topDown)];
  const res = layoutShelfSections(sections, shelfOrder) ?? layoutShelfSections(sections, shelfOrder, { fill: 0.88 });
  if (!res) throw new Error(`${books.length} books do not fit in the home library`);
  const used = new Set(res.placements.map((p) => p.bay));
  return {
    tier: 'home', bays, tierBays: tier, shelfOrder, need,
    placements: res.placements, sections: res.sections,
    booksIn: (bay) => used.has(bay),
    ...labelsAndBookends(res.sections),
  };
}

// --- Gallery library (1,201 to 5,000 books) ---

// One long, tall room, 9 m wide. Runs of bays stand along both long walls, between tall windows.
// Reading tables stand in the middle, armchairs by the window at the far end. The entrance is at
// z = 0; the room runs along +z. Seen from the entrance, the left wall is at x = +halfWidth.
export const GALLERY = {
  halfWidth: 4.5,
  wall: 0.45, // deep walls, so that the windows have deep reveals
  height: 5.8,
  entry: 1.8, // from the entrance wall to the first window
  window: 1.5,
  pier: 0.3, // plaster between a window and a run
  far: 5.2, // from the last window to the far wall: the armchairs
  maxRun: 4, // bays in one run
  winY0: 0.55,
  winY1: 4.75,
  tableHalf: 1.04, // half the width of a table with its benches
  aisle: 2.5,
};

// Each genre is one section. A section takes whole shelves, filled to about 86 %, so that a
// library has bays only for its books; the sections run on from shelf to shelf and from bay to
// bay. The order of the bays: the left wall from the entrance to the far end, then the right wall
// from the far end back to the entrance. Each wall reads from left to right; each bay from the
// top shelf down.
export function planGallery(books) {
  const G = GALLERY;
  const W = BAY.width, D = BAY.depth, hw = G.halfWidth;
  const sections = groupSections(books, (b) => b.genre);
  const shelvesNeeded = sections.reduce((s, sec) => s + sectionShelves(sec.books), 0);
  const B = Math.max(1, Math.ceil(shelvesNeeded / BAY.shelves));
  const Bl = Math.ceil(B / 2), Br = B - Bl;
  const R = Math.ceil(Bl / G.maxRun);
  const split = (n, r) => Array.from({ length: r }, (_, k) => Math.floor(n / r) + (k < n % r ? 1 : 0));
  const leftSizes = split(Bl, R), rightSizes = split(Br, R);
  const maxRun = Math.max(...leftSizes);
  const S = maxRun * W; // the width of the place of a run
  const P = G.window + 2 * G.pier + S; // the pitch of the windows
  const L = G.entry + R * P + G.window + G.far;
  const slotZ = (r) => G.entry + r * P + G.window + G.pier;
  const windows = Array.from({ length: R + 1 }, (_, r) => G.entry + r * P); // the start z of each window

  const runs = [];
  const bays = [];
  const addRun = (side, r, n) => {
    if (!n) return;
    const z0 = slotZ(r) + (S - n * W) / 2;
    const run = { index: runs.length, side, slot: r, bays: [], sections: [], z: z0 + (n * W) / 2, z0, z1: z0 + n * W, x: side * (hw - D) };
    for (let k = 0; k < n; k++) {
      const bay = side > 0
        ? planBay([hw - D, 0, z0 + k * W], [0, 0, 1], [-1, 0, 0], { run, k })
        : planBay([-hw + D, 0, z0 + (n - k) * W], [0, 0, -1], [1, 0, 0], { run, k });
      run.bays.push(bay);
      bays.push(bay);
    }
    runs.push(run);
  };
  for (let r = 0; r < R; r++) addRun(1, r, leftSizes[r]);
  for (let r = R - 1; r >= 0; r--) addRun(-1, r, rightSizes[r]);

  const shelfOrder = bays.flatMap(topDown);
  const res = layoutShelfSections(sections, shelfOrder, { ao: (shelf) => (shelf.bay.info.run.side > 0 ? 0.92 : 0.88) });
  if (!res) throw new Error('the gallery has too few shelves');
  sectionsByPlace(res.sections, (bay) => bay.info.run);
  signLabels(runs.filter((r) => r.sections.length));

  // Furniture: a reading table with benches opposite each run, and the armchairs at the far end.
  const tableLength = Math.max(1.2, Math.min(3.0, P - G.aisle - 0.2));
  const tables = Array.from({ length: R }, (_, r) => ({ z: slotZ(r) + S / 2, length: tableLength }));
  const lounge = { z: L - 2.3 };
  const obstacles = [];
  for (const run of runs) obstacles.push({ kind: 'run', group: 'run' + run.index, rect: [run.side > 0 ? hw - D : -hw, run.z0, run.side > 0 ? hw : -hw + D, run.z1] });
  tables.forEach((t, k) => obstacles.push({ kind: 'table', group: 'table' + k, rect: [-G.tableHalf, t.z - t.length / 2 - 0.02, G.tableHalf, t.z + t.length / 2 + 0.02] }));
  // The two armchairs, the side table between them, and the lamp: one group.
  obstacles.push({ kind: 'lounge', group: 'lounge', rect: [-1.65, lounge.z - 0.55, 1.65, lounge.z + 0.85] });

  return {
    tier: 'gallery', geometry: { ...G, length: L, runs: R, slotWidth: S, pitch: P, windows, slotZ: Array.from({ length: R }, (_, r) => slotZ(r)) },
    bays, runs, shelfOrder, shelvesNeeded,
    placements: res.placements, sections: res.sections,
    tables, lounge, obstacles,
    ...labelsAndBookends(res.sections),
  };
}

// The gap between two floor rectangles [x0, z0, x1, z1].
export function rectGap(a, b) {
  const dx = Math.max(0, a[0] - b[2], b[0] - a[2]);
  const dz = Math.max(0, a[1] - b[3], b[1] - a[3]);
  return Math.hypot(dx, dz);
}

// The narrowest aisle of the gallery: between the furniture and the runs, between two pieces of
// furniture, and between the armchairs and the long walls.
export function galleryAisles(plan) {
  const out = [];
  const obs = plan.obstacles;
  for (let i = 0; i < obs.length; i++) {
    for (let j = i + 1; j < obs.length; j++) {
      const a = obs[i], b = obs[j];
      if (a.kind === 'run' && b.kind === 'run') continue; // runs along one wall are not an aisle
      out.push({ between: [a.group, b.group], width: rectGap(a.rect, b.rect) });
    }
  }
  const hw = plan.geometry.halfWidth;
  for (const o of obs.filter((o) => o.kind === 'lounge')) {
    out.push({ between: [o.group, 'left wall'], width: hw - o.rect[2] });
    out.push({ between: [o.group, 'right wall'], width: o.rect[0] + hw });
  }
  return out.sort((a, b) => a.width - b.width);
}

// --- Grand hall (5,001 books and more) ---

export const HALL = {
  wall: 0.3,
  roomWidth: 7.0, // along the hall
  roomDepth: 6.0,
  roomHeight: 4.2,
  opening: 3.6, // the width of a room's opening to the hall
  openingHeight: 3.2,
  storey: 4.8, // from one floor to the next
  entry: 3.0, // from the entrance wall to the first room
  endGap: 3.0, // from the last room to the end wall (one floor)
  minPerSide: 5,
  maxPerSide: 15,
  slots: 8, // bays per room: 2 + 4 + 2
  bayGap: 2.1, // the depth into the room where the side bays start
  gallery: 3.4, // the width of the walkways of the upper floors
  // The stair (more than one floor): two flights side by side at the far end of the hall. Flight A
  // climbs toward the end wall to a landing at half the storey; flight B climbs back to a bridge
  // that crosses the void between the galleries.
  flightWidth: 2.4,
  spine: 0.1, // half the width of the wall between the flights
  steps: 16, // per flight
  going: 0.3, // the depth of one step
  landing: 2.2,
  bridge: 2.6,
};

export const FLOOR_NAMES = ['Ground floor', 'First floor', 'Second floor', 'Third floor', 'Fourth floor', 'Fifth floor'];

// The geometry of a hall with `perSide` rooms on each side of each of `floors` floors.
export function hallGeometry(perSide, floors) {
  const H = { ...HALL, perSide, floors };
  H.nave = floors > 1 ? 6.5 : 5.0; // |x| of the inner face of the hall walls
  H.front = H.nave + H.wall; // |x| of the mouth of a room, inside
  H.back = H.front + H.roomDepth; // |x| of the back wall of a room, inside
  H.pitch = H.roomWidth + H.wall;
  H.voidHalf = H.nave - H.gallery; // |x| of the edge of the galleries
  H.rise = H.storey / 2 / H.steps; // 0.15 m
  H.flight = H.steps * H.going;
  H.zWall = (i) => H.entry + i * H.pitch; // the partition before room i
  H.runEnd = H.zWall(perSide) + H.wall;
  if (floors > 1) {
    H.zBridge = H.runEnd + 0.4; // the entrance side of the bridge
    H.zs = H.zBridge + H.bridge; // the foot of the flights
    H.ze = H.zs + H.flight; // the top of flight A, the start of the landing
    H.z1 = H.ze + H.landing;
    H.stairHalf = H.spine + H.flightWidth; // |x| of the outer sides of the flights
  } else {
    H.z1 = H.runEnd + H.endGap;
  }
  H.z0 = 0;
  H.winY0 = floors * H.storey + 0.6; // the clerestory over the top floor
  H.winY1 = H.winY0 + 4.0;
  H.height = H.winY1 + 1.6; // the ceiling of the hall: 11 m with one floor
  return H;
}

// Each genre is one section. A section takes whole bays, filled to about 86 %. The sections run
// on from bay to bay, from room to room, and from floor to floor. A floor has at most 15 rooms on
// each side; each side has half of the rooms that the books need on each floor, rounded up, and
// at least 5. The rooms are in this order: the ground floor first, then the floor above; on each
// floor, by distance from the entrance, the left room before the right room. Inside a room: the
// left wall from the mouth inward, the back wall from left to right, the right wall from the back
// outward. Each bay is read from the top shelf down.
export function planHall(books) {
  const sectionList = groupSections(books, (b) => b.genre);
  let slotCount = 0;
  for (const sec of sectionList) {
    sec.first = slotCount;
    sec.count = sectionBays(sec.books);
    slotCount += sec.count;
  }
  const stockedRooms = Math.ceil(slotCount / HALL.slots);
  const floors = Math.max(1, Math.ceil(stockedRooms / (2 * HALL.maxPerSide)));
  const perSide = Math.max(HALL.minPerSide, Math.ceil(stockedRooms / (2 * floors)));
  const H = hallGeometry(perSide, floors);
  const { front: F, back: BK, roomWidth: RW } = H;
  const W = BAY.width, D = BAY.depth;

  // The rooms in order. Seen from the entrance, which looks along +z, left is +x. `side` is +1
  // for x > 0 and -1 for x < 0.
  const rooms = [];
  for (let f = 0; f < floors; f++) {
    for (let i = 0; i < perSide; i++) {
      for (const side of [1, -1]) {
        rooms.push({ index: rooms.length, floor: f, i, side, z: H.zWall(i) + H.wall + RW / 2, y: f * H.storey, sections: [], label: null, bays: [] });
      }
    }
  }
  // The bay places of one room in reading order. Seen from the mouth, right is (0, 0, s).
  const slotBay = (room, k) => {
    const s = room.side, zc = room.z, y = room.y;
    const d0 = H.bayGap, d1 = d0 + 2 * W;
    const info = { room, slot: k, role: k >= 2 && k < 6 ? 'back' : 'side' };
    if (k < 2) return planBay([s * (F + d0 + k * W), y, zc - s * (RW / 2 - D)], [s, 0, 0], [0, 0, s], info);
    if (k < 6) return planBay([s * (BK - D), y, zc - s * 2 * W + s * (k - 2) * W], [0, 0, s], [-s, 0, 0], info);
    return planBay([s * (F + d1 - (k - 6) * W), y, zc + s * (RW / 2 - D)], [-s, 0, 0], [0, 0, -s], info);
  };
  const bays = [];
  for (let g = 0; g < slotCount; g++) {
    const room = rooms[Math.floor(g / HALL.slots)];
    const bay = slotBay(room, g % HALL.slots);
    room.bays.push(bay);
    bays.push(bay);
  }
  const bayTint = (bay) => (bay.info.role === 'back' ? 0.9 : 0.96) * (bay.info.room.side > 0 ? 1 : 0.95);
  const placements = [];
  const sections = [];
  const sectionStarts = []; // the first bay of each section in each room, for the labels
  for (const sec of sectionList) {
    const shelves = bays.slice(sec.first, sec.first + sec.count).flatMap(topDown);
    const res = layoutRun(sec.books, shelves, (shelf) => bayTint(shelf.bay) * 0.92);
    placements.push(...res.placements);
    sections.push({ ...sec, shelves, placements: res.placements });
    let lastRoom = null;
    for (const bay of bays.slice(sec.first, sec.first + sec.count)) {
      if (bay.info.room !== lastRoom) sectionStarts.push({ bay, genre: sec.key });
      lastRoom = bay.info.room;
    }
  }
  sectionsByPlace(sections, (bay) => bay.info.room);
  const stocked = rooms.filter((r) => r.bays.length);
  signLabels(stocked);
  stocked.forEach((r, k) => (r.number = k + 1));
  const readingRooms = rooms.filter((r) => !r.bays.length);
  for (const r of readingRooms) r.label = 'Reading room';

  // The directories: one at the entrance for every floor, and one at the stair for each floor.
  const directory = Array.from({ length: floors }, (_, f) => ({
    floor: f,
    name: FLOOR_NAMES[f] ?? `Floor ${f}`,
    rooms: stocked.filter((r) => r.floor === f),
    reading: readingRooms.filter((r) => r.floor === f),
  }));

  return {
    tier: 'hall', geometry: H, floors, perSide, slotCount, stockedRooms,
    rooms, stocked, readingRooms, bays, bayTint, sections, sectionStarts, placements, directory,
    shelfOrder: bays.flatMap(topDown),
  };
}

// The floor of a point at eye height or at the feet.
export function hallFloorOf(H, y) {
  return Math.max(0, Math.min(H.floors - 1, Math.round((y - 1.0) / H.storey)));
}

// The path of a glide in the hall, at eye height `eye`: out of the current room through its
// opening, along the aisle of the hall (beside the tables) or along the gallery, up or down the
// stair, along the target floor, and into the target room through its opening. The ground floor
// is crossed between two tables; an upper floor is crossed over the bridge. `from` and `to` are
// [x, y, z] at eye height; `room` is the target room. Returns a list of [x, y, z].
export function hallPath(plan, from, room, to, eye) {
  const H = plan.geometry;
  const pts = [];
  const mouthIn = H.front + 0.9;
  const mouthOut = H.floors > 1 ? H.nave - H.gallery / 2 : H.nave - 1.0;
  const fromFloor = hallFloorOf(H, from[1]);
  const toFloor = room.floor;
  const tside = room.side;
  const at = (x, f, z, dy = 0) => [x, f * H.storey + eye + dy, z];
  // The room of the start, if the start is inside a room.
  let fromRoom = null;
  if (Math.abs(from[0]) > H.nave - 0.2 && from[2] < H.runEnd) {
    const s = Math.sign(from[0]);
    for (const r of plan.rooms) if (r.side === s && r.floor === fromFloor && (!fromRoom || Math.abs(r.z - from[2]) < Math.abs(fromRoom.z - from[2]))) fromRoom = r;
  }
  if (fromRoom === room) return to ? [to] : [at(room.side * mouthIn, room.floor, room.z)];
  const xa = -(H.spine + H.flightWidth / 2), xb = H.spine + H.flightWidth / 2;
  const zb = H.floors > 1 ? H.zBridge + H.bridge / 2 : 0;
  const onStair = H.floors > 1 && from[2] > H.zs - 0.2 && Math.abs(from[0]) < H.stairHalf + 0.1;
  // Crosses from the aisle of one side to the other: between two tables on the ground floor (at
  // the partition nearest to `z`), over the bridge on an upper floor.
  const cross = (f, a, b, z) => {
    if (a === b) return;
    if (f === 0) {
      let best = H.zWall(0) + H.wall / 2;
      for (let i = 0; i <= H.perSide; i++) {
        const zp = H.zWall(i) + H.wall / 2;
        if (Math.abs(zp - z) < Math.abs(best - z)) best = zp;
      }
      pts.push(at(a * mouthOut, 0, best), at(b * mouthOut, 0, best));
    } else {
      pts.push(at(a * mouthOut, f, zb), at(b * mouthOut, f, zb));
    }
  };
  let side;
  let f = fromFloor;
  if (fromRoom) {
    pts.push(at(fromRoom.side * mouthIn, f, fromRoom.z));
    pts.push(at(fromRoom.side * mouthOut, f, fromRoom.z));
    side = fromRoom.side;
  } else if (onStair) {
    // From the stair: to the landing of its storey, then on, up or down.
    f = Math.max(0, Math.min(H.floors - 2, Math.floor((from[1] - eye + 0.01) / H.storey)));
    pts.push(at(xa, f, H.ze + H.landing / 2, H.storey / 2));
    if (toFloor > f) {
      pts.push(at(xb, f, H.ze + H.landing / 2, H.storey / 2));
      pts.push(at(xb, f, H.ze - 0.3, H.storey / 2 + H.rise));
      pts.push(at(xb, f + 1, H.zs + 0.3, -H.rise));
      pts.push(at(xb, f + 1, zb));
      f++;
    } else {
      pts.push(at(xa, f, H.ze - 0.3, H.storey / 2 - H.rise));
      pts.push(at(xa, f, H.zs + 0.3, H.rise));
      pts.push(at(xa, f, H.zs - 0.8));
    }
    side = 0;
  } else {
    side = Math.abs(from[0]) > 0.5 ? Math.sign(from[0]) : tside;
    if (f > 0 && Math.abs(from[0]) < H.voidHalf) pts.push(at(side * mouthOut, f, zb)); // from the bridge
    else if (Math.abs(from[0]) < mouthOut - 0.6) {
      // From the middle of the hall: first to the aisle beside the tables.
      const dir = Math.sign(room.z - from[2]) || 1;
      pts.push(at(side * mouthOut, f, from[2] + dir * Math.min(1.2, Math.abs(room.z - from[2]))));
    }
  }
  if (f !== toFloor) {
    // To the stair of this floor.
    if (side) {
      if (f === 0) pts.push(at(side * mouthOut, 0, H.zs - 1.5));
      else pts.push(at(side * mouthOut, f, zb));
    }
    while (f < toFloor) {
      // Up: flight A to the landing, across, flight B to the bridge of the next floor.
      pts.push(f === 0 ? at(xa, 0, H.zs - 0.6) : at(xa, f, zb));
      pts.push(at(xa, f, H.zs + 0.3, H.rise));
      pts.push(at(xa, f, H.ze - 0.3, H.storey / 2 - H.rise));
      pts.push(at(xa, f, H.ze + H.landing / 2, H.storey / 2));
      pts.push(at(xb, f, H.ze + H.landing / 2, H.storey / 2));
      pts.push(at(xb, f, H.ze - 0.3, H.storey / 2 + H.rise));
      pts.push(at(xb, f + 1, H.zs + 0.3, -H.rise));
      pts.push(at(xb, f + 1, zb));
      f++;
    }
    while (f > toFloor) {
      // Down: from the bridge, flight B to the landing, across, flight A to the floor below.
      pts.push(at(xb, f, zb));
      pts.push(at(xb, f, H.zs + 0.3, -H.rise));
      pts.push(at(xb, f - 1, H.ze - 0.3, H.storey / 2 + H.rise));
      pts.push(at(xb, f - 1, H.ze + H.landing / 2, H.storey / 2));
      pts.push(at(xa, f - 1, H.ze + H.landing / 2, H.storey / 2));
      pts.push(at(xa, f - 1, H.ze - 0.3, H.storey / 2 - H.rise));
      pts.push(at(xa, f - 1, H.zs + 0.3, H.rise));
      f--;
      pts.push(f === 0 ? at(xa, 0, H.zs - 0.8) : at(xa, f, zb));
    }
    // From the stair to the aisle or the gallery of the target side.
    pts.push(f === 0 ? at(tside * mouthOut, 0, H.zs - 1.5) : at(tside * mouthOut, f, zb));
  } else if (side) {
    cross(f, side, tside, room.z);
  } else {
    pts.push(f === 0 ? at(tside * mouthOut, 0, H.zs - 1.5) : at(tside * mouthOut, f, zb));
  }
  pts.push(at(tside * mouthOut, room.floor, room.z));
  pts.push(at(tside * mouthIn, room.floor, room.z));
  if (to) pts.push(to);
  return pts;
}
