// The gallery library (1,201 to 5,000 books): one long, tall room, 9 m wide, with a white ceiling
// under oak beams. Runs of bays stand along both long walls, between tall windows. Reading tables
// with oak chairs stand in the middle, and two armchairs by the tall window at the far end. The
// room has bays only for its books: a larger library gets a longer room (src/plan.js).

import * as THREE from 'three';
import { BoxBuilder, mergeByMaterial, addPortal } from './geometry.js';
import { BAY, realBay, bindPlan } from './bay.js';
import { galleryWorld, SPAWN } from './solids.js';
import { BookSet } from './books.js';
import { planGallery } from './plan.js';
import { armchair, floorLamp, sideTable, vase, plant, framedPrint, bookend, rug, addReadingTable, addTableLamps, addPendants } from './furniture.js';
import { Decor } from './decor.js';
import { PropPicker, hasModels } from './props.js';
import { PlateBatch } from './plates.js';
import { viewTexture } from './textures.js';
import { galleryPaths } from './views.js';
import { bakeFloorAO, applyFloorAO } from './bake.js';

export function buildGallery({ books, mats, renderer }) {
  const plan = planGallery(books);
  const G = plan.geometry;
  const group = new THREE.Group();
  const world = galleryWorld(plan);
  const hw = G.halfWidth, T = G.wall, L = G.length, H = G.height, D = BAY.depth;

  for (const pb of plan.bays) realBay(pb);
  bindPlan(plan.placements, plan.labels, plan.bookends);

  const plasterB = new BoxBuilder({ texMetres: 2 });
  const woodB = new BoxBuilder({ texMetres: 1 });
  const floorB = new BoxBuilder({ texMetres: mats.floorMetres });

  // Plaster occlusion: darker near the floor, the ceiling, and the corners.
  const plasterAO = (p) => {
    let ao = 1 - 0.18 * Math.exp(-Math.max(0, p.y) / 0.3);
    ao *= 1 - 0.12 * Math.exp(-Math.max(0, H - p.y) / 0.35);
    const dz = Math.min(Math.abs(p.z), Math.abs(L - p.z));
    ao *= 1 - 0.12 * Math.exp(-dz / 0.4);
    return ao;
  };

  // --- Floor, walls, windows, ceiling ---
  floorB.addBox([-hw, -0.1, 0], [hw, 0, L], { grain: 'z', seg: [18, 1, Math.ceil(L)] });

  const winY0 = G.winY0, winY1 = G.winY1;
  for (const s of [1, -1]) {
    const sx = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const [x0, x1] = sx(hw, hw + T);
    const wins = G.windows.map((z) => [z, z + G.window]);
    let z = -T;
    for (const [w0, w1] of wins) {
      addPortal([s * (hw + T), winY0, w0], [0, 0, w1 - w0], [0, winY1 - winY0, 0], [s, 0, 0]);
      plasterB.addBox([x0, 0, z], [x1, H, w0], { ao: plasterAO, seg: [1, 8, Math.max(1, Math.ceil((w0 - z) / 0.6))] });
      // The plaster below the sill, and above the head of the window.
      plasterB.addBox([x0, 0, w0], [x1, winY0 - 0.035, w1], { ao: plasterAO, seg: [1, 2, 3] });
      plasterB.addBox([x0, winY1, w0], [x1, H, w1], { ao: plasterAO, seg: [1, 2, 3] });
      // An oak sill, and a frame with a mullion and two transoms, set in the middle of the reveal.
      const [qx0, qx1] = sx(hw - 0.05, hw + T);
      woodB.addBox([qx0, winY0 - 0.035, w0 - 0.03], [qx1, winY0, w1 + 0.03], { grain: 'z' });
      const [fx0, fx1] = sx(hw + 0.2, hw + 0.26);
      const fy0 = winY0, fy1 = winY1;
      woodB.addBox([fx0, fy0, w0 + 0.001], [fx1, fy0 + 0.06, w1 - 0.001], { grain: 'z' });
      woodB.addBox([fx0, fy1 - 0.06, w0 + 0.001], [fx1, fy1 - 0.001, w1 - 0.001], { grain: 'z' });
      woodB.addBox([fx0, fy0 + 0.06, w0 + 0.001], [fx1, fy1 - 0.06, w0 + 0.06], { grain: 'y' });
      woodB.addBox([fx0, fy0 + 0.06, w1 - 0.06], [fx1, fy1 - 0.06, w1 - 0.001], { grain: 'y' });
      const zm = (w0 + w1) / 2;
      woodB.addBox([fx0 + 0.005, fy0 + 0.06, zm - 0.025], [fx1 - 0.005, fy1 - 0.06, zm + 0.025], { grain: 'y' });
      for (const ty of [2.35, 3.95]) woodB.addBox([fx0 + 0.005, ty - 0.025, w0 + 0.06], [fx1 - 0.005, ty + 0.025, w1 - 0.06], { grain: 'z' });
      z = w1;
    }
    plasterB.addBox([x0, 0, z], [x1, H, L + T], { ao: plasterAO, seg: [1, 8, Math.max(1, Math.ceil((L - z) / 0.6))] });
    // Skirting of oak where the wall has no bays.
    const [kx0, kx1] = sx(hw - 0.014, hw);
    const runs = plan.runs.filter((r) => r.side === s).map((r) => [r.z0 - 0.02, r.z1 + 0.02]).sort((a, b) => a[0] - b[0]);
    let kz = 0;
    for (const [r0, r1] of [...runs, [L, L]]) {
      if (r0 > kz + 0.01) woodB.addBox([kx0, 0, kz], [kx1, 0.1, r0], { grain: 'z' });
      kz = r1;
    }
  }

  // The entrance wall with a tall oak double door, and the far wall with a tall window.
  plasterB.addBox([-hw, 0, -T], [hw, H, 0], { ao: plasterAO, seg: [12, 8, 1] });
  woodB.addBox([-0.95, 0, 0], [0.95, 2.75, 0.03], { grain: 'y', ao: () => 0.86 });
  woodB.addBox([-0.003, 0.02, 0.03], [0.003, 2.72, 0.034], { grain: 'y', ao: () => 0.6 });
  for (const [a, b] of [[-1.05, -0.95], [0.95, 1.05]]) woodB.addBox([a, 0, 0], [b, 2.85, 0.05], { grain: 'y' });
  woodB.addBox([-1.05, 2.75, 0], [1.05, 2.85, 0.05], { grain: 'x' });
  for (const x of [-0.12, 0.12]) {
    const h = new THREE.Mesh(new THREE.CylinderGeometry(0.012, 0.012, 0.32, 12), mats.brass);
    h.position.set(x, 1.1, 0.07);
    group.add(h);
  }
  const ew = { x0: -1.9, x1: 1.9, y0: 0.45, y1: 4.95 };
  addPortal([ew.x0, ew.y0, L + T], [ew.x1 - ew.x0, 0, 0], [0, ew.y1 - ew.y0, 0], [0, 0, 1]);
  plasterB.addBox([-hw, 0, L], [hw, ew.y0 - 0.035, L + T], { ao: plasterAO, seg: [10, 2, 1] });
  plasterB.addBox([-hw, ew.y1, L], [hw, H, L + T], { ao: plasterAO, seg: [10, 2, 1] });
  plasterB.addBox([-hw, ew.y0 - 0.035, L], [ew.x0, ew.y1, L + T], { ao: plasterAO, seg: [4, 6, 1] });
  plasterB.addBox([ew.x1, ew.y0 - 0.035, L], [hw, ew.y1, L + T], { ao: plasterAO, seg: [4, 6, 1] });
  woodB.addBox([ew.x0 - 0.03, ew.y0 - 0.035, L - 0.06], [ew.x1 + 0.03, ew.y0, L + T], { grain: 'x' });
  {
    const fz0 = L + 0.2, fz1 = L + 0.26;
    woodB.addBox([ew.x0 + 0.001, ew.y0, fz0], [ew.x1 - 0.001, ew.y0 + 0.06, fz1], { grain: 'x' });
    woodB.addBox([ew.x0 + 0.001, ew.y1 - 0.06, fz0], [ew.x1 - 0.001, ew.y1 - 0.001, fz1], { grain: 'x' });
    woodB.addBox([ew.x0 + 0.001, ew.y0 + 0.06, fz0], [ew.x0 + 0.06, ew.y1 - 0.06, fz1], { grain: 'y' });
    woodB.addBox([ew.x1 - 0.06, ew.y0 + 0.06, fz0], [ew.x1 - 0.001, ew.y1 - 0.06, fz1], { grain: 'y' });
    for (const x of [-0.65, 0.65]) woodB.addBox([x - 0.025, ew.y0 + 0.06, fz0 + 0.005], [x + 0.025, ew.y1 - 0.06, fz1 - 0.005], { grain: 'y' });
    for (const y of [2.35, 3.95]) woodB.addBox([ew.x0 + 0.06, y - 0.025, fz0 + 0.005], [ew.x1 - 0.06, y + 0.025, fz1 - 0.005], { grain: 'x' });
  }

  // The ceiling, with oak beams across the room over each window and each run.
  plasterB.addBox([-hw, H, -T], [hw, H + 0.2, L + T], { seg: [8, 1, Math.ceil(L / 1.2)], ao: () => 0.94 });
  const beams = [...G.windows.map((z) => z + G.window / 2), ...G.slotZ.map((z) => z + G.slotWidth / 2)].sort((a, b) => a - b);
  for (const zb of beams) woodB.addBox([-hw, H - 0.3, zb - 0.1], [hw, H, zb + 0.1], { grain: 'x', ao: (p) => (p.y > H - 0.02 ? 0.8 : 1) });
  // A slim oak cornice along the top of the long walls.
  for (const s of [1, -1]) woodB.addBox(s > 0 ? [hw - 0.06, H - 0.12, 0] : [-hw, H - 0.12, 0], s > 0 ? [hw, H, L] : [-hw + 0.06, H, L], { grain: 'z' });

  // The view out of the windows: sky, trees, and a meadow.
  const viewMat = new THREE.MeshBasicMaterial({ map: viewTexture(), color: new THREE.Color(1.45, 1.45, 1.45) });
  // The view is a picture 8 m outside the windows, with its horizon a little below eye height.
  viewMat.map.repeat.set(Math.max(1, (L + 40) / 30), 1);
  for (const s of [1, -1]) {
    const v = new THREE.Mesh(new THREE.PlaneGeometry(L + 40, 18), viewMat);
    v.rotation.y = s > 0 ? -Math.PI / 2 : Math.PI / 2;
    v.position.set(s * (hw + T + 8), 4.0, L / 2);
    group.add(v);
  }
  const endView = new THREE.Mesh(new THREE.PlaneGeometry(40, 18), viewMat.clone());
  endView.material.map = viewTexture({ seed: 47 });
  endView.material.map.repeat.set(1.3, 1);
  endView.rotation.y = Math.PI;
  endView.position.set(0, 4.0, L + T + 8);
  group.add(endView);

  // --- The runs of bays ---
  const bayTint = (bay) => (bay.info.run.side > 0 ? 0.97 : 0.93);
  for (const pb of plan.bays) {
    const bay = pb.real;
    bay.build(woodB, { tint: bayTint(pb) });
  }
  // A cornice over each run, so that the run reads as one built-in piece.
  for (const run of plan.runs) {
    const s = run.side;
    const [cx0, cx1] = s > 0 ? [hw - D - 0.03, hw] : [-hw, -hw + D + 0.03];
    woodB.addBox([cx0, BAY.height, run.z0 - 0.025], [cx1, BAY.height + 0.07, run.z1 + 0.025], { grain: 'z' });
  }

  const bookSet = new BookSet(plan.placements, { renderer });
  group.add(bookSet.group);
  for (const be of plan.bookends) {
    const e = bookend(mats, 0.14);
    e.position.copy(be.shelf.bay.point(be.x + 0.004, be.shelf.y, -0.08));
    e.rotation.y = Math.atan2(be.shelf.bay.normal.x, be.shelf.bay.normal.z);
    group.add(e);
  }

  // The shelves of the last bays that the books do not need hold a few objects.
  const picker = new PropPicker(books.length + 5);
  const decor = new Decor(mats, picker);
  const used = new Map();
  for (const p of plan.placements) {
    if (!used.has(p.bay)) used.set(p.bay, new Set());
    used.get(p.bay).add(p.shelf.index);
  }
  plan.bays.forEach((pb, k) => {
    const shelves = used.get(pb.real) ?? new Set();
    if (shelves.size < BAY.shelves) decor.dressBay(pb.real, 300 + k * 7, 'full', [...shelves]);
  });
  group.add(decor.build());

  // --- Brass: the label of each section, and the sign of each run ---
  const plates = new PlateBatch();
  for (const l of plan.labels) {
    const bay = l.shelf.bay;
    const p = bay.point(l.x, l.shelf.y - BAY.board / 2, 0.0012);
    plates.add({ w: 0.12, h: 0.0175, ppm: 5000, lines: [l.text], position: p.toArray(), rotationY: Math.atan2(bay.normal.x, bay.normal.z) });
  }
  const signs = [];
  for (const run of plan.runs) {
    const lines = [];
    for (const part of (run.label ?? '').split(' · ')) {
      if (lines.length && (lines.at(-1) + ' · ' + part).length <= 34) lines[lines.length - 1] += ' · ' + part;
      else lines.push(part);
    }
    const w = Math.min(2.4, run.z1 - run.z0 - 0.4), h = 0.32;
    const size = [0.42, 0.3, 0.24][Math.min(3, lines.length) - 1] * h * 900;
    const proxy = plates.add({
      w, h, ppm: 900, lines: lines.slice(0, 3), sizes: lines.slice(0, 3).map(() => size),
      position: [run.side * (hw - 0.012), BAY.height + 0.42, run.z],
      rotationY: run.side > 0 ? -Math.PI / 2 : Math.PI / 2,
      userData: { place: run },
    });
    signs.push(proxy);
  }
  group.add(plates.build());

  // --- Furniture ---
  const props = new THREE.Group();
  const lamps = [];
  const pendants = [];
  // The tables and the chairs are oak, a little darker than the birch of the bays.
  const oakB = new BoxBuilder({ texMetres: 1 });
  for (const t of plan.tables) {
    const res = addReadingTable(oakB, { cx: 0, cz: t.z, length: t.length, seats: 'chairs', props: hasModels() ? props : null, mats, picker, seed: 11 + Math.round(t.z * 10) });
    lamps.push(...res.lamps);
    for (const dz of [-0.28, 0.28]) pendants.push([0, t.z + dz * t.length, H - 0.3]);
    group.add(rug(mats, 3.0, t.length + 1.6, { z: t.z }));
  }
  // Two armchairs turned toward each other and the far window, a side table, a lamp, and a rug.
  const lz = plan.lounge.z;
  const models = hasModels();
  for (const s of [1, -1]) {
    const yaw = -s * (Math.PI / 2 - 0.55);
    if (models) {
      const c = picker.armchair(new THREE.Vector3(s * 1.15, 0, lz), yaw);
      props.add(c);
      if (s > 0) {
        const pil = picker.pillow(new THREE.Vector3(s * 1.15 - 0.05, 0.42, lz - 0.08), yaw, c);
        if (pil) props.add(pil);
      }
    } else {
      const c = armchair(mats);
      c.group.position.set(s * 1.15, 0, lz);
      c.group.rotation.y = yaw;
      props.add(c.group);
    }
  }
  if (models) {
    props.add(picker.sideTable(new THREE.Vector3(0, 0, lz + 0.45)));
    props.add(picker.vessel(new THREE.Vector3(0.06, 0.5, lz + 0.42), 0.2));
    props.add(picker.tableThing(new THREE.Vector3(-0.1, 0.5, lz + 0.5), 0.4));
  } else {
    const st = sideTable(mats);
    st.group.position.set(0, 0, lz + 0.45);
    props.add(st.group);
    const cup = vase(mats, 0.15, mats.ceramic);
    cup.position.set(0.05, 0.552, lz + 0.43);
    props.add(cup);
  }
  const lamp = floorLamp(mats, { light: false, glow: 1.2 });
  lamp.group.position.set(1.55, 0, lz + 0.72);
  lamp.group.rotation.y = 2.6;
  props.add(lamp.group);
  group.add(rug(mats, 3.6, 2.6, { z: lz + 0.15 }));
  // Large plants in the corners by the entrance and by the far window.
  [[hw - 0.5, 0.55], [-hw + 0.5, 0.55], [hw - 0.55, L - 0.6], [-hw + 0.55, L - 0.6]].forEach(([x, z], k) => {
    if (models) props.add(picker.plant(new THREE.Vector3(x, 0, z), k < 2 ? 1.5 : 1.8));
    else {
      const p = plant(mats, k < 2 ? 5.5 : 7.0, 31 + k * 13);
      p.position.set(x, 0, z);
      props.add(p);
    }
  });
  // Large prints: on the long walls by the armchairs, and beside the door.
  const prints = [
    [hw - 0.012, 1.7, L - G.far / 2 + 0.2, -Math.PI / 2, 1.2, 1.55],
    [-hw + 0.012, 1.7, L - G.far / 2 + 0.2, Math.PI / 2, 1.2, 1.55],
    [-2.6, 1.6, 0.012, 0, 0.9, 1.15],
    [2.6, 1.6, 0.012, 0, 0.9, 1.15],
  ];
  for (const [x, y, z, ry, w, h] of prints) {
    const g = framedPrint(mats, w, h);
    g.position.set(x, y, z);
    g.rotation.y = ry;
    g.traverse((o) => { if (o.isMesh) o.castShadow = false; });
    props.add(g);
  }
  const propsMesh = mergeByMaterial(props);
  propsMesh.userData.mergedProps = true;
  group.add(propsMesh);
  addTableLamps(group, mats, lamps);
  addPendants(group, mats, pendants, { y: 2.55, scale: 1.25 });

  const plasterMesh = new THREE.Mesh(plasterB.build(), mats.plaster);
  const woodMesh = new THREE.Mesh(woodB.build(), mats.wood);
  const oakMesh = new THREE.Mesh(oakB.build(), mats.oak);
  for (const m of [plasterMesh, woodMesh, oakMesh]) {
    m.castShadow = true;
    m.receiveShadow = true;
    group.add(m);
  }
  const floorMesh = new THREE.Mesh(floorB.build(), mats.floor);
  floorMesh.receiveShadow = true;
  group.add(floorMesh);

  // Lights: daylight through the windows of the left wall, and a soft fill.
  const sun = new THREE.DirectionalLight(0xfff6ea, 6.5);
  sun.position.set(hw + 16, 15, L * 0.3);
  sun.target.position.set(-2, 0, L * 0.5);
  sun.castShadow = true;
  sun.shadow.mapSize.set(4096, 4096);
  const sc = sun.shadow.camera;
  const ext = Math.max(L, 12) * 0.62 + 2;
  sc.left = -ext; sc.right = ext; sc.top = ext; sc.bottom = -ext; sc.near = 1; sc.far = 80;
  sun.shadow.bias = -0.0003;
  sun.shadow.normalBias = 0.03;
  sun.shadow.radius = 3;
  group.add(sun, sun.target);
  group.add(new THREE.HemisphereLight(0xeef3f8, 0xc9b398, 0.32));

  // --- Glides (src/views.js) ---
  const paths = galleryPaths(plan);
  const viewFor = (i, camPos) => ({ points: paths.book(plan.placements[i], camPos), target: new THREE.Vector3(...bookSet.centres.slice(i * 3, i * 3 + 3)) });
  const viewForRoom = (run, camPos) => paths.run(run, camPos);

  // The baked occlusion of the floor.
  const rect = { x0: -hw, x1: hw, z0: 0, z1: L };
  const floorAO = bakeFloorAO(renderer, group, rect, { floorY: 0, topY: 2.4, texelsPerMetre: 40 });
  applyFloorAO(floorMesh, floorAO, rect);

  return {
    name: 'gallery', plan,
    group, world, bookSet, bays: plan.bays.map((b) => b.real), runs: plan.runs,
    spawn: SPAWN.gallery,
    envProbe: new THREE.Vector3(0, 2.4, L / 2),
    viewFor, viewForRoom,
    signs,
    sun,
    exposure: 1.0,
    envIntensity: 0.8,
    // The luminance of the captured environment of the 3,000-book gallery (src/main.js).
    envTarget: 0.76,
    background: 0xeef1f4,
  };
}
