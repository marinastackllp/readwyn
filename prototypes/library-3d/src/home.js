// The home library, the size after the nook (about 200 to 1,200 books): a room whose north wall is
// built-in shelving of pale wood, from the floor to a high ceiling, with a library ladder on a brass
// rail. A high window in the east wall, an armchair, a reading lamp, and a small side table. The
// sections run from the left bay to the right bay, each bay from shelf 7 down; the 6 lower bays
// fill first, the upper tier only when they are full; with few books, the books stand in the 4
// middle bays (src/plan.js). The shelves without books hold a few objects.

import * as THREE from 'three';
import { BoxBuilder, addPortal } from './geometry.js';
import { Bay, BAY, realBay, bindPlan } from './bay.js';
import { homeWorld, HOME_ROOM, SPAWN } from './solids.js';
import { BookSet } from './books.js';
import { planHome, HOME_TIER } from './plan.js';
import { armchair, floorLamp, sideTable, vase, plant, framedPrint, bookend, brassPlate, rug } from './furniture.js';
import { Decor } from './decor.js';
import { PropPicker, hasModels, logProp } from './props.js';
import { openBook, bookStack } from './things.js';
import { skirting, radiator, wallPlate, downlight, smokeDetector } from './details.js';
import { addGlow, addLamp } from './furniture.js';
import { skyTexture } from './textures.js';
import { EYE } from './player.js';
import { roomBookPath, roomGlidePath, settleView } from './views.js';
import { bakeFloorAO, applyFloorAO } from './bake.js';

const ROOM = HOME_ROOM;
const BAYS = 6;
// The high window in the east wall: z range and y range.
const WIN = { z0: -1.5, z1: 1.1, y0: 2.0, y1: 2.95 };

