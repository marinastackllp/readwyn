// The solids for walking in each scene, without three.js, so that Node builds them for the
// movement checks (movement.mjs). The scene builders (nook.js, home.js, gallery.js, hall.js) take
// their world from here. A solid follows the visible part that it stands for: if a scene moves or
// resizes a wall or a piece of furniture, change its solid here too.

import { World } from './world.js';
import { BAY } from './dims.js';
import { bayRect, HOME_TIER } from './plan.js';

const WALL = { wall: true };
const SHELF = { wall: true, ray: false };

// The spawn of each scene: feet at (x, y, z), and the yaw and the pitch of the view.
export const SPAWN = {
  nook: { x: 0.0, y: 0, z: 1.35, yaw: 0.12, pitch: -0.05 },
  home: { x: 0.0, y: 0, z: 2.15, yaw: 0.0, pitch: 0.03 },
  gallery: { x: 0, y: 0, z: 1.2, yaw: Math.PI, pitch: 0.02 },
  hall: { x: 0, y: 0, z: 1.6, yaw: Math.PI, pitch: 0.04 },
};

// The rooms of the nook and the home library.
export const NOOK_ROOM = { x0: -2.2, x1: 2.2, z0: -2.0, z1: 2.0, h: 2.7 };
export const HOME_ROOM = { x0: -3.0, x1: 3.0, z0: -2.6, z1: 2.6, h: 3.4 };

// The floor rectangle of a reading table (src/furniture.js, addReadingTable), with its seats.
export function tableRect({ cx, cz, length, alongX = false }) {
  const L = length / 2, half = 1.04;
  return alongX ? [cx - L - 0.02, cz - half, cx + L + 0.02, cz + half] : [cx - half, cz - L - 0.02, cx + half, cz + L + 0.02];
}

// The box of a plan bay (src/plan.js).
function addBay(world, pb) {
  const [x0, z0, x1, z1] = bayRect(pb);
  const y = pb.origin[1];
  world.box([x0, y, z0], [x1, y + BAY.height, z1], { ...SHELF, name: 'bay' });
}

// A box of side 2·r around (x, z), from y to y + h.
const around = (world, x, z, r, y, h, name, rz = r) => world.box([x - r, y, z - rz], [x + r, y + h, z + rz], { ...WALL, name });

export function nookWorld() {
  const world = new World();
  const R = NOOK_ROOM;
  world.box([-4, -0.3, -4], [4, 0, 4], { name: 'floor' });
  const N = R.z0;
  world.box([R.x0 - 1, 0, N - 1], [R.x1 + 1, 4, N], { ...WALL, name: 'north wall' });
  world.box([R.x0 - 1, 0, R.z0 - 1], [R.x0, 4, R.z1 + 1], { ...WALL, name: 'west wall' });
  world.box([R.x1, 0, R.z0 - 1], [R.x1 + 1, 4, R.z1 + 1], { ...WALL, name: 'east wall' });
  world.box([R.x0 - 1, 0, R.z1], [R.x1 + 1, 4, R.z1 + 1], { ...WALL, name: 'south wall' });
  // The built-in bookcase: one bay at x = -1.3 with a surround of 5 cm.
  const bayX = -1.3, S = 0.05, front = N + BAY.depth + 0.02;
  world.box([bayX - S, 0, N], [bayX + BAY.width + S, R.h, front], { ...SHELF, name: 'bookcase' });
  around(world, 0.95, -0.75, 0.5, 0, 0.95, 'armchair');
  around(world, 1.62, -1.4, 0.17, 0, 1.6, 'lamp');
  around(world, 0.1, -1.12, 0.3, 0, 0.56, 'side table');
  around(world, -1.85, -1.55, 0.3, 0, 1.2, 'plant');
  world.box([0.35, 0, N], [1.75, 0.65, N + 0.1], { ...WALL, name: 'radiator' });
  return world;
}

