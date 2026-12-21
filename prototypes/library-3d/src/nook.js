// The reading nook (1 to 200 books): one wall with a built-in bookcase of pale wood and a high
// window, an armchair, a reading lamp, and a small side table. One bay holds the books: they start
// on the shelf at eye height (shelf 5 of 7), then go to the shelves below it, then to the shelves
// above it (src/plan.js). The shelves without books hold objects.

import * as THREE from 'three';
import { BoxBuilder, addPortal } from './geometry.js';
import { Bay, BAY, bindPlan } from './bay.js';
import { nookWorld, NOOK_ROOM, SPAWN } from './solids.js';
import { BookSet } from './books.js';
import { planNook } from './plan.js';
import { armchair, floorLamp, sideTable, vase, plant, framedPrint, bookend, storageBox, brassPlate, rug } from './furniture.js';
import { skyTexture } from './textures.js';
import { EYE } from './player.js';
import { PropPicker, hasModels, logProp } from './props.js';
import { openBook } from './things.js';
import { skirting, radiator, wallPlate, downlight, smokeDetector } from './details.js';
import { addGlow, addLamp } from './furniture.js';
import { roomBookPath, roomGlidePath, settleView } from './views.js';
import { bakeFloorAO, applyFloorAO } from './bake.js';

const ROOM = NOOK_ROOM;
const WIN = { x0: 0.25, x1: 1.85, y0: 1.72, y1: 2.42 };