export function buildHome({ books, mats, renderer }) {
  const group = new THREE.Group();
  const world = homeWorld();
  const T = 0.2; // wall thickness
  const TE = 0.12; // the east wall is thinner, so that the sun reaches far into the room

  // Floor, with darker edges along the walls.
  const floorB = new BoxBuilder({ texMetres: mats.floorMetres });
  const edgeAO = (p) => {
    const d = Math.min(p.x - ROOM.x0, ROOM.x1 - p.x, p.z - ROOM.z0, ROOM.z1 - p.z);
    return 1 - 0.3 * Math.exp(-Math.max(0, d) / 0.18);
  };
  floorB.addBox([ROOM.x0, -0.05, ROOM.z0], [ROOM.x1, 0, ROOM.z1], { grain: 'x', ao: edgeAO, seg: [30, 1, 26] });
  const floor = new THREE.Mesh(floorB.build(), mats.floor);
  floor.receiveShadow = true;
  group.add(floor);

  // Walls and ceiling, with soft occlusion into the corners.
  const wallAO = (p) => {
    const dx = Math.min(Math.abs(p.x - ROOM.x0), Math.abs(ROOM.x1 - p.x));
    const dz = Math.min(Math.abs(p.z - ROOM.z0), Math.abs(ROOM.z1 - p.z));
    const dy = Math.min(Math.abs(p.y), Math.abs(ROOM.h - p.y));
    const near = (d) => 1 - 0.22 * Math.exp(-Math.max(0, d) / 0.25);
    return near(Math.min(dx, dz)) * near(dy);
  };
  const wallB = new BoxBuilder({ texMetres: 2 });
  const wallOpts = { ao: wallAO, seg: [14, 12, 14] };
  const E = ROOM.x1;
  // East wall, with the opening of the window.
  wallB.addBox([E, 0, ROOM.z0 - T], [E + TE, ROOM.h, WIN.z0], wallOpts);
  wallB.addBox([E, 0, WIN.z1], [E + TE, ROOM.h, ROOM.z1 + T], wallOpts);
  wallB.addBox([E, 0, WIN.z0], [E + TE, WIN.y0, WIN.z1], wallOpts);
  wallB.addBox([E, WIN.y1, WIN.z0], [E + TE, ROOM.h, WIN.z1], wallOpts);
  wallB.addBox([ROOM.x0 - T, 0, ROOM.z0 - T], [ROOM.x1, ROOM.h, ROOM.z0], wallOpts);
  wallB.addBox([ROOM.x0 - T, 0, ROOM.z0 - T], [ROOM.x0, ROOM.h, ROOM.z1 + T], wallOpts);
  wallB.addBox([ROOM.x0, 0, ROOM.z1], [ROOM.x1, ROOM.h, ROOM.z1 + T], wallOpts);
  wallB.addBox([ROOM.x0 - T, ROOM.h, ROOM.z0 - T], [ROOM.x1 + T, ROOM.h + 0.1, ROOM.z1 + T], wallOpts);
  // The window opening, where the light of the sky comes in (src/gi.js).
  addPortal([E + TE, WIN.y0, WIN.z0], [0, 0, WIN.z1 - WIN.z0], [0, WIN.y1 - WIN.y0, 0], [1, 0, 0]);
  const walls = new THREE.Mesh(wallB.build(), mats.plaster);
  walls.castShadow = true;
  walls.receiveShadow = true;
  group.add(walls);

  // Painted skirting boards, a door frame, a radiator under the window, sockets, a switch, ceiling
  // lights, and a smoke detector (src/details.js); the window in oak.
  const paintB = new BoxBuilder({ texMetres: 1 });
  skirting(paintB, ROOM.x0, ROOM.z1, -2.12, ROOM.z1, [0, -1]);
  skirting(paintB, -1.08, ROOM.z1, ROOM.x1, ROOM.z1, [0, -1]);
  skirting(paintB, ROOM.x0, ROOM.z0 + BAY.depth, ROOM.x0, ROOM.z1, [1, 0]);
  skirting(paintB, E, ROOM.z0 + BAY.depth, E, ROOM.z1, [-1, 0]);
  for (const [a0, a1] of [[-2.12, -2.05], [-1.15, -1.08]]) paintB.addBox([a0, 0, ROOM.z1 - 0.02], [a1, 2.17, ROOM.z1], { grain: 'y' });
  paintB.addBox([-2.12, 2.1, ROOM.z1 - 0.02], [-1.08, 2.17, ROOM.z1], { grain: 'x' });
  const paint = new THREE.Mesh(paintB.build(), mats.paint);
  paint.castShadow = paint.receiveShadow = true;
  group.add(paint);
  group.add(radiator(mats.paintPlain, mats.brassSatin, 1.6, { x: E, z: -0.2, rotY: -Math.PI / 2 }));
  group.add(wallPlate(mats.paintPlain, mats.dark, { x: E - 0.006, y: 0.3, z: 1.6, rotY: -Math.PI / 2 }));
  group.add(wallPlate(mats.paintPlain, mats.dark, { x: ROOM.x0 + 0.006, y: 0.3, z: -0.9, rotY: Math.PI / 2 }));
  group.add(wallPlate(mats.paintPlain, mats.dark, { x: -0.9, y: 1.05, z: ROOM.z1 - 0.006, rotY: Math.PI, kind: 'switch' }));
  const lens = new THREE.MeshBasicMaterial({ color: new THREE.Color(2.4, 2.2, 1.9) });
  addGlow(lens, lens.color, new THREE.Color(0.85, 0.85, 0.83));
  for (const [x, z] of [[-1.5, 0.9], [0, 0.9], [1.5, 0.9]]) {
    group.add(downlight(mats.paintPlain, lens, { x, y: ROOM.h, z }));
    addLamp({ p: [x, ROOM.h - 0.03, z], r: 0.035, c: [1.8, 1.5, 1.1], down: true });
  }
  group.add(smokeDetector(mats.paintPlain, { x: -0.5, y: ROOM.h, z: -0.4 }));
  const trimB = new BoxBuilder({ texMetres: 1 });
  trimB.addBox([E - 0.05, WIN.y0 - 0.03, WIN.z0 - 0.02], [E + TE, WIN.y0, WIN.z1 + 0.02], { grain: 'z' });
  const fx0 = E + 0.06, fx1 = E + 0.09;
  trimB.addBox([fx0, WIN.y0, WIN.z0], [fx1, WIN.y0 + 0.04, WIN.z1], { grain: 'z' });
  trimB.addBox([fx0, WIN.y1 - 0.04, WIN.z0], [fx1, WIN.y1, WIN.z1], { grain: 'z' });
  trimB.addBox([fx0, WIN.y0, WIN.z0], [fx1, WIN.y1, WIN.z0 + 0.04], { grain: 'y' });
  trimB.addBox([fx0, WIN.y0, WIN.z1 - 0.04], [fx1, WIN.y1, WIN.z1], { grain: 'y' });
  for (const k of [1, 2]) {
    const zm = WIN.z0 + ((WIN.z1 - WIN.z0) * k) / 3;
    trimB.addBox([fx0, WIN.y0, zm - 0.02], [fx1, WIN.y1, zm + 0.02], { grain: 'y' });
  }
  const trim = new THREE.Mesh(trimB.build(), mats.wood);
  trim.castShadow = true;
  trim.receiveShadow = true;
  group.add(trim);
  const sky = new THREE.Mesh(new THREE.PlaneGeometry(5, 3), new THREE.MeshBasicMaterial({ map: skyTexture(), color: new THREE.Color(1.6, 1.6, 1.6) }));
  sky.rotation.y = -Math.PI / 2;
  sky.position.set(E + 1.4, 2.6, -0.2);
  group.add(sky);

  // The shelving wall: six bays, the end panels, and an upper tier of open shelves up to the ceiling.
  const x0 = -(BAYS * BAY.width) / 2;
  const front = ROOM.z0 + BAY.depth;
  const bays = [];
  for (let k = 0; k < BAYS; k++) {
    bays.push(new Bay(new THREE.Vector3(x0 + k * BAY.width, 0, front), new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 0, 1), { name: 'nook bay ' + k }));
  }
  const woodB = new BoxBuilder({ texMetres: 1 });
  for (const bay of bays) bay.build(woodB);
  for (const [a, b] of [[ROOM.x0, x0], [-x0, ROOM.x1]]) {
    woodB.addBox([a, 0, ROOM.z0], [b, ROOM.h, front], { grain: 'y', seg: [1, 8, 2] });
  }
  // The upper tier: open shelves above the bays, with a cornice at the ceiling.
  const tierY = BAY.height;
  const tierShelves = [tierY + 0.4, tierY + 0.8];
  const tierAO = (p) => (p.z < front - 0.05 ? 0.78 : 1);
  for (let k = 0; k <= BAYS; k++) {
    const x = x0 + k * BAY.width;
    woodB.addBox([x - 0.01, tierY, ROOM.z0], [x + 0.01, ROOM.h, front], { grain: 'y', ao: tierAO, seg: [1, 2, 2] });
  }
  for (const y of tierShelves) woodB.addBox([x0, y - 0.02, ROOM.z0 + 0.01], [-x0, y, front], { grain: 'x', ao: tierAO, seg: [12, 1, 2] });
  woodB.addBox([x0, tierY, ROOM.z0], [-x0, ROOM.h, ROOM.z0 + 0.01], { grain: 'x', ao: () => 0.7, seg: [12, 3, 1] });
  woodB.addBox([ROOM.x0, ROOM.h - 0.08, front - 0.01], [ROOM.x1, ROOM.h, front + 0.03], { grain: 'x' });
  const caseMesh = new THREE.Mesh(woodB.build(), mats.wood);
  caseMesh.castShadow = true;
  caseMesh.receiveShadow = true;
  group.add(caseMesh);

  // A library ladder that hooks on a brass rail along the shelving.
  const railY = 2.38;
  const railZ = front + 0.07;
  const railMesh = new THREE.Mesh(new THREE.CylinderGeometry(0.016, 0.016, -2 * x0, 16), mats.brass);
  railMesh.rotation.z = Math.PI / 2;
  railMesh.position.set(0, railY, railZ);
  group.add(railMesh);
  for (const x of [x0 + 0.02, 0, -x0 - 0.02]) {
    const bracket = new THREE.Mesh(new THREE.CylinderGeometry(0.01, 0.01, 0.08, 10), mats.brass);
    bracket.rotation.x = Math.PI / 2;
    bracket.position.set(x, railY, railZ - 0.04);
    group.add(bracket);
  }
  const ladderX = 1.25, foot = 0.85;
  const ladder = new THREE.Group();
  const len = Math.hypot(railY, foot);
  const tilt = Math.atan2(foot, railY);
  for (const dx of [-0.22, 0.22]) {
    const side = new THREE.Mesh(new THREE.BoxGeometry(0.04, len, 0.06), mats.oak);
    side.position.set(dx, len / 2, 0);
    side.castShadow = true;
    ladder.add(side);
  }
  for (let y = 0.28; y < len - 0.1; y += 0.28) {
    const rung = new THREE.Mesh(new THREE.BoxGeometry(0.44, 0.025, 0.07), mats.oak);
    rung.position.set(0, y, 0);
    rung.castShadow = true;
    ladder.add(rung);
  }
  ladder.position.set(ladderX, 0, railZ + foot);
  ladder.rotation.x = -tilt;
  group.add(ladder);

  // The books, by the plan of the home library.
  const layout = planHome(books);
  layout.bays.forEach((pb, k) => (pb.real = bays[k]));
  layout.tierBays.forEach((pb, k) => realBay(pb, [x0 + k * BAY.width, HOME_TIER.base, front], [1, 0, 0], [0, 0, 1]));
  bindPlan(layout.placements, layout.labels, layout.bookends);
  const used = new Map();
  for (const p of layout.placements) {
    if (!used.has(p.bay)) used.set(p.bay, new Set());
    used.get(p.bay).add(p.shelf.index);
  }
  const bookSet = new BookSet(layout.placements, { renderer });
  group.add(bookSet.group);
  for (const be of layout.bookends) {
    const e = bookend(mats, 0.14);
    e.position.copy(be.shelf.bay.point(be.x + 0.004, be.shelf.y, -0.08));
    group.add(e);
  }
  for (const l of layout.labels) {
    const plate = brassPlate([l.text], 0.11, 0.0175, { pxPerMetre: 5000 });
    plate.position.copy(l.shelf.bay.point(l.x + 0.01, l.shelf.y - BAY.board / 2, 0.0012));
    group.add(plate);
  }

  // The shelves without books hold a few objects, so that the wall looks styled.
  const picker = new PropPicker(books.length + 2);
  const M = hasModels();
  const decor = new Decor(mats, picker);
  bays.forEach((bay, k) => {
    const shelves = used.get(bay);
    decor.dressBay(bay, 101 + k * 7, shelves ? 'light' : 'full', shelves ? [...shelves] : []);
  });
  // A small object at the end of each section, where its last shelf has room.
  layout.sections.forEach((sec, k) => {
    const last = sec.placements[sec.placements.length - 1];
    const end = last.x + last.book.w / 2;
    if (end > BAY.width - BAY.side - 0.24) return;
    const at = last.bay.point(Math.min(0.78, end + 0.14), last.shelf.y, -0.15);
    if (M) {
      group.add(picker.vessel(at, 0.13 + (k % 2) * 0.04));
      return;
    }
    const v = vase(mats, 0.12 + (k % 2) * 0.04, k % 2 ? mats.ceramic : mats.glaze);
    v.position.copy(at);
    group.add(v);
  });
  group.add(decor.build());
  // The upper tier: a few vases, out of reach, where it holds no books.
  for (let k = 0; k < BAYS; k++) {
    const cx = x0 + (k + 0.5) * BAY.width;
    const level = 1 + (k % 2);
    if (used.get(layout.tierBays[k].real)?.has(level)) continue;
    const at = new THREE.Vector3(cx + (k % 2 ? 0.18 : -0.2), tierShelves[level - 1], ROOM.z0 + 0.16);
    if (M) {
      group.add(picker.vessel(at, 0.24 + (k % 3) * 0.04));
      continue;
    }
    const v = vase(mats, 0.22 + (k % 3) * 0.04, k % 2 ? mats.ceramic : mats.glaze);
    v.position.copy(at);
    group.add(v);
  }

  // The armchair by the window, the lamp, the side table, and the rug.
  if (M) {
    group.add(picker.armchair(new THREE.Vector3(1.75, 0, 0.35), -2.25));
  } else {
    const chair = armchair(mats);
    chair.group.position.set(1.75, 0, 0.35);
    chair.group.rotation.y = -2.25;
    group.add(chair.group);
  }
  const lamp = floorLamp(mats, { glow: 0.35 });
  lamp.group.position.set(2.5, 0, 1.05);
  lamp.group.rotation.y = 2.4;
  group.add(lamp.group);
  lamp.light.intensity = 6;
  if (M) {
    group.add(picker.sideTable(new THREE.Vector3(1.2, 0, -0.45)));
    group.add(picker.vessel(new THREE.Vector3(1.1, 0.5, -0.4), 0.15));
    const st = bookStack(9);
    st.position.set(1.28, 0.5, -0.5);
    st.rotation.y = 0.3;
    group.add(st);
    logProp(st, 'bookStack', { variant: 9 });
    group.add(picker.tableThing(new THREE.Vector3(1.28, 0.5 + 0.06, -0.48), 1.2));
  } else {
    const table = sideTable(mats);
    table.group.position.set(1.2, 0, -0.45);
    group.add(table.group);
    const cup = vase(mats, 0.13);
    cup.position.set(1.15, 0.552, -0.42);
    group.add(cup);
  }
  const r = rug(mats, 2.8, 2.0, { x: 0.7, z: 0.2 });
  group.add(r);

  // A tall plant, a large print on the west wall, and a plain oak door in the south wall.
  if (M) group.add(picker.plant(new THREE.Vector3(-2.5, 0, 1.9), 1.3));
  else {
    const bigPlant = plant(mats, 3.2, 21);
    bigPlant.position.set(-2.5, 0, 1.9);
    group.add(bigPlant);
  }
  const wallPrint = framedPrint(mats, 0.7, 0.92);
  wallPrint.position.set(ROOM.x0 + 0.012, 1.6, 0.0);
  wallPrint.rotation.y = Math.PI / 2;
  group.add(wallPrint);
  const door = new THREE.Mesh(new THREE.BoxGeometry(0.9, 2.1, 0.04), mats.oak);
  door.position.set(-1.6, 1.05, ROOM.z1 - 0.01);
  door.receiveShadow = true;
  group.add(door);
  const handle = new THREE.Mesh(new THREE.CylinderGeometry(0.01, 0.01, 0.12, 12), mats.brass);
  handle.rotation.z = Math.PI / 2;
  handle.position.set(-1.25, 1.0, ROOM.z1 - 0.05);
  group.add(handle);

  // Lights: daylight through the high window, a soft fill, and the reading lamp.
  const sun = new THREE.DirectionalLight(0xfff6ea, 6.0);
  sun.position.set(9.0, 9.5, 1.8);
  sun.target.position.set(0.2, 0, -0.6);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  sun.shadow.camera.left = -5;
  sun.shadow.camera.right = 5;
  sun.shadow.camera.top = 5;
  sun.shadow.camera.bottom = -5;
  sun.shadow.camera.near = 1;
  sun.shadow.camera.far = 25;
  sun.shadow.bias = -0.0004;
  sun.shadow.normalBias = 0.02;
  sun.shadow.radius = 4;
  group.add(sun, sun.target);
  const hemi = new THREE.HemisphereLight(0xe8eef5, 0xcdb59a, 0.18);
  group.add(hemi);

  // The view in front of a book, for the search glide: around the furniture (src/views.js).
  const viewFor = (i, camPos) => {
    const p = layout.placements[i];
    const target = new THREE.Vector3(...bookSet.centres.slice(i * 3, i * 3 + 3));
    return { points: roomGlidePath(world, camPos, settleView(world, roomBookPath(p)).at(-1)), target };
  };

  // The baked occlusion of the floor and the rug.
  const rect = { x0: ROOM.x0, x1: ROOM.x1, z0: ROOM.z0, z1: ROOM.z1 };
  const floorAO = bakeFloorAO(renderer, group, rect, { floorY: 0, topY: ROOM.h - 0.12, texelsPerMetre: 80, radius: 0.45 });
  applyFloorAO(floor, floorAO, rect);
  applyFloorAO(r, floorAO, rect);

  return {
    name: 'home',
    group, world, bookSet, bays, layout,
    spawn: SPAWN.home,
    envProbe: new THREE.Vector3(0, 1.6, 0.3),
    viewFor,
    signs: [],
    sun,
    lamp: lamp.light,
    exposure: 1.0,
    envIntensity: 0.85,
    background: 0xf2efe9,
  };
}
