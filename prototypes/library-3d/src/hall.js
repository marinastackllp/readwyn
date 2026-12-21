// The grand hall: a wide and tall central hall, and large book rooms on both sides. A room is
// about 7 × 6 m, with space to walk around and a reading table in the middle. Its walls hold up to
// 8 bays (2 on each side wall, 4 on the back wall under a high window). A room has bays only where
// books stand: the sections run on from room to room, so every bay holds books. Wall space without
// books holds windows and prints. Rooms that the books do not need are reading rooms.
//
// A library that needs more than 30 rooms gets more floors (src/plan.js). Each floor has the same
// plan. The upper floors open onto the hall through galleries along both sides, so that the middle
// of the hall is a void up to the ceiling. A wide stair at the far end connects the floors: two
// flights side by side, with a landing at the end wall and a bridge across the void at each floor.

import * as THREE from 'three';
import { BoxBuilder, mergeByMaterial, addPortal } from './geometry.js';
import { BAY, realBay, bindPlan } from './bay.js';
import { hallWorld, SPAWN, RAIL_HEIGHT } from './solids.js';
import { BookSet } from './books.js';
import { planHall, FLOOR_NAMES } from './plan.js';
import { PropPicker, hasModels } from './props.js';
import { vase, armchair, sideTable, rug, plant, framedPrint, floorLamp, addReadingTable, addTableLamps, addPendants, addBalusters, addLamp, addGlow } from './furniture.js';
import { downlight } from './details.js';
import { PlateBatch, directoryDrawer } from './plates.js';
import { skyTexture } from './textures.js';
import { hallPaths } from './views.js';
import { bakeFloorAO, applyFloorAO } from './bake.js';

export { HALL } from './plan.js';