export function homeWorld() {
  const world = new World();
  const R = HOME_ROOM;
  world.box([-5, -0.3, -5], [5, 0, 5], { name: 'floor' });
  world.box([R.x0 - 1, 0, R.z0 - 1], [R.x1 + 1, 5, R.z0], { ...WALL, name: 'north wall' });
  world.box([R.x0 - 1, 0, R.z0 - 1], [R.x0, 5, R.z1 + 1], { ...WALL, name: 'west wall' });
  world.box([R.x1, 0, R.z0 - 1], [R.x1 + 1, 5, R.z1 + 1], { ...WALL, name: 'east wall' });
  world.box([R.x0 - 1, 0, R.z1], [R.x1 + 1, 5, R.z1 + 1], { ...WALL, name: 'south wall' });
  // The shelving wall, and the foot of the library ladder (x = 1.25, 0.85 m out from the rail).
  const front = R.z0 + BAY.depth;
  world.box([R.x0, 0, R.z0], [R.x1, R.h, front], { ...SHELF, name: 'shelving' });
  const ladderX = 1.25, foot = 0.85, railZ = front + 0.07;
  world.box([ladderX - 0.26, 0, front], [ladderX + 0.26, 2.4, railZ + foot + 0.05], { ...WALL, name: 'ladder' });
  around(world, 1.75, 0.35, 0.5, 0, 0.95, 'armchair');
  around(world, 2.5, 1.05, 0.17, 0, 1.6, 'lamp');
  around(world, 1.2, -0.45, 0.3, 0, 0.56, 'side table');
  around(world, -2.5, 1.9, 0.3, 0, 1.2, 'plant');
  world.box([R.x1 - 0.1, 0, -1.0], [R.x1, 0.65, 0.6], { ...WALL, name: 'radiator' });
  return world;
}

export function galleryWorld(plan) {
  const world = new World();
  const G = plan.geometry;
  const hw = G.halfWidth, L = G.length;
  world.box([-hw - 2, -0.4, -2], [hw + 2, 0, L + 2], { name: 'floor' });
  world.box([hw, 0, -2], [hw + 2, 20, L + 2], { ...WALL, name: 'long wall' });
  world.box([-hw - 2, 0, -2], [-hw, 20, L + 2], { ...WALL, name: 'long wall' });
  world.box([-hw - 2, 0, -2], [hw + 2, 20, 0], { ...WALL, name: 'entrance wall' });
  world.box([-hw - 2, 0, L], [hw + 2, 20, L + 2], { ...WALL, name: 'far wall' });
  for (const pb of plan.bays) addBay(world, pb);
  for (const t of plan.tables) {
    const r = tableRect({ cx: 0, cz: t.z, length: t.length });
    world.box([r[0], 0, r[1]], [r[2], 0.86, r[3]], { ...WALL, name: 'table' });
  }
  // The armchairs by the far window, the side table between them, and the floor lamp.
  const lz = plan.lounge.z;
  for (const s of [1, -1]) around(world, s * 1.15, lz, 0.5, 0, 0.95, 'armchair');
  around(world, 0, lz + 0.45, 0.3, 0, 0.56, 'side table');
  around(world, 1.55, lz + 0.72, 0.17, 0, 1.6, 'lamp');
  for (const [x, z] of [[hw - 0.5, 0.55], [-hw + 0.5, 0.55], [hw - 0.55, L - 0.6], [-hw + 0.55, L - 0.6]]) around(world, x, z, 0.32, 0, 1.6, 'plant');
  return world;
}

export const RAIL_HEIGHT = 1.04;

