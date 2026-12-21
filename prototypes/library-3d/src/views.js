// The paths of the glides of each scene, without three.js, so that Node replays the same glides
// as the page (movement.mjs). A path is a list of points [x, y, z] at eye height, from the camera
// (not included) to the view of a book or of a place. The scenes add the point to look at.
//
// A bay is a plan bay (src/plan.js) or a real bay (src/bay.js): both have `origin`, `right`, and
// `normal` (arrays or vectors) and `info`.

import { hallPath, bayPoint } from './plan.js';
import { BAY } from './dims.js';
import { EYE } from './player.js';
import { PLAYER } from './world.js';

const arr = (a) => (Array.isArray(a) ? a : [a.x, a.y, a.z]);
const plain = (bay) => ({ origin: arr(bay.origin), right: arr(bay.right), normal: arr(bay.normal) });

// The eye in front of a bay, `out` metres from its front, at `x` along its shelves.
export function bayEye(bay, x, out) {
  const p = bayPoint(plain(bay), x, 0, out);
  p[1] = arr(bay.origin)[1] + EYE;
  return p;
}

// About the centre of the spine of a placed book, for a scene without its book set (Node).
export function bookTarget(p) {
  return bayPoint(plain(p.bay ?? p.shelf.bay), p.x, p.shelf.y + (p.book.h ?? 0.2) / 2, -0.16);
}

// The nook and the home library: straight to 0.75 m in front of the book, on the floor (a book of
// the upper tier of the home library is taken from the floor).
export function roomBookPath(p) {
  const eye = bayEye(p.bay ?? p.shelf.bay, p.x, 0.75);
  eye[1] = EYE;
  return [eye];
}

// The gallery: the aisles run between the tables and the runs. A glide to the other wall crosses
// the room between two tables.
export function galleryPaths(plan) {
  const G = plan.geometry, hw = G.halfWidth;
  const aisleX = hw - BAY.depth - 1.45;
  const crossings = [];
  const tables = plan.tables;
  if (tables.length) {
    crossings.push(tables[0].z - tables[0].length / 2 - 1.25);
    for (let k = 1; k < tables.length; k++) crossings.push((tables[k - 1].z + tables[k - 1].length / 2 + tables[k].z - tables[k].length / 2) / 2);
    crossings.push(tables.at(-1).z + tables.at(-1).length / 2 + 1.25);
  }
  const pathTo = (camPos, side, end) => {
    const from = Math.abs(camPos.x) > G.tableHalf + 0.15 ? Math.sign(camPos.x) : 0;
    const pts = [];
    if (from !== side && crossings.length) {
      let gz = crossings[0];
      for (const c of crossings) if (Math.abs(camPos.z - c) + Math.abs(c - end[2]) < Math.abs(camPos.z - gz) + Math.abs(gz - end[2])) gz = c;
      if (from) pts.push([from * aisleX, EYE, gz]);
      else pts.push([0, EYE, gz]);
      pts.push([side * aisleX, EYE, gz]);
    }
    pts.push(end);
    return pts;
  };
  return {
    book: (p, camPos) => pathTo(camPos, p.bay.info.run.side, bayEye(p.bay, p.x, 1.1)),
    run: (run, camPos) => ({
      points: pathTo(camPos, run.side, [run.side * (hw - BAY.depth - 2.4), EYE, run.z]),
      target: [run.side * (hw - 0.2), 1.35, run.z],
    }),
  };
}

// The grand hall: out of the current room around its reading table, along the hall or the
// gallery, by the stair to another floor, and into the target room (src/plan.js, hallPath).
export function hallPaths(plan) {
  const H = plan.geometry, F = H.front, floors = H.floors;
  const rooms = plan.rooms;
  const mouthIn = F + 0.9;
  // Out of a room: around its reading table first, by the aisle between the table and the side bays.
  const roomExit = (camPos) => {
    if (Math.abs(camPos.x) < F + 0.5) return [];
    const sd = Math.sign(camPos.x);
    const f = Math.max(0, Math.min(floors - 1, Math.round((camPos.y - EYE) / H.storey)));
    let room = null;
    for (const r of rooms) if (r.side === sd && r.floor === f && (!room || Math.abs(r.z - camPos.z) < Math.abs(room.z - camPos.z))) room = r;
    if (!room || Math.abs(camPos.x) - F < 1.3) return [];
    const sz = Math.sign(camPos.z - room.z) || 1;
    const out = [[sd * (F + 1.4), camPos.y, room.z + sz * 2.0]];
    if (Math.abs(camPos.z - room.z) < 1.6) out.unshift([camPos.x, camPos.y, room.z + sz * 2.0]);
    return out;
  };
  const from = (camPos) => [camPos.x, camPos.y, camPos.z];
  return {
    book: (p, camPos) => {
      const bay = p.bay;
      const room = bay.info.room;
      const eye = bayEye(bay, p.x, 1.1);
      const points = [...roomExit(camPos), ...hallPath(plan, from(camPos), room, null, EYE)];
      // Inside the room: around the reading table, by the aisle between the table and the side bays.
      const s = room.side, sz = Math.sign(eye[2] - room.z) || 1;
      if (Math.hypot(camPos.x - eye[0], camPos.y - eye[1], camPos.z - eye[2]) > 1.5) {
        points.push([s * (F + 1.4), eye[1], room.z + sz * 2.0]);
        if (bay.info.role === 'back') points.push([eye[0], eye[1], room.z + sz * 2.0]);
      }
      points.push(eye);
      return points;
    },
    room: (room, camPos) => {
      const points = [...roomExit(camPos), ...hallPath(plan, from(camPos), room, null, EYE)];
      if (!points.length) points.push([room.side * mouthIn, room.y + EYE, room.z]);
      return { points, target: [room.side * (H.back - 0.3), room.y + 1.2, room.z] };
    },
  };
}