export function buildNook({ books, mats, renderer }) {
  const group = new THREE.Group();
  const world = nookWorld();
  const T = 0.2; // wall thickness

  // Floor, with darker edges along the walls.
  const floorB = new BoxBuilder({ texMetres: mats.floorMetres });
  const edgeAO = (p) => {
    const d = Math.min(p.x - ROOM.x0, ROOM.x1 - p.x, p.z - ROOM.z0, ROOM.z1 - p.z);
    return 1 - 0.3 * Math.exp(-Math.max(0, d) / 0.18);
  };
  floorB.addBox([ROOM.x0, -0.05, ROOM.z0], [ROOM.x1, 0, ROOM.z1], { grain: 'x', ao: edgeAO, seg: [22, 1, 20] });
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
  const wallOpts = { ao: wallAO, seg: [12, 10, 12] };
  // North wall, with the opening of the window. It is thinner than the others, so that the
  // sun reaches deep into the room.
  const N = ROOM.z0;
  const TN = 0.12;
  wallB.addBox([ROOM.x0, 0, N - TN], [WIN.x0, ROOM.h, N], wallOpts);
  wallB.addBox([WIN.x1, 0, N - TN], [ROOM.x1, ROOM.h, N], wallOpts);
  wallB.addBox([WIN.x0, 0, N - TN], [WIN.x1, WIN.y0, N], wallOpts);
  wallB.addBox([WIN.x0, WIN.y1, N - TN], [WIN.x1, ROOM.h, N], wallOpts);
  wallB.addBox([ROOM.x0 - T, 0, ROOM.z0 - T], [ROOM.x0, ROOM.h, ROOM.z1 + T], wallOpts);
  wallB.addBox([ROOM.x1, 0, ROOM.z0 - T], [ROOM.x1 + T, ROOM.h, ROOM.z1 + T], wallOpts);
  wallB.addBox([ROOM.x0, 0, ROOM.z1], [ROOM.x1, ROOM.h, ROOM.z1 + T], wallOpts);
  wallB.addBox([ROOM.x0 - T, ROOM.h, ROOM.z0 - T], [ROOM.x1 + T, ROOM.h + 0.1, ROOM.z1 + T], wallOpts);
  // The window opening, where the light of the sky comes in (src/gi.js).
  addPortal([WIN.x0, WIN.y0, N - TN], [WIN.x1 - WIN.x0, 0, 0], [0, WIN.y1 - WIN.y0, 0], [0, 0, -1]);
  const walls = new THREE.Mesh(wallB.build(), mats.plaster);
  walls.castShadow = true;
  walls.receiveShadow = true;
  group.add(walls);

  // Painted skirting boards (the door and the bookcase interrupt them), and the window sill in oak.
  const paintB = new BoxBuilder({ texMetres: 1 });
  skirting(paintB, -0.7, ROOM.z1, ROOM.x1, ROOM.z1, [0, -1]);
  skirting(paintB, ROOM.x0, ROOM.z1, -1.7, ROOM.z1, [0, -1]);
  skirting(paintB, ROOM.x0, ROOM.z0, ROOM.x0, ROOM.z1, [1, 0]);
  skirting(paintB, ROOM.x1, ROOM.z0, ROOM.x1, ROOM.z1, [-1, 0]);
  skirting(paintB, ROOM.x0, ROOM.z0, -1.35, ROOM.z0, [0, 1]);
  skirting(paintB, -0.35, ROOM.z0, ROOM.x1, ROOM.z0, [0, 1]);
  // The door frame: a painted architrave around the door of the south wall.
  for (const [a0, a1] of [[-1.72, -1.65], [-0.75, -0.68]]) paintB.addBox([a0, 0, ROOM.z1 - 0.02], [a1, 2.12, ROOM.z1], { grain: 'y' });
  paintB.addBox([-1.72, 2.05, ROOM.z1 - 0.02], [-0.68, 2.12, ROOM.z1], { grain: 'x' });
  const paint = new THREE.Mesh(paintB.build(), mats.paint);
  paint.castShadow = paint.receiveShadow = true;
  group.add(paint);
  // A radiator under the window, a socket and a switch, two ceiling lights, and a smoke detector.
  group.add(radiator(mats.paintPlain, mats.brassSatin, 1.3, { x: 1.05, z: ROOM.z0 }));
  group.add(wallPlate(mats.paintPlain, mats.dark, { x: 1.9, y: 0.3, z: ROOM.z0 + 0.006 }));
  group.add(wallPlate(mats.paintPlain, mats.dark, { x: ROOM.x0 + 0.006, y: 0.3, z: 0.6, rotY: Math.PI / 2 }));
  group.add(wallPlate(mats.paintPlain, mats.dark, { x: -0.55, y: 1.05, z: ROOM.z1 - 0.006, rotY: Math.PI, kind: 'switch' }));
  const lens = new THREE.MeshBasicMaterial({ color: new THREE.Color(2.4, 2.2, 1.9) });
  addGlow(lens, lens.color, new THREE.Color(0.85, 0.85, 0.83));
  for (const [x, z] of [[-0.8, 0.6], [0.8, 0.6]]) {
    group.add(downlight(mats.paintPlain, lens, { x, y: ROOM.h, z }));
    addLamp({ p: [x, ROOM.h - 0.03, z], r: 0.035, c: [1.6, 1.35, 1.0], down: true });
  }
  group.add(smokeDetector(mats.paintPlain, { x: 0, y: ROOM.h, z: -0.2 }));
  const trimB = new BoxBuilder({ texMetres: 1 });
  trimB.addBox([WIN.x0 - 0.02, WIN.y0 - 0.03, N - TN], [WIN.x1 + 0.02, WIN.y0, N + 0.05], { grain: 'x' });
  // Window frame and one mullion.
  trimB.addBox([WIN.x0, WIN.y0, N - 0.1], [WIN.x1, WIN.y0 + 0.04, N - 0.07], { grain: 'x' });
  trimB.addBox([WIN.x0, WIN.y1 - 0.04, N - 0.1], [WIN.x1, WIN.y1, N - 0.07], { grain: 'x' });
  trimB.addBox([WIN.x0, WIN.y0, N - 0.1], [WIN.x0 + 0.04, WIN.y1, N - 0.07], { grain: 'y' });
  trimB.addBox([WIN.x1 - 0.04, WIN.y0, N - 0.1], [WIN.x1, WIN.y1, N - 0.07], { grain: 'y' });
  const mid = (WIN.x0 + WIN.x1) / 2;
  trimB.addBox([mid - 0.02, WIN.y0, N - 0.1], [mid + 0.02, WIN.y1, N - 0.07], { grain: 'y' });
  const trim = new THREE.Mesh(trimB.build(), mats.wood);
  trim.castShadow = true;
  trim.receiveShadow = true;
  group.add(trim);

  // The sky outside the window.
  const sky = new THREE.Mesh(new THREE.PlaneGeometry(6, 3), new THREE.MeshBasicMaterial({ map: skyTexture(), color: new THREE.Color(1.6, 1.6, 1.6) }));
  sky.position.set(1, 2.2, N - 1.4);
  group.add(sky);

  // The built-in bookcase: one bay with a pale-wood surround up to the ceiling.
  const bayX = -1.3;
  const front = N + BAY.depth + 0.02;
  const bay = new Bay(new THREE.Vector3(bayX, 0, front), new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 0, 1), { name: 'nook bay' });
  const woodB = new BoxBuilder({ texMetres: 1 });
  bay.build(woodB);
  // The surround: two stiles, a top cupboard, and a plinth board.
  const S = 0.05;
  woodB.addBox([bayX - S, 0, N], [bayX, ROOM.h, front], { grain: 'y', seg: [1, 6, 2] });
  woodB.addBox([bayX + BAY.width, 0, N], [bayX + BAY.width + S, ROOM.h, front], { grain: 'y', seg: [1, 6, 2] });
  woodB.addBox([bayX, BAY.height, N], [bayX + BAY.width, ROOM.h, front], { grain: 'x', seg: [4, 2, 2] });
  const caseMesh = new THREE.Mesh(woodB.build(), mats.wood);
  caseMesh.castShadow = true;
  caseMesh.receiveShadow = true;
  group.add(caseMesh);
  // The joint line of the cupboard doors.
  const joint = new THREE.Mesh(new THREE.BoxGeometry(0.003, ROOM.h - BAY.height - 0.04, 0.002), new THREE.MeshStandardMaterial({ color: 0x8a7458, roughness: 0.9 }));
  joint.position.set(bayX + BAY.width / 2, (ROOM.h + BAY.height) / 2, front + 0.001);
  group.add(joint);

  // The books: family sections from the shelf at eye height downwards, then upwards.
  const layout = planNook(books);
  layout.bays[0].real = bay;
  bindPlan(layout.placements, layout.labels, layout.bookends);
  const bookSet = new BookSet(layout.placements, { renderer });
  group.add(bookSet.group);
  for (const be of layout.bookends) {
    const e = bookend(mats, 0.15);
    e.position.copy(bay.point(be.x + 0.004, be.shelf.y, -0.08));
    group.add(e);
  }
  for (const l of layout.labels) {
    const plate = brassPlate([l.text], 0.095, 0.0175, { pxPerMetre: 5000 });
    plate.position.copy(bay.point(l.x, l.shelf.y - BAY.board / 2, 0.0012));
    group.add(plate);
  }

  // The objects on the shelves without books, so that the bookcase looks styled.
  const withBooks = new Set(layout.placements.map((p) => p.shelf.index));
  const free = (i) => !withBooks.has(i);
  const at = (shelfIndex, x, z = -0.15) => bay.point(x, bay.shelves[shelfIndex].y, z);
  // With the models (src/props.js), the objects are photo-scanned ceramics, plants, and baskets.
  const picker = new PropPicker(books.length + 1);
  const M = hasModels();
  const positioned = (make, p) => { const o = make(); o.position.copy(p); return o; };
  if (free(6)) {
    group.add(M ? picker.plant(at(6, 0.62), 0.24, 'shelf') : positioned(() => plant(mats, 1.15, 7), at(6, 0.62)));
    group.add(M ? picker.vessel(at(6, 0.2), 0.22) : positioned(() => vase(mats, 0.2, mats.ceramic), at(6, 0.2)));
  }
  if (free(5)) {
    const print = framedPrint(mats, 0.2, 0.25);
    print.position.copy(at(5, 0.3, -0.27)).add(new THREE.Vector3(0, 0.128, 0));
    print.rotation.x = -0.12;
    group.add(print);
    group.add(M ? picker.vessel(at(5, 0.68), 0.17) : positioned(() => vase(mats, 0.16), at(5, 0.68)));
  }
  if (free(3)) group.add(M ? picker.vessel(at(3, 0.3), 0.15) : positioned(() => vase(mats, 0.14, mats.glaze), at(3, 0.3)));
  if (free(2)) {
    group.add(M ? picker.vessel(at(2, 0.66), 0.13) : positioned(() => vase(mats, 0.12, mats.ceramic), at(2, 0.66)));
    const e = bookend(mats, 0.15);
    e.position.copy(at(2, 0.22, -0.08));
    group.add(e);
  }
  for (const [shelf, x] of [[1, 0.22], [1, 0.66], [0, 0.22], [0, 0.66]]) {
    if (!free(shelf)) continue;
    if (M) {
      group.add(picker.basket(at(shelf, x, -0.16), 0, 0.37));
      continue;
    }
    const sb = storageBox(mats, 0.4, Math.min(0.22, bay.shelves[shelf].clear - 0.04), 0.27);
    sb.position.copy(at(shelf, x, -0.16));
    group.add(sb);
  }

  // The armchair, the lamp, the side table, and the rug.
  if (M) {
    group.add(picker.armchair(new THREE.Vector3(0.95, 0, -0.75), -0.6));
    group.add(picker.pillow(new THREE.Vector3(0.95, 0.4, -0.75), -0.6));
  } else {
    const chair = armchair(mats);
    chair.group.position.set(0.95, 0, -0.75);
    chair.group.rotation.y = -0.6;
    group.add(chair.group);
  }
  const lamp = floorLamp(mats, { glow: 0.35 });
  lamp.group.position.set(1.62, 0, -1.4);
  lamp.group.rotation.y = -2.5;
  group.add(lamp.group);
  lamp.light.intensity = 5;
  if (M) {
    group.add(picker.sideTable(new THREE.Vector3(0.1, 0, -1.12)));
    group.add(picker.vessel(new THREE.Vector3(0.0, 0.5, -1.08), 0.16));
    const ob = openBook(5);
    ob.position.set(0.16, 0.5, -1.18);
    ob.rotation.y = 0.5;
    group.add(ob);
    logProp(ob, 'openBook', { variant: 5 });
  } else {
    const table = sideTable(mats);
    table.group.position.set(0.1, 0, -1.12);
    group.add(table.group);
    const cup = vase(mats, 0.13);
    cup.position.set(0.04, 0.552, -1.1);
    group.add(cup);
  }
  const r = rug(mats, 2.1, 1.5, { x: 0.45, z: -0.45 });
  group.add(r);

  // A tall plant in the corner beside the bookcase, and a large print on the west wall.
  group.add(M ? picker.plant(new THREE.Vector3(-1.85, 0, -1.55), 1.25) : positioned(() => plant(mats, 3.2, 21), new THREE.Vector3(-1.85, 0, -1.55)));
  const wallPrint = framedPrint(mats, 0.62, 0.82);
  wallPrint.position.set(ROOM.x0 + 0.012, 1.55, -0.2);
  wallPrint.rotation.y = Math.PI / 2;
  group.add(wallPrint);

  // A plain oak door in the south wall, behind the start position.
  const door = new THREE.Mesh(new THREE.BoxGeometry(0.9, 2.05, 0.04), mats.oak);
  door.position.set(-1.2, 1.025, ROOM.z1 - 0.01);
  door.receiveShadow = true;
  group.add(door);
  const handle = new THREE.Mesh(new THREE.CylinderGeometry(0.01, 0.01, 0.12, 12), mats.brass);
  handle.rotation.z = Math.PI / 2;
  handle.position.set(-0.85, 1.0, ROOM.z1 - 0.05);
  group.add(handle);

  // Lights: daylight through the high window, a soft fill, and the reading lamp.
  const sun = new THREE.DirectionalLight(0xfff6ea, 6.0);
  sun.position.set(4.3, 7.0, -5.9);
  sun.target.position.set(-0.2, 0, -0.4);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  sun.shadow.camera.left = -3.5;
  sun.shadow.camera.right = 3.5;
  sun.shadow.camera.top = 3.5;
  sun.shadow.camera.bottom = -3.5;
  sun.shadow.camera.near = 1;
  sun.shadow.camera.far = 16;
  sun.shadow.bias = -0.0004;
  sun.shadow.normalBias = 0.02;
  sun.shadow.radius = 4;
  group.add(sun, sun.target);
  const hemi = new THREE.HemisphereLight(0xe8eef5, 0xcdb59a, 0.15);
  group.add(hemi);

  // The view in front of a book, for the search glide: around the furniture (src/views.js).
  const viewFor = (i, camPos) => {
    const p = layout.placements[i];
    const target = new THREE.Vector3(...bookSet.centres.slice(i * 3, i * 3 + 3));
    return { points: roomGlidePath(world, camPos, settleView(world, roomBookPath(p)).at(-1)), target };
  };

  // The baked occlusion of the floor.
  const rect = { x0: ROOM.x0, x1: ROOM.x1, z0: ROOM.z0, z1: ROOM.z1 };
  const floorAO = bakeFloorAO(renderer, group, rect, { floorY: 0, topY: ROOM.h - 0.12, texelsPerMetre: 96, radius: 0.45 });
  applyFloorAO(floor, floorAO, rect);
  applyFloorAO(r, floorAO, rect);

  return {
    name: 'nook',
    group, world, bookSet, bays: [bay], layout,
    spawn: SPAWN.nook,
    envProbe: new THREE.Vector3(0, 1.4, 0.2),
    viewFor,
    signs: [],
    sun,
    lamp: lamp.light,
    exposure: 1.0,
    envIntensity: 0.85,
    background: 0xf2efe9,
  };
}