export function hallWorld(plan) {
  const world = new World();
  const H = plan.geometry;
  const N = H.nave, F = H.front, BK = H.back, T = H.wall;
  const RW = H.roomWidth, FH = H.storey, floors = H.floors, perSide = H.perSide;
  const Z0 = H.z0, Z1 = H.z1, zWall = H.zWall;

  world.box([-BK - 2, -0.4, Z0 - 1], [BK + 2, 0, Z1 + 1], { name: 'floor' });
  world.box([-BK - 2, 0, Z0 - 1], [BK + 2, 40, Z0], { ...WALL, name: 'entrance wall' });
  world.box([-BK - 2, 0, Z1], [BK + 2, 40, Z1 + 1], { ...WALL, name: 'end wall' });

  for (const s of [-1, 1]) {
    const sx = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    // The hall wall is solid from the floor to the roof, except at the openings of the rooms.
    const [hx0, hx1] = sx(N, F);
    for (const [za, zb] of [[Z0, zWall(0) + T], [zWall(perSide), Z1]]) world.box([hx0, 0, za], [hx1, 40, zb], { ...WALL, name: 'hall wall' });
    for (let i = 0; i < perSide; i++) {
      const zc = zWall(i) + T + RW / 2;
      const pz0 = i === 0 ? zWall(0) + T : zWall(i) + T + RW / 2 - H.pitch + H.opening / 2;
      world.box([hx0, 0, pz0], [hx1, 40, zc - H.opening / 2], { ...WALL, name: 'pier' });
      if (i === perSide - 1) world.box([hx0, 0, zc + H.opening / 2], [hx1, 40, zWall(perSide)], { ...WALL, name: 'pier' });
    }
    // The back walls and the partitions of the rooms, through all floors.
    world.box(s > 0 ? [BK, 0, Z0] : [-BK - 2, 0, Z0], s > 0 ? [BK + 2, 40, Z1] : [-BK, 40, Z1], { ...WALL, name: 'back wall' });
    for (let i = 0; i <= perSide; i++) {
      const [px0, px1] = sx(F, BK + T);
      world.box([px0, 0, zWall(i)], [px1, 40, zWall(i) + T], { ...WALL, name: 'partition' });
    }
    // The floor of the upper rooms and of the gallery in front of them.
    for (let f = 1; f < floors; f++) {
      const y = f * FH;
      world.box(s > 0 ? [H.voidHalf, y - 0.45, Z0] : [-BK - T, y - 0.45, Z0], s > 0 ? [BK + T, y, Z1] : [-H.voidHalf, y, Z1], { name: 'upper floor' });
    }
  }

  // The galleries, the bridges, and the stair (more than one floor).
  const railing = (x0, z0, x1, z1, y) => {
    if (Math.hypot(x1 - x0, z1 - z0) < 0.05) return;
    const alongX = Math.abs(x1 - x0) > Math.abs(z1 - z0);
    const a = alongX ? [Math.min(x0, x1), Math.max(x0, x1)] : [Math.min(z0, z1), Math.max(z0, z1)];
    const c = alongX ? z0 : x0;
    const [mn, mx] = alongX ? [[a[0], y, c - 0.05], [a[1], y + RAIL_HEIGHT, c + 0.05]] : [[c - 0.05, y, a[0]], [c + 0.05, y + RAIL_HEIGHT, a[1]]];
    world.box(mn, mx, { ...SHELF, name: 'railing' });
  };
  if (floors > 1) {
    const vh = H.voidHalf, sh = H.stairHalf, sp = H.spine, zs = H.zs, ze = H.ze, zb = H.zBridge;
    for (let f = 1; f < floors; f++) {
      const y = f * FH;
      for (const s of [-1, 1]) {
        railing(s * vh, Z0 + 0.02, s * vh, zb, y);
        railing(s * vh, zs, s * vh, Z1 - 0.02, y);
      }
      world.box([-vh, y - 0.45, zb], [vh, y, zs], { name: 'bridge' });
      railing(-vh + 0.05, zb, vh - 0.05, zb, y);
      // The far side of the bridge: open only where a flight starts or ends.
      railing(-vh + 0.05, zs, f < floors - 1 ? -sh - 0.15 : -sp, zs, y);
      railing(sh + 0.15, zs, vh - 0.05, zs, y);
    }
    // Ramps under the visible steps: flight A climbs toward the end wall on the right (x < 0) to
    // the landing; flight B climbs back on the left to the bridge. Each ramp starts at the floor
    // that it leaves and ends at the floor that it reaches, so that the feet have no step at either
    // end; the eye smooths the change of slope (src/player.js).
    for (let k = 0; k < floors - 1; k++) {
      const yk = k * FH, tl = yk + FH / 2;
      world.ramp([-sh, k === 0 ? 0 : yk - 0.45, zs], [-sp, tl, ze], 'z', 1, yk, tl, { name: 'flight A' });
      world.ramp([sp, k === 0 ? 0 : tl - 0.45, zs], [sh, yk + FH, ze], 'z', -1, tl, yk + FH, { name: 'flight B' });
      world.box([-sh, k === 0 ? 0 : tl - 0.45, ze], [sh, tl, Z1], { name: 'landing' });
    }
    world.box([-sh - 0.15, 0, zs], [-sh, 40, Z1], { ...SHELF, name: 'parapet' });
    world.box([sh, 0, zs], [sh + 0.15, 40, Z1], { ...SHELF, name: 'parapet' });
    world.box([-sp, 0, zs], [sp, 40, ze], { ...SHELF, name: 'spine' });
    // Two tall plants by the foot of the stair.
    for (const s of [-1, 1]) around(world, s * (N - 0.6), zs - 2.4, 0.35, 0, 1.8, 'plant');
  }

  for (const pb of plan.bays) addBay(world, pb);

  const table = (cx, cz, length, alongX, y = 0) => {
    const r = tableRect({ cx, cz, length, alongX });
    world.box([r[0], y, r[1]], [r[2], y + 0.76, r[3]], { ...WALL, name: 'table' });
  };
  // The long tables down the middle of the ground floor, and by the entrance a plant and a vase.
  for (let i = 1; i < perSide - 1; i++) table(0, zWall(i) + T + RW / 2, 3.6, false);
  world.box([3.25, 0, 0.65], [3.95, 1.3, 1.35], { ...WALL, name: 'plant' });
  around(world, 2.2, 0.6, 0.15, 0, 0.5, 'vase');
  // The oak benches along the hall walls, between the openings.
  for (const s of [-1, 1]) {
    for (let i = 1; i < perSide; i++) {
      const zp = zWall(i) + T / 2;
      around(world, s * (N - 0.25), zp, 0.24, 0, 0.46, 'bench', 1.02);
    }
  }
  // In each book room a reading table and plants; in each reading room armchairs, lamps, plants,
  // and a side table.
  for (const room of plan.rooms) {
    const s = room.side, zc = room.z, y = room.y;
    const dx = (d) => s * (F + d);
    if (room.bays.length) {
      table(dx(3.0), zc, 2.4, true, y);
      for (const dz of [-1, 1]) around(world, s * (BK - 0.55), zc + dz * (RW / 2 - 0.55), 0.32, y, 1.8, 'plant');
    } else {
      for (const dz of [-1, 1]) {
        around(world, dx(3.6), zc + dz * 1.0, 0.45, y, 0.95, 'armchair');
        around(world, dx(4.4), zc + dz * 1.75, 0.2, y, 1.6, 'lamp');
        around(world, dx(0.6), zc + dz * (RW / 2 - 0.6), 0.32, y, 1.8, 'plant');
      }
      around(world, dx(3.6), zc, 0.3, y, 0.6, 'side table');
    }
  }
  return world;
}