// Moves the end of a glide path out of the solids (for example the foot of the library ladder in
// front of a bay), so that the player can take over there without a push.
export function settleView(world, points) {
  const end = arr(points[points.length - 1]).slice();
  const feet = end[1] - EYE;
  for (let i = 0; i < 40; i++) {
    const cs = world.contacts(end[0], end[2], feet, PLAYER.radius + 0.02);
    if (!cs.length) break;
    let c = cs[0];
    for (const o of cs) if (o.depth > c.depth) c = o;
    end[0] += c.nx * (c.depth + 0.002);
    end[2] += c.nz * (c.depth + 0.002);
  }
  return [...points.slice(0, -1), end];
}

// A glide path through a room (the nook, the home library) that goes around the furniture: the
// shortest way on a grid of 0.1 m cells that keeps the camera 0.2 m from every solid, then
// straight wherever the way is clear. (The camera fits where the player does not, for example
// between the foot of the library ladder and the side table; settleView keeps the end free for
// the player.) `from` is the camera {x, y, z}; `end` is the view [x, y, z] (on the floor of the
// room at y = 0).
export function roomGlidePath(world, from, end) {
  const r = 0.2, C = 0.1, feet = 0;
  const free = (x, z) => world.penetration(x, z, feet, r) === 0;
  const clear = (a, b) => {
    const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 0.05));
    for (let k = 1; k < n; k++) if (!free(a[0] + ((b[0] - a[0]) * k) / n, a[1] + ((b[1] - a[1]) * k) / n)) return false;
    return true;
  };
  const a = [from.x, from.z], b = [end[0], end[2]];
  if (clear(a, b)) return [end];
  const x0 = Math.min(a[0], b[0]) - 4, z0 = Math.min(a[1], b[1]) - 4;
  const nx = Math.ceil((Math.max(a[0], b[0]) + 4 - x0) / C), nz = Math.ceil((Math.max(a[1], b[1]) + 4 - z0) / C);
  const at = (i) => [x0 + ((i % nx) + 0.5) * C, z0 + (Math.floor(i / nx) + 0.5) * C];
  const cellOf = (p) => Math.floor((p[1] - z0) / C) * nx + Math.floor((p[0] - x0) / C);
  const known = new Map();
  const isFree = (i) => {
    if (!known.has(i)) known.set(i, free(...at(i)));
    return known.get(i);
  };
  // A* from the cell of the end to a free cell near the camera with a clear way to it.
  const start = cellOf(b);
  const h = (i) => Math.hypot(at(i)[0] - a[0], at(i)[1] - a[1]);
  const dist = new Map([[start, 0]]), prev = new Map();
  const open = [[h(start), start]];
  const done = new Set();
  let found = null;
  for (let guard = 0; open.length && guard < 100000; guard++) {
    let bi = 0;
    for (let k = 1; k < open.length; k++) if (open[k][0] < open[bi][0]) bi = k;
    const [, i] = open.splice(bi, 1)[0];
    if (done.has(i)) continue;
    done.add(i);
    if (h(i) < 0.6 && clear(at(i), a)) { found = i; break; }
    const ix = i % nx, iz = Math.floor(i / nx);
    for (const [dx, dz] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) {
      const jx = ix + dx, jz = iz + dz;
      if (jx < 0 || jz < 0 || jx >= nx || jz >= nz) continue;
      const j = jz * nx + jx;
      if (done.has(j) || !isFree(j)) continue;
      const d = dist.get(i) + Math.hypot(dx, dz) * C;
      if (d < (dist.get(j) ?? Infinity)) {
        dist.set(j, d);
        prev.set(j, i);
        open.push([d + h(j), j]);
      }
    }
  }
  if (found === null) return [end];
  // The cells from the camera to the end; then only the corners where the way is not clear.
  const cells = [];
  for (let i = found; i !== undefined; i = prev.get(i)) cells.push(at(i));
  const pts = [a, ...cells.slice(0, -1), b];
  const out = [];
  let k = 0;
  while (k < pts.length - 1) {
    let far = k + 1;
    for (let m = pts.length - 1; m > k + 1; m--) if (clear(pts[k], pts[m])) { far = m; break; }
    if (far < pts.length - 1) out.push([pts[far][0], end[1], pts[far][1]]);
    k = far;
  }
  return [...out, end];
}