export function buildHall({ books, mats, renderer }) {
  const plan = planHall(books);
  const H = plan.geometry;
  const group = new THREE.Group();
  const world = hallWorld(plan);
  const N = H.nave, F = H.front, BK = H.back, T = H.wall, W = BAY.width;
  const RW = H.roomWidth, RH = H.roomHeight, FH = H.storey, floors = H.floors, perSide = H.perSide;
  const Z0 = H.z0, Z1 = H.z1;
  const rooms = plan.rooms;
  const zWall = H.zWall;

  for (const pb of plan.bays) realBay(pb);
  bindPlan(plan.placements);
  for (const room of rooms) room.bays = room.bays.map((b) => b.real);
  const stocked = plan.stocked;

  const bookSet = new BookSet(plan.placements, { renderer });
  group.add(bookSet.group);

  // --- Architecture ---
  const plasterB = new BoxBuilder({ texMetres: 2 });
  const woodB = new BoxBuilder({ texMetres: 1 });
  // One floor mesh for each floor, so that each gets its own baked occlusion.
  const floorBs = Array.from({ length: floors }, () => new BoxBuilder({ texMetres: mats.floorMetres }));
  // Boxes are subdivided only along the axes where their baked occlusion changes: a long box with
  // many subdivisions becomes many tiny triangles at a distance, and tiny triangles cost GPU time.
  // The wood of the rooms goes into a mesh for each pair of rooms along a side, so that rooms behind
  // the camera are culled. Each pair also gets a coarse mesh for distances beyond 16 m: the thin
  // boards of the bays become tiny triangles at a distance, and they cost more GPU time than all
  // the books together.
  const chunkOf = (room) => `${room.floor}:${room.side}:${Math.floor(room.i / 2)}`;
  const chunks = new Map();
  const chunk = (room) => {
    const key = chunkOf(room);
    if (!chunks.has(key)) chunks.set(key, { fine: new BoxBuilder({ texMetres: 1 }), coarse: new BoxBuilder({ texMetres: 1 }) });
    return chunks.get(key);
  };
  // A builder that adds each box to both meshes of the pair of rooms.
  const roomWood = (room) => {
    const c = chunk(room);
    return { addBox: (...a) => { c.fine.addBox(...a); c.coarse.addBox(...a); } };
  };

  // Plaster occlusion: darker inside the rooms and near each floor.
  const plasterAO = (p) => {
    const f = Math.max(0, Math.min(floors - 1, Math.floor((p.y + 0.01) / FH)));
    const y = p.y - f * FH;
    let ao = 1 - 0.16 * Math.exp(-Math.max(0, y) / 0.25);
    if (Math.abs(p.x) > N + 0.01 && y < RH + 0.01) ao *= 0.9;
    return ao;
  };

  floorBs[0].addBox([-BK - T, -0.1, Z0], [BK + T, 0, Z1], { grain: 'z' });

  const OH = H.openingHeight;
  for (const s of [-1, 1]) {
    const sx = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const [hx0, hx1] = sx(N, F);
    for (let f = 0; f < floors; f++) {
      const yA = f * FH, yB = f === floors - 1 ? H.winY0 : (f + 1) * FH;
      // The hall wall: solid at the entrance and the end; along the rooms, piers between the openings.
      for (const [za, zb] of [[Z0, zWall(0) + T], [zWall(perSide), Z1]]) {
        plasterB.addBox([hx0, yA, za], [hx1, yB, zb], { ao: plasterAO, seg: [1, 6, 1] });
      }
      for (let i = 0; i < perSide; i++) {
        const zc = zWall(i) + T + RW / 2;
        const o0 = zc - H.opening / 2, o1 = zc + H.opening / 2;
        const pz0 = i === 0 ? zWall(0) + T : zWall(i) + T + RW / 2 - H.pitch + H.opening / 2;
        plasterB.addBox([hx0, yA, pz0], [hx1, yB, o0], { ao: plasterAO, seg: [1, 6, 1] });
        if (i === perSide - 1) plasterB.addBox([hx0, yA, o1], [hx1, yB, zWall(perSide)], { ao: plasterAO, seg: [1, 6, 1] });
        // The lintel over the opening, and an oak frame inside the opening.
        plasterB.addBox([hx0, yA + OH, o0], [hx1, f === floors - 1 ? yB : yB - 0.02, o1], { ao: plasterAO, seg: [1, 2, 1] });
        // The threshold of the room of the floor above.
        if (f < floors - 1) floorBs[f + 1].addBox([hx0, yB - 0.02, o0], [hx1, yB, o1], { grain: 'x' });
        const [fx0, fx1] = sx(N - 0.04, F + 0.04);
        woodB.addBox([fx0, yA, o0], [fx1, yA + OH, o0 + 0.08], { grain: 'y' });
        woodB.addBox([fx0, yA, o1 - 0.08], [fx1, yA + OH, o1], { grain: 'y' });
        woodB.addBox([fx0, yA + OH - 0.08, o0 + 0.08], [fx1, yA + OH, o1 - 0.08], { grain: 'z' });
      }
    }

    // The clerestory over the top floor: a window over each room, between plaster piers.
    const winY0 = H.winY0, winY1 = H.winY1;
    plasterB.addBox([hx0, winY1, Z0], [hx1, H.height, Z1]);
    let z = Z0;
    for (let i = 0; i < perSide; i++) {
      const zc = zWall(i) + T + RW / 2;
      plasterB.addBox([hx0, winY0, z], [hx1, winY1, zc - 2.0]);
      addPortal([s * F, winY0, zc - 2.0], [0, 0, 4.0], [0, winY1 - winY0, 0], [s, 0, 0]);
      const mx = s * (N + 0.12);
      for (const dz of [-0.67, 0.67]) woodB.addBox([mx - 0.03, winY0, zc + dz - 0.03], [mx + 0.03, winY1, zc + dz + 0.03], { grain: 'y' });
      woodB.addBox([mx - 0.03, (winY0 + winY1) / 2 - 0.03, zc - 2.0], [mx + 0.03, (winY0 + winY1) / 2 + 0.03, zc + 2.0], { grain: 'z' });
      woodB.addBox([hx0, winY0 - 0.04, zc - 2.0], [hx1, winY0, zc + 2.0], { grain: 'z' });
      z = zc + 2.0;
    }
    plasterB.addBox([hx0, winY0, z], [hx1, winY1, Z1]);

    // The rooms of each floor: partitions, back walls with a high window, ceilings and floors.
    for (let f = 0; f < floors; f++) {
      const yA = f * FH;
      const top = f === floors - 1 ? yA + RH + 0.3 : yA + FH;
      for (let i = 0; i <= perSide; i++) {
        const [px0, px1] = sx(F, BK + T);
        plasterB.addBox([px0, yA, zWall(i)], [px1, top, zWall(i) + T], { ao: plasterAO, seg: [1, 4, 1] });
      }
      const [bx0, bx1] = sx(BK, BK + T);
      for (let i = 0; i < perSide; i++) {
        const zc = zWall(i) + T + RW / 2;
        const room = rooms.find((r) => r.side === s && r.i === i && r.floor === f);
        const w0 = zc - 2.0, w1 = zc + 2.0, wy0 = yA + 2.55, wy1 = yA + 3.85;
        addPortal([s * (BK + T), wy0, w0], [0, 0, w1 - w0], [0, wy1 - wy0, 0], [s, 0, 0]);
        plasterB.addBox([bx0, yA, zWall(i) + T], [bx1, top, w0], { ao: plasterAO, seg: [1, 4, 1] });
        plasterB.addBox([bx0, yA, w1], [bx1, top, zWall(i + 1)], { ao: plasterAO, seg: [1, 4, 1] });
        plasterB.addBox([bx0, yA, w0], [bx1, wy0, w1], { ao: plasterAO, seg: [1, 3, 1] });
        plasterB.addBox([bx0, wy1, w0], [bx1, top, w1]);
        const wb = roomWood(room);
        const bmx = s * (BK + 0.12);
        for (let m = 1; m < 4; m++) wb.addBox([bmx - 0.025, wy0, w0 + m - 0.025], [bmx + 0.025, wy1, w0 + m + 0.025], { grain: 'y' });
        const [qx0, qx1] = sx(BK - 0.08, BK + 0.02);
        wb.addBox([qx0, wy0 - 0.035, w0 - 0.05], [qx1, wy0, w1 + 0.05], { grain: 'z' });
        // The ceiling of the room: a roof on the top floor, else the floor of the room above.
        const [cx0, cx1] = sx(F, BK + T);
        if (f === floors - 1) plasterB.addBox([cx0, yA + RH, zWall(i) + T], [cx1, yA + RH + 0.3, zWall(i + 1)], { ao: () => 0.86 });
        else {
          plasterB.addBox([cx0, yA + RH, zWall(i) + T], [cx1, yA + FH - 0.02, zWall(i + 1)], { ao: () => 0.86 });
          const [rx0, rx1] = sx(F, BK);
          floorBs[f + 1].addBox([rx0, yA + FH - 0.02, zWall(i) + T], [rx1, yA + FH, zWall(i + 1)], { grain: 'z' });
        }
        // A skirting of oak along the partitions.
        const [kx0, kx1] = sx(F, BK);
        wb.addBox([kx0, yA, zWall(i) + T], [kx1, yA + 0.09, zWall(i) + T + 0.015], { grain: 'x' });
        wb.addBox([kx0, yA, zWall(i + 1) - 0.015], [kx1, yA + 0.09, zWall(i + 1)], { grain: 'x' });
      }
    }
    // The solid blocks behind the hall wall at the entrance and at the end.
    const roofTop = (floors - 1) * FH + RH + 0.3;
    for (const [za, zb] of [[Z0, zWall(0)], [zWall(perSide) + T, Z1]]) {
      const [rx0, rx1] = sx(F, BK + T);
      plasterB.addBox([rx0, 0, za], [rx1, roofTop, zb]);
    }
  }

  // --- The galleries, the bridges, and the stair (more than one floor) ---
  const railFeet = [];
  const railH = RAIL_HEIGHT;
  // A railing from (x0, z0) to (x1, z1) at floor height y: an oak handrail and a bottom rail on
  // brass balusters. Its solid for walking is in src/solids.js.
  const railing = (x0, z0, x1, z1, y) => {
    const len = Math.hypot(x1 - x0, z1 - z0);
    if (len < 0.05) return;
    const alongX = Math.abs(x1 - x0) > Math.abs(z1 - z0);
    const a = alongX ? [Math.min(x0, x1), Math.max(x0, x1)] : [Math.min(z0, z1), Math.max(z0, z1)];
    const c = alongX ? z0 : x0;
    const box = (y0, y1, half) => (alongX ? [[a[0], y0, c - half], [a[1], y1, c + half]] : [[c - half, y0, a[0]], [c + half, y1, a[1]]]);
    woodB.addBox(...box(y + railH - 0.05, y + railH, 0.035), { grain: alongX ? 'x' : 'z' });
    woodB.addBox(...box(y + 0.06, y + 0.1, 0.02), { grain: alongX ? 'x' : 'z' });
    const n = Math.max(1, Math.round(len / 0.13));
    for (let k = 0; k <= n; k++) {
      const t = a[0] + ((a[1] - a[0]) * k) / n;
      railFeet.push(alongX ? [t, y + 0.1, c] : [c, y + 0.1, t]);
    }
  };
  if (floors > 1) {
    const vh = H.voidHalf, sh = H.stairHalf, sp = H.spine, zs = H.zs, ze = H.ze, zb = H.zBridge;
    for (let f = 1; f < floors; f++) {
      const y = f * FH;
      // The gallery walkways, and the bridge across the void.
      for (const s of [-1, 1]) {
        const [gx0, gx1] = s > 0 ? [vh, N] : [-N, -vh];
        plasterB.addBox([gx0, y - 0.45, Z0], [gx1, y - 0.02, Z1], { ao: (p) => (p.y < y - 0.44 ? 0.92 : 1) });
        floorBs[f].addBox([gx0, y - 0.02, Z0], [gx1, y, Z1], { grain: 'z' });
        railing(s * vh, Z0 + 0.02, s * vh, zb, y);
        railing(s * vh, zs, s * vh, Z1 - 0.02, y);
      }
      // An oak fascia on the edge of each gallery, and oak joists under it at each partition.
      for (const s of [-1, 1]) {
        for (const [za, zb2] of [[Z0, zb], [zs, Z1]]) woodB.addBox(s > 0 ? [vh - 0.035, y - 0.5, za] : [-vh, y - 0.5, za], s > 0 ? [vh, y + 0.04, zb2] : [-vh + 0.035, y + 0.04, zb2], { grain: 'z' });
        for (let i = 0; i <= perSide; i++) {
          const zp = zWall(i) + T / 2;
          woodB.addBox(s > 0 ? [vh, y - 0.72, zp - 0.09] : [-N, y - 0.72, zp - 0.09], s > 0 ? [N, y - 0.45, zp + 0.09] : [-vh, y - 0.45, zp + 0.09], { grain: 'x' });
        }
      }
      woodB.addBox([-vh, y - 0.5, zb - 0.035], [vh, y + 0.04, zb], { grain: 'x' });
      if (f === floors - 1) woodB.addBox([-vh, y - 0.5, zs], [-sp, y + 0.04, zs + 0.035], { grain: 'x' });
      plasterB.addBox([-vh, y - 0.45, zb], [vh, y - 0.02, zs]);
      floorBs[f].addBox([-vh, y - 0.02, zb], [vh, y, zs], { grain: 'x' });
      railing(-vh + 0.05, zb, vh - 0.05, zb, y);
      // The far side of the bridge: open only where a flight starts or ends.
      const upHere = f < floors - 1;
      railing(-vh + 0.05, zs, upHere ? -sh - 0.15 : -sp, zs, y);
      railing(sh + 0.15, zs, vh - 0.05, zs, y);
    }
    // The flights, the landing, the parapets, and the spine between the flights, for each storey.
    const rise = H.rise, g = H.going;
    const parapet = (xa, xb, za, zb2, bottom, topA, topB) => {
      // A plaster parapet from za to zb2 whose top slopes from topA to topB, with an oak cap.
      plasterB.addHexa([[xa, bottom, za], [xb, bottom, za], [xb, bottom, zb2], [xa, bottom, zb2], [xa, topA, za], [xb, topA, za], [xb, topB, zb2], [xa, topB, zb2]], { ao: plasterAO });
      woodB.addHexa([[xa - 0.015, topA, za], [xb + 0.015, topA, za], [xb + 0.015, topB, zb2], [xa - 0.015, topB, zb2], [xa - 0.015, topA + 0.045, za], [xb + 0.015, topA + 0.045, za], [xb + 0.015, topB + 0.045, zb2], [xa - 0.015, topB + 0.045, zb2]]);
    };
    for (let k = 0; k < floors - 1; k++) {
      const yk = k * FH;
      const base = (top) => (k === 0 ? 0 : top - 0.42);
      for (let i = 0; i < H.steps; i++) {
        // Flight A climbs toward the end wall on the right (x < 0); flight B climbs back on the left.
        const ta = yk + (i + 1) * rise;
        const za0 = zs + i * g, za1 = za0 + g;
        plasterB.addBox([-sh, base(ta), za0], [-sp, ta - 0.03, za1], { ao: plasterAO, seg: [2, 1, 1] });
        woodB.addBox([-sh + 0.004, ta - 0.03, za0 - (i ? 0.025 : 0)], [-sp - 0.004, ta, za1], { grain: 'x' });
        const tb = yk + FH / 2 + (i + 1) * rise;
        const zb1 = ze - i * g, zb0 = zb1 - g;
        plasterB.addBox([sp, base(tb), zb0], [sh, tb - 0.03, zb1], { ao: plasterAO, seg: [2, 1, 1] });
        woodB.addBox([sp + 0.004, tb - 0.03, zb0], [sh - 0.004, tb, zb1 + 0.025], { grain: 'x' });
      }
      const tl = yk + FH / 2;
      plasterB.addBox([-sh, base(tl), ze], [sh, tl - 0.03, Z1], { ao: plasterAO, seg: [4, 1, 2] });
      woodB.addBox([-sh + 0.004, tl - 0.03, ze], [sh - 0.004, tl, Z1], { grain: 'x' });
      const pb = k === 0 ? 0 : yk - 0.42;
      parapet(-sh - 0.15, -sh, zs, ze, pb, yk + 1.0, tl + 1.0);
      parapet(-sh - 0.15, -sh, ze, Z1, k === 0 ? 0 : tl - 0.42, tl + 1.0, tl + 1.0);
      parapet(sh, sh + 0.15, zs, ze, k === 0 ? 0 : tl - 0.42, yk + FH + 1.0, tl + 1.0);
      parapet(sh, sh + 0.15, ze, Z1, k === 0 ? 0 : tl - 0.42, tl + 1.0, tl + 1.0);
      parapet(-sp, sp, zs, ze, pb, yk + FH + 1.0, tl + 1.0);
    }
  }
  addBalusters(group, mats, railFeet, railH - 0.15);

  // The sky behind the back windows of the rooms and behind the clerestory.
  const skyMat = new THREE.MeshBasicMaterial({ map: skyTexture(), color: new THREE.Color(1.7, 1.7, 1.7), side: THREE.DoubleSide });
  for (const s of [-1, 1]) {
    const tall = floors * FH + 1.5;
    const back = new THREE.Mesh(new THREE.PlaneGeometry(Z1 - Z0 + 8, tall), skyMat);
    back.rotation.y = s > 0 ? -Math.PI / 2 : Math.PI / 2;
    back.position.set(s * (BK + T + 1.6), tall / 2, (Z0 + Z1) / 2);
    group.add(back);
    const high = new THREE.Mesh(new THREE.PlaneGeometry(Z1 - Z0 + 8, 6), skyMat);
    high.rotation.y = s > 0 ? -Math.PI / 2 : Math.PI / 2;
    high.position.set(s * (F + 2.5), (H.winY0 + H.winY1) / 2 + 0.8, (Z0 + Z1) / 2);
    group.add(high);
  }

  // The entrance wall, with a tall oak door, and the end wall, with a tall window.
  plasterB.addBox([-BK - T, 0, Z0 - 0.3], [BK + T, H.height, Z0], { ao: plasterAO, seg: [16, 14, 1] });
  woodB.addBox([-0.9, 0, Z0], [0.9, 2.8, Z0 + 0.04], { grain: 'y', ao: () => 0.85 });
  const ew = floors > 1 ? { x0: -2.0, x1: 2.0, y0: 3.6, y1: H.height - 1.4 } : { x0: -2.0, x1: 2.0, y0: 3.6, y1: 9.6 };
  plasterB.addBox([-N, 0, Z1], [N, ew.y0, Z1 + 0.3], { ao: plasterAO, seg: [1, 6, 1] });
  plasterB.addBox([-N, ew.y1, Z1], [N, H.height, Z1 + 0.3]);
  plasterB.addBox([-N, ew.y0, Z1], [ew.x0, ew.y1, Z1 + 0.3]);
  plasterB.addBox([ew.x1, ew.y0, Z1], [N, ew.y1, Z1 + 0.3]);
  addPortal([ew.x0, ew.y0, Z1 + 0.3], [ew.x1 - ew.x0, 0, 0], [0, ew.y1 - ew.y0, 0], [0, 0, 1]);
  for (const x of [-0.67, 0.67]) woodB.addBox([x - 0.03, ew.y0, Z1 + 0.1], [x + 0.03, ew.y1, Z1 + 0.15], { grain: 'y' });
  for (let y = ew.y0 + 2.0; y < ew.y1 - 0.5; y += 2.0) woodB.addBox([ew.x0, y - 0.03, Z1 + 0.1], [ew.x1, y + 0.03, Z1 + 0.15], { grain: 'x' });
  const endSky = new THREE.Mesh(new THREE.PlaneGeometry(10, ew.y1 - ew.y0 + 3), skyMat);
  endSky.rotation.y = Math.PI;
  endSky.position.set(0, (ew.y0 + ew.y1) / 2, Z1 + 2);
  group.add(endSky);

  // The ceiling of the hall, with oak beams across it at each partition.
  plasterB.addBox([-F, H.height, Z0 - 0.3], [F, H.height + 0.2, Z1 + 0.3]);
  for (let i = 0; i <= perSide; i++) {
    const zp = zWall(i) + T / 2;
    woodB.addBox([-N, H.height - 0.45, zp - 0.12], [N, H.height, zp + 0.12], { grain: 'x' });
  }

  // The bays.
  for (const room of stocked) {
    for (const bay of room.bays) {
      bay.build(chunk(room).fine, { tint: plan.bayTint(bay) });
      bay.build(chunk(room).coarse, { tint: plan.bayTint(bay), detail: false });
    }
  }

  // --- Furniture ---
  const lamps = []; // table lamps: [x, y, z]
  const pendants = []; // pendants under a room ceiling: [x, z, ceilingY, shadeY]
  // The galleries of a hall with more than one floor: recessed lights under each gallery above,
  // and pendants from the ceiling over the top gallery, every 8 m. At dusk they light the walks.
  if (floors > 1) {
    const xm = (H.voidHalf + N) / 2;
    const lens = new THREE.MeshBasicMaterial({ color: new THREE.Color(2.4, 2.2, 1.9) });
    addGlow(lens, lens.color, new THREE.Color(0.85, 0.85, 0.83));
    for (let f = 0; f < floors; f++) {
      for (const s of [-1, 1]) {
        for (let z = Z0 + 4; z < Z1 - 3; z += 8) {
          if (f < floors - 1) {
            const ceil = (f + 1) * FH - 0.45;
            group.add(downlight(mats.paintPlain, lens, { x: s * xm, y: ceil, z }));
            addLamp({ p: [s * xm, ceil - 0.03, z], r: 0.035, c: [2.4, 2.0, 1.4], down: true });
          } else {
            pendants.push([s * xm, z, H.height, f * FH + 2.6]);
          }
        }
      }
    }
  }
  const props = new THREE.Group();
  const picker = new PropPicker(books.length + 3);
  const M = hasModels();
  // A plant of the hall: light models only (there are many).
  const hallPlant = (x, y, z, h, seed, lean) => {
    if (M) {
      const name = picker.next('hall-plant', ['monstera', 'aloe', 'pachiraA', 'pachiraB', 'pachiraC', 'pachiraD']);
      picker.queues['plant-floor'] = [name];
      return picker.plant(new THREE.Vector3(x, y, z), name === 'aloe' || name === 'pachiraB' ? h * 0.7 : h);
    }
    const pl = plant(mats, h * 5, seed, { lean });
    pl.position.set(x, y, z);
    return pl;
  };
  let tableSeed = 1;
  const table = (cx, cz, length, alongX, builder, y = 0) => {
    const res = addReadingTable(builder, { cx, cz, length, alongX, y, props: M ? props : null, mats, picker, seed: tableSeed++ });
    lamps.push(...res.lamps);
  };
  // In the hall: long tables down the middle of the ground floor.
  for (let i = 1; i < perSide - 1; i++) table(0, zWall(i) + T + RW / 2, 3.6, false, woodB);
  // By the entrance: a large vase, and a plant on the side opposite the directory.
  if (M) props.add(picker.vessel(new THREE.Vector3(2.2, 0, 0.6), 0.5));
  else {
    const v0 = vase(mats, 0.5, mats.ceramic);
    v0.position.set(2.2, 0, 0.6);
    props.add(v0);
  }
  props.add(hallPlant(3.6, 0, 1.0, 1.25, 7, false));

  // Along the hall walls, between the openings: an oak bench under a large print on the ground
  // floor, and a print on the galleries.
  const prints = [];
  const addPrint = (x, y, z, rotY, w, h) => prints.push({ x, y, z, rotY, w, h });
  for (const s of [-1, 1]) {
    for (let i = 1; i < perSide; i++) {
      const zp = zWall(i) + T / 2;
      const bx = s * (N - 0.25);
      woodB.addBox([bx - 0.22, 0.42, zp - 1.0], [bx + 0.22, 0.46, zp + 1.0], { grain: 'z' });
      for (const dz of [-0.85, 0.85]) woodB.addBox([bx - 0.18, 0, zp + dz - 0.03], [bx + 0.18, 0.42, zp + dz + 0.03], { grain: 'y' });
      for (let f = 0; f < floors; f++) addPrint(s * (N - 0.012), f * FH + 1.75, zp, s > 0 ? -Math.PI / 2 : Math.PI / 2, 1.1, 1.4);
    }
  }

  // In each book room: a reading table under a pendant, on a rug, prints on the walls, and plants
  // in the back corners. In each reading room: armchairs, lamps, and more prints.
  for (const room of rooms) {
    const s = room.side, zc = room.z, y = room.y;
    const wb = roomWood(room);
    const dx = (d) => s * (F + d); // the x at a depth d into the room
    const faceIn = s > 0 ? -Math.PI / 2 : Math.PI / 2; // a print on the back wall faces the mouth
    const top = y + RH;
    group.add(rug(mats, room.bays.length ? 3.0 : 3.4, room.bays.length ? 2.2 : 2.8, { x: dx(3.0), y, z: zc, rotY: room.bays.length ? Math.PI / 2 : 0 }));
    if (room.bays.length) {
      table(dx(3.0), zc, 2.4, true, wb, y);
      pendants.push([dx(2.4), zc, top, y + 2.45], [dx(3.6), zc, top, y + 2.45]);
      for (const dz of [-1, 1]) addPrint(dx(1.0), y + 1.55, zc + dz * (RW / 2 - 0.012), dz < 0 ? 0 : Math.PI, 0.7, 0.9);
      for (const dz of [-1, 1]) {
        if (!room.bays.some((b) => b.info.role === 'back')) addPrint(s * (BK - 0.012), y + 1.5, zc + dz * 1.2, faceIn, 0.8, 1.0);
        props.add(hallPlant(s * (BK - 0.55), y, zc + dz * (RW / 2 - 0.55), 1.4, room.index * 3 + (dz > 0 ? 1 : 2), floors > 1));
      }
      for (const k of [0, 6]) {
        if (room.bays.some((b) => b.info.slot === k)) continue;
        const dz = k === 0 ? -1 : 1;
        addPrint(dx(H.bayGap + W), y + 1.5, zc + dz * s * (RW / 2 - 0.012), dz * s < 0 ? 0 : Math.PI, 0.9, 1.15);
      }
    } else {
      for (const dz of [-1, 1]) {
        if (M) props.add(picker.armchair(new THREE.Vector3(dx(3.6), y, zc + dz * 1.0), dz < 0 ? 0 : Math.PI));
        else {
          const c = armchair(mats);
          c.group.position.set(dx(3.6), y, zc + dz * 1.0);
          c.group.rotation.y = dz < 0 ? 0 : Math.PI;
          props.add(c.group);
        }
        const lamp = floorLamp(mats, { light: false, glow: 1.5 });
        lamp.group.position.set(dx(4.4), y, zc + dz * 1.75);
        lamp.group.rotation.y = dz < 0 ? Math.PI / 2 : -Math.PI / 2;
        props.add(lamp.group);
        addPrint(dx(3.0), y + 1.55, zc + dz * (RW / 2 - 0.012), dz < 0 ? 0 : Math.PI, 1.0, 1.3);
        addPrint(s * (BK - 0.012), y + 1.4, zc + dz * 1.6, faceIn, 0.7, 0.9);
        props.add(hallPlant(dx(0.6), y, zc + dz * (RW / 2 - 0.6), 1.4, room.index * 5 + (dz > 0 ? 1 : 2), floors > 1));
      }
      if (M) {
        props.add(picker.sideTable(new THREE.Vector3(dx(3.6), y, zc)));
        props.add(picker.vessel(new THREE.Vector3(dx(3.6) - 0.06, y + 0.5, zc + 0.05), 0.17));
      } else {
        const t = sideTable(mats);
        t.group.position.set(dx(3.6), y, zc);
        props.add(t.group);
        const cup = vase(mats, 0.16);
        cup.position.set(dx(3.6), y + 0.552, zc);
        props.add(cup);
      }
      pendants.push([dx(3.0), zc, top, y + 2.45]);
    }
  }
  if (floors > 1) {
    // By the stair on the ground floor: a large print on each side wall, and two tall plants.
    for (const s of [-1, 1]) {
      addPrint(s * (N - 0.012), 1.8, (H.runEnd + H.zs) / 2 + 2.2, s > 0 ? -Math.PI / 2 : Math.PI / 2, 1.5, 1.9);
      addPrint(s * (N - 0.012), 1.8, H.ze + 0.4, s > 0 ? -Math.PI / 2 : Math.PI / 2, 1.5, 1.9);
      const px = s * (N - 0.6), pz = H.zs - 2.4;
      props.add(hallPlant(px, 0, pz, 1.7, 71 + (s > 0 ? 3 : 0), false));
    }
  }
  for (const p of prints) {
    const g = framedPrint(mats, p.w, p.h);
    g.position.set(p.x, p.y, p.z);
    g.rotation.y = p.rotY;
    g.traverse((o) => { if (o.isMesh) o.castShadow = false; });
    props.add(g);
  }
  const propsMesh = mergeByMaterial(props);
  propsMesh.userData.mergedProps = true;
  group.add(propsMesh);
  addTableLamps(group, mats, lamps);
  addPendants(group, mats, pendants);

  const plasterMesh = new THREE.Mesh(plasterB.build(), mats.plaster);
  const woodMesh = new THREE.Mesh(woodB.build(), mats.wood);
  for (const m of [plasterMesh, woodMesh]) {
    m.castShadow = true;
    m.receiveShadow = true;
    group.add(m);
  }
  // The pairs of rooms, each a level of detail around its centre.
  const roomLods = [];
  for (const { fine, coarse } of chunks.values()) {
    const lod = new THREE.LOD();
    const geos = [fine.build(), coarse.build()];
    const centre = geos[0].boundingBox.getCenter(new THREE.Vector3());
    geos.forEach((g, k) => {
      g.translate(-centre.x, -centre.y, -centre.z);
      const m = new THREE.Mesh(g, mats.wood);
      m.castShadow = true;
      m.receiveShadow = true;
      lod.addLevel(m, k ? 16 : 0);
    });
    lod.position.copy(centre);
    group.add(lod);
    roomLods.push(lod);
  }
  const floorMeshes = floorBs.map((b) => {
    const m = new THREE.Mesh(b.build(), mats.floor);
    m.castShadow = m.receiveShadow = true;
    group.add(m);
    return m;
  });

  // --- Brass: the signs of the rooms, the labels of the sections, and the directories ---
  const plates = new PlateBatch();
  const signs = [];
  const ppm = rooms.length > 20 ? 700 : 900;
  for (const room of rooms) {
    const lines = [];
    for (const part of room.label.split(' · ')) {
      if (lines.length && (lines.at(-1) + ' · ' + part).length <= 40) lines[lines.length - 1] += ' · ' + part;
      else lines.push(part);
    }
    if (room.number) lines[0] = `${room.number} · ${lines[0]}`;
    const w = 2.6, h = 0.42;
    const size = [0.42, 0.3, 0.24][Math.min(3, lines.length) - 1] * h * ppm;
    signs.push(plates.add({
      w, h, ppm, lines: lines.slice(0, 3), sizes: lines.slice(0, 3).map(() => size),
      position: [room.side * (N - 0.012), room.y + OH + 0.5, room.z],
      rotationY: room.side > 0 ? -Math.PI / 2 : Math.PI / 2,
      userData: { place: room },
    }));
  }
  for (const { bay: pb, genre } of plan.sectionStarts) {
    const bay = pb.real;
    const p = bay.point(BAY.width / 2, BAY.height + 0.11, -BAY.depth + 0.006);
    plates.add({ w: 0.62, h: 0.08, ppm: 1200, lines: [genre], position: p.toArray(), rotationY: Math.atan2(bay.normal.x, bay.normal.z) });
  }
  // A directory line glides to its room. Reading rooms share one line on each floor.
  const lineOf = (r) => ({ num: r.number, text: r.label, place: r });
  const floorLines = (d) => [...d.rooms.map(lineOf), ...(d.reading.length ? [{ num: '·', text: d.reading.length > 1 ? `Reading rooms (${d.reading.length})` : 'Reading room', place: d.reading[0] }] : [])];
  const addDirectory = (title, columns, position, rotationY, w, h) => {
    const dir = directoryDrawer(title, columns);
    const proxy = plates.add({ w, h, ppm: 1100, draw: dir.draw, position, rotationY, userData: { lineAt: dir.lineAt } });
    signs.push(proxy);
    return proxy;
  };
  // At the entrance, on the right wall: every floor.
  const entryW = Math.min(2.6, 0.75 + 0.95 * floors);
  addDirectory('Directory', plan.directory.map((d) => ({ heading: d.name, lines: floorLines(d) })), [-(N - 0.015), 1.55, (zWall(0) + T) / 2], Math.PI / 2, entryW, 1.7);
  if (floors > 1) {
    // At the stair: the rooms of each floor.
    addDirectory(FLOOR_NAMES[0], [{ heading: 'Rooms on this floor', lines: floorLines(plan.directory[0]) }], [(H.spine + H.stairHalf) / 2, 1.6, H.zs - 0.015], Math.PI, 1.3, 1.8);
    for (let f = 1; f < floors; f++) {
      addDirectory(plan.directory[f].name, [{ heading: 'Rooms on this floor', lines: floorLines(plan.directory[f]) }], [N - 0.015, f * FH + 1.55, H.zs + 1.4], -Math.PI / 2, 1.3, 1.8);
    }
  }
  const platesMesh = plates.build();
  group.add(platesMesh);

  // Lights: daylight through the windows and a soft fill.
  const sun = new THREE.DirectionalLight(0xfff7ec, 6.5);
  sun.position.set(30, 26 + (floors - 1) * FH, Z1 * 0.35);
  sun.target.position.set(-2, 2, Z1 * 0.55);
  sun.castShadow = true;
  sun.shadow.mapSize.set(4096, 4096);
  const sc = sun.shadow.camera;
  const ext = Math.max(Z1, 2 * BK) * 0.62 + 2;
  sc.left = -ext; sc.right = ext; sc.top = ext; sc.bottom = -ext; sc.near = 1; sc.far = 140;
  sun.shadow.bias = -0.0003;
  sun.shadow.normalBias = 0.04;
  sun.shadow.radius = 3;
  group.add(sun, sun.target);
  const hemi = new THREE.HemisphereLight(0xeef3f8, 0xc9b398, floors > 1 ? 0.42 : 0.3);
  group.add(hemi);

  // --- Glides: out of the current room, along the hall or the gallery, by the stair, into the
  // target room (src/views.js). ---
  const paths = hallPaths(plan);
  const viewFor = (i, camPos) => ({ points: paths.book(plan.placements[i], camPos), target: new THREE.Vector3(...bookSet.centres.slice(i * 3, i * 3 + 3)), long: floors > 1 });
  const viewForRoom = (room, camPos) => ({ ...paths.room(room, camPos), long: floors > 1 });

  // The baked occlusion of each floor.
  const rect = { x0: -BK - T, x1: BK + T, z0: Z0, z1: Z1 };
  const tpm = Z1 > 64 ? 20 : 32;
  floorMeshes.forEach((m, f) => {
    applyFloorAO(m, bakeFloorAO(renderer, group, rect, { floorY: f * FH, topY: f * FH + RH - 0.1, texelsPerMetre: tpm }), rect);
  });

  return {
    name: 'hall', plan,
    // The parts of the hall, for measurements.
    parts: { plaster: [plasterMesh], wood: [woodMesh], rooms: roomLods, floors: floorMeshes, props: [propsMesh], plates: [platesMesh], books: [bookSet.group] },
    group, world, bookSet, bays: stocked.flatMap((r) => r.bays), rooms, readingRooms: plan.readingRooms,
    floors, geometry: H,
    spawn: SPAWN.hall,
    envProbe: new THREE.Vector3(0, 4.0, Z1 / 2),
    viewFor, viewForRoom,
    signs,
    sun,
    exposure: floors > 1 ? 1.12 : 1.05,
    envIntensity: floors > 1 ? 0.9 : 0.8,
    background: 0xeef1f4,
  };
}