// A start for each floor of the hall: the spawn on the ground floor; on an upper floor, the
// gallery of the left side by the entrance, looking along the hall.
export function floorStart(plan, floor) {
  if (!floor) return { ...SPAWN.hall };
  const H = plan.geometry;
  return { x: (H.voidHalf + H.nave) / 2, y: floor * H.storey, z: H.zWall(0) + 1.0, yaw: Math.PI, pitch: 0 };
}

// Places the plan bays of the nook and the home library where the scenes build them, for a scene
// without its real bays (Node). The bays of the gallery and the hall have their places in the plan.
export function placeRoomBays(name, plan) {
  const set = (pb, origin) => Object.assign(pb, { origin, right: [1, 0, 0], normal: [0, 0, 1] });
  if (name === 'nook') set(plan.bays[0], [-1.3, 0, NOOK_ROOM.z0 + BAY.depth + 0.02]);
  if (name === 'home') {
    const x0 = -(6 * BAY.width) / 2, front = HOME_ROOM.z0 + BAY.depth;
    plan.bays.forEach((pb, k) => set(pb, [x0 + k * BAY.width, 0, front]));
    plan.tierBays.forEach((pb, k) => set(pb, [x0 + k * BAY.width, HOME_TIER.base, front]));
  }
  return plan;
}
