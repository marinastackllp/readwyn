// The materials of the rooms and the furniture: original, simple, functional designs in pale
// wood, white, wool, linen, ceramic, and brass.

import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { woodTextures, floorTextures, noiseTexture, artAtlas, artSlot } from './textures.js';
import { drawPlate } from './spines.js';
import { assets } from './assets.js';
import { LM, BoxBuilder } from './geometry.js';
import { chair, openBook, bookStack } from './things.js';
import { logProp } from './props.js';

let chairCount = 0;

// The materials with the photo textures of .tools/library3d/ (src/assets.js). The flags in
// `userData` choose the extras of the baked materials (src/look.js): `bevel` rounds the edges of
// boxes, `floor` lays planks, `tintMap` keeps only the pattern of a texture and takes the colour of
// the material.
function photoMaterials(base) {
  const T = assets.textures;
  const set = (name, { rotate = false, normalScale = 0.5 } = {}) => {
    const t = T[name];
    const out = {};
    for (const k of ['map', 'normalMap', 'roughnessMap']) {
      out[k] = rotate ? t[k].clone() : t[k];
      if (rotate) {
        out[k].rotation = Math.PI / 2;
        out[k].center.set(0.5, 0.5);
        out[k].needsUpdate = true;
      }
    }
    out.normalScale = new THREE.Vector2(normalScale, normalScale);
    return out;
  };
  const maple = set('white_maple_veneer', { normalScale: 0.35 });
  const oak = set('white_oak_veneer', { rotate: true, normalScale: 0.4 });
  const floorOak = T.white_oak_veneer;
  const plaster = set('plastered_wall_04', { normalScale: 0.6 });
  const linen = set('rough_linen', { normalScale: 0.8 });
  const wool = set('poly_wool_herringbone', { normalScale: 1.0 });
  const caban = set('caban', { normalScale: 0.8 });
  const m = { ...base };
  // The bays: light white oak, whose grain and figure show from across a room (the maple veneer
  // read as a flat colour). A lighter tint than the tables keeps the pale wood of the design.
  void maple;
  m.wood = new THREE.MeshStandardMaterial({ ...oak, color: new THREE.Color(1.42, 1.34, 1.22), roughness: 0.82, vertexColors: true });
  m.wood.userData.bevel = true;
  m.woodPlain = new THREE.MeshStandardMaterial({ ...oak, color: new THREE.Color(1.42, 1.34, 1.22), roughness: 0.82 });
  m.oak = new THREE.MeshStandardMaterial({ ...oak, color: new THREE.Color(1.28, 1.2, 1.1), roughness: 0.8 });
  m.oak.userData.bevel = true;
  m.floor = new THREE.MeshStandardMaterial({ map: floorOak.map, color: new THREE.Color(1.42, 1.3, 1.16), roughness: 0.42, vertexColors: true });
  m.floor.userData.floor = true;
  m.floorMetres = 1;
  m.plaster = new THREE.MeshStandardMaterial({ ...plaster, color: new THREE.Color(0xf4f2ee), roughness: 0.95, vertexColors: true });
  m.plaster.userData.tintMap = 0.1;
  m.plaster.userData.tintRef = 0.29;
  m.plasterPlain = new THREE.MeshStandardMaterial({ ...plaster, color: new THREE.Color(0xf4f2ee), roughness: 0.95 });
  m.plasterPlain.userData.tintMap = 0.1;
  m.plasterPlain.userData.tintRef = 0.29;
  m.linen = new THREE.MeshStandardMaterial({ ...linen, color: new THREE.Color(0xd8cfbd), roughness: 0.95 });
  m.linen.userData.tintMap = 1;
  m.linen.userData.tintRef = 0.39;
  m.wool = new THREE.MeshStandardMaterial({ ...wool, color: new THREE.Color(0xb9ae9c), roughness: 1, vertexColors: true });
  m.wool.userData.tintMap = 1;
  m.wool.userData.tintRef = 0.19;
  m.fabric = new THREE.MeshStandardMaterial({ ...caban, color: new THREE.Color(0x9da68f), roughness: 1 });
  m.fabric.userData.tintMap = 1;
  m.fabric.userData.tintRef = 0.2;
  // Brass with a soft patina: the roughness and the colour vary a little over the surface.
  const patina = noiseTexture({ base: '#a0a0a0', amount: 70, scale: 24, seed: 41, size: 256 });
  patina.colorSpace = THREE.NoColorSpace;
  m.brass = new THREE.MeshStandardMaterial({ color: 0xc8a15e, metalness: 1, roughness: 0.42, roughnessMap: patina });
  m.brassSatin = new THREE.MeshStandardMaterial({ color: 0xb8975a, metalness: 1, roughness: 0.55, roughnessMap: patina });
  return m;
}

export function makeMaterials() {
  const birch = woodTextures({ light: '#efe4d0', dark: '#dbc7a6', seed: 7, figure: 0.8 });
  const oak = woodTextures({ light: '#dcc29a', dark: '#b8966a', seed: 13, figure: 1.4 });
  const floor = floorTextures();
  const plaster = noiseTexture({ base: '#f5f4f1', amount: 5, scale: 48, seed: 5 });
  const wool = noiseTexture({ base: '#e6dfd2', amount: 22, scale: 160, seed: 9, weave: 90 });
  const linen = noiseTexture({ base: '#d9d2c4', amount: 16, scale: 200, seed: 11, weave: 140 });
  const fabric = noiseTexture({ base: '#a9b29d', amount: 20, scale: 180, seed: 17, weave: 120 });
  for (const t of [plaster, wool, linen, fabric]) t.repeat.set(1, 1);
  const base = {
    wood: new THREE.MeshStandardMaterial({ map: birch.map, roughnessMap: birch.roughnessMap, roughness: 1, vertexColors: true }),
    woodPlain: new THREE.MeshStandardMaterial({ map: birch.map, roughnessMap: birch.roughnessMap, roughness: 1 }),
    oak: new THREE.MeshStandardMaterial({ map: oak.map, roughnessMap: oak.roughnessMap, roughness: 1 }),
    floor: new THREE.MeshStandardMaterial({ map: floor.map, roughnessMap: floor.roughnessMap, roughness: 1, vertexColors: true }),
    floorMetres: floor.metres,
    plaster: new THREE.MeshStandardMaterial({ map: plaster, roughness: 0.92, vertexColors: true }),
    plasterPlain: new THREE.MeshStandardMaterial({ map: plaster, roughness: 0.92 }),
    brass: new THREE.MeshStandardMaterial({ color: 0xc9a25a, metalness: 1, roughness: 0.32 }),
    brassSatin: new THREE.MeshStandardMaterial({ color: 0xbf9a55, metalness: 1, roughness: 0.48 }),
    wool: new THREE.MeshStandardMaterial({ map: wool, roughness: 1 }),
    linen: new THREE.MeshStandardMaterial({ map: linen, roughness: 0.95 }),
    fabric: new THREE.MeshStandardMaterial({ map: fabric, roughness: 0.95 }),
    ceramic: new THREE.MeshStandardMaterial({ color: 0xe9e4da, roughness: 0.35 }),
    glaze: new THREE.MeshStandardMaterial({ color: 0x6f8f8a, roughness: 0.22 }),
    terracotta: new THREE.MeshStandardMaterial({ color: 0xc7825a, roughness: 0.85 }),
    leaf: new THREE.MeshStandardMaterial({ color: 0x3f6b3a, roughness: 0.6, side: THREE.DoubleSide }),
    soil: new THREE.MeshStandardMaterial({ color: 0x3b2c20, roughness: 1 }),
    black: new THREE.MeshStandardMaterial({ color: 0x2b2c2e, roughness: 0.55, metalness: 0.3 }),
    print: new THREE.MeshStandardMaterial({ map: artAtlas(), roughness: 0.9 }),
    shade: new THREE.MeshStandardMaterial({ color: 0xf3ead8, roughness: 0.9, side: THREE.DoubleSide, emissive: 0xffd9a0, emissiveIntensity: 0.0 }),
    white: new THREE.MeshStandardMaterial({ color: 0xf4f2ee, roughness: 0.85 }),
  };
  // Painted wood (skirting boards, radiators, wall plates): a warm white with a satin sheen.
  base.paint = new THREE.MeshStandardMaterial({ color: 0xf1efe9, roughness: 0.42, vertexColors: true });
  base.paint.userData.bevel = true;
  base.paintPlain = new THREE.MeshStandardMaterial({ color: 0xf1efe9, roughness: 0.38, side: THREE.DoubleSide });
  base.dark = new THREE.MeshStandardMaterial({ color: 0x3a3936, roughness: 0.6 });
  return assets.ok ? photoMaterials(base) : base;
}

// A small seeded random generator (for the chairs and the things on a table).
function makeRngLocal(seed) {
  let a = (seed * 2654435761) >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// Registers a lamp for the bake at dusk (src/gi.js): at `p` (world space), or at `local` in the
// frame of `obj`. `c` is the intensity, `down` a lamp whose shade sends its light downward.
export function addLamp(lamp) {
  LM.lamps?.push(lamp);
}

// Registers the glow of a lamp: lit at dusk, a dull shade in daylight (src/look.js).
export function addGlow(material, on, off = new THREE.Color(0.75, 0.72, 0.66)) {
  LM.glows?.push({ material, on: on.clone(), off });
}

function mesh(geo, mat, { cast = true, receive = true } = {}) {
  const m = new THREE.Mesh(geo, mat);
  m.castShadow = cast;
  m.receiveShadow = receive;
  return m;
}

function box(w, h, d, mat, x, y, z) {
  const m = mesh(new THREE.BoxGeometry(w, h, d), mat);
  m.position.set(x, y, z);
  return m;
}

// A tapered round leg from the floor up to `height`.
function leg(mat, x, z, height, top = 0.022, bottom = 0.014, tilt = [0, 0]) {
  const m = mesh(new THREE.CylinderGeometry(top, bottom, height, 16), mat);
  m.position.set(x, height / 2, z);
  m.rotation.set(tilt[0], 0, tilt[1]);
  return m;
}

// A lounge chair: a wide oak frame with flat arms, a low seat cushion, and a tilted back cushion.
// Faces +z. Returns the group and its footprint (half sizes) for collision.
export function armchair(mats) {
  const g = new THREE.Group();
  const W = 0.78, D = 0.78, seatH = 0.38;
  // Legs, splayed a little.
  for (const [sx, sz] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
    g.add(leg(mats.oak, sx * (W / 2 - 0.05), sz * (D / 2 - 0.06), 0.3, 0.02, 0.014, [sz * 0.06, -sx * 0.06]));
  }
  // The seat frame and the arms.
  g.add(box(W, 0.04, D - 0.04, mats.oak, 0, 0.3, 0));
  for (const sx of [-1, 1]) {
    g.add(box(0.07, 0.025, D, mats.oak, sx * (W / 2 - 0.035), 0.6, 0.02));
    g.add(box(0.035, 0.3, 0.035, mats.oak, sx * (W / 2 - 0.035), 0.45, D / 2 - 0.05));
    g.add(box(0.035, 0.3, 0.035, mats.oak, sx * (W / 2 - 0.035), 0.45, -D / 2 + 0.08));
  }
  // Cushions.
  const seat = mesh(new RoundedBoxGeometry(W - 0.16, 0.13, D - 0.12, 4, 0.05), mats.fabric);
  seat.position.set(0, seatH, 0.03);
  g.add(seat);
  const back = mesh(new RoundedBoxGeometry(W - 0.16, 0.5, 0.12, 4, 0.05), mats.fabric);
  back.position.set(0, 0.66, -D / 2 + 0.1);
  back.rotation.x = -0.24;
  g.add(back);
  // The back frame.
  const frame = box(W - 0.12, 0.035, 0.03, mats.oak, 0, 0.88, -D / 2 + 0.03);
  frame.rotation.x = -0.24;
  g.add(frame);
  const pillow = mesh(new RoundedBoxGeometry(0.38, 0.26, 0.1, 4, 0.045), mats.linen);
  pillow.position.set(0.12, 0.58, -0.2);
  pillow.rotation.set(-0.3, 0.2, 0.05);
  g.add(pillow);
  return { group: g, half: [W / 2, D / 2] };
}

// A floor lamp: a weighted brass base, a slim stem, an arm, and a linen shade with a warm bulb.
export function floorLamp(mats, { light: withLight = true, glow = 0 } = {}) {
  const g = new THREE.Group();
  const base = mesh(new THREE.CylinderGeometry(0.15, 0.16, 0.025, 40), mats.brassSatin);
  base.position.y = 0.0125;
  g.add(base);
  const stem = mesh(new THREE.CylinderGeometry(0.009, 0.009, 1.38, 12), mats.brass);
  stem.position.y = 0.69;
  g.add(stem);
  const arm = mesh(new THREE.CylinderGeometry(0.008, 0.008, 0.42, 12), mats.brass);
  arm.rotation.z = Math.PI / 2 - 0.25;
  arm.position.set(0.2, 1.42, 0);
  g.add(arm);
  const shadeMat = glow ? mats.shade.clone() : mats.shade;
  if (glow) shadeMat.emissiveIntensity = glow;
  const shade = mesh(new THREE.CylinderGeometry(0.1, 0.19, 0.2, 40, 1, true), shadeMat, { cast: true, receive: false });
  shade.position.set(0.42, 1.43, 0);
  g.add(shade);
  const bulbMat = new THREE.MeshBasicMaterial({ color: new THREE.Color(2.2, 2.0, 1.7) });
  addGlow(bulbMat, bulbMat.color);
  const bulb = mesh(new THREE.SphereGeometry(0.035, 16, 12), bulbMat, { cast: false });
  bulb.position.set(0.42, 1.42, 0);
  g.add(bulb);
  addLamp({ obj: g, local: [0.42, 1.4, 0], r: 0.05, c: [2.6, 2.0, 1.35], down: false });
  let light = null;
  if (withLight) {
    light = new THREE.PointLight(0xffe3c2, 2.2, 6, 2);
    light.position.set(0.42, 1.36, 0);
    g.add(light);
  }
  return { group: g, light, half: [0.16, 0.16] };
}

// A small round side table with a lower shelf.
export function sideTable(mats) {
  const g = new THREE.Group();
  const top = mesh(new THREE.CylinderGeometry(0.24, 0.24, 0.024, 48), mats.oak);
  top.position.y = 0.54;
  g.add(top);
  const shelf = mesh(new THREE.CylinderGeometry(0.17, 0.17, 0.018, 40), mats.oak);
  shelf.position.y = 0.2;
  g.add(shelf);
  for (let i = 0; i < 3; i++) {
    const a = (i / 3) * Math.PI * 2;
    g.add(leg(mats.oak, Math.cos(a) * 0.16, Math.sin(a) * 0.16, 0.53, 0.016, 0.012));
  }
  return { group: g, radius: 0.25 };
}

// A ceramic vase turned on a profile.
export function vase(mats, height = 0.22, mat = null) {
  const pts = [];
  const prof = [[0, 0], [0.04, 0], [0.055, 0.02], [0.06, 0.06], [0.05, 0.13], [0.028, 0.18], [0.024, 0.21], [0.03, 0.22]];
  for (const [r, y] of prof) pts.push(new THREE.Vector2(r * (height / 0.22), y * (height / 0.22)));
  return mesh(new THREE.LatheGeometry(pts, 40), mat ?? mats.glaze);
}

// A potted plant: a ceramic pot and a cluster of long leaves.
// `lean` makes a plant of fewer triangles, for a large hall with many plants.
export function plant(mats, scale = 1, seed = 1, { lean = false } = {}) {
  const g = new THREE.Group();
  const pot = mesh(new THREE.CylinderGeometry(0.075 * scale, 0.06 * scale, 0.12 * scale, lean ? 20 : 32), mats.ceramic);
  pot.position.y = 0.06 * scale;
  g.add(pot);
  const soil = mesh(new THREE.CylinderGeometry(0.07 * scale, 0.07 * scale, 0.01, 24), mats.soil, { cast: false });
  soil.position.y = 0.115 * scale;
  g.add(soil);
  const leafGeo = lean ? new THREE.SphereGeometry(1, 8, 5) : new THREE.SphereGeometry(1, 12, 8);
  let s = seed;
  const rnd = () => ((s = (s * 16807) % 2147483647) / 2147483647);
  for (let i = 0; i < 14; i++) {
    const a = (i / 14) * Math.PI * 2 + rnd();
    const tilt = 0.35 + rnd() * 0.7;
    const len = (0.09 + rnd() * 0.07) * scale;
    const leaf = mesh(leafGeo, mats.leaf);
    leaf.scale.set(0.022 * scale, len, 0.004);
    const pivot = new THREE.Group();
    pivot.position.y = 0.12 * scale;
    pivot.rotation.set(0, a, tilt);
    leaf.position.y = len * 0.9;
    pivot.add(leaf);
    g.add(pivot);
  }
  return g;
}

// A plane that shows the next artwork of the atlas (src/textures.js).
export function slotPlane(w, h, slot = null) {
  const g = new THREE.PlaneGeometry(w, h);
  const [u0, v0, u1, v1] = artSlot(slot);
  const uv = g.attributes.uv;
  for (let i = 0; i < uv.count; i++) uv.setXY(i, u0 + (u1 - u0) * uv.getX(i), v0 + (v1 - v0) * uv.getY(i));
  return g;
}

// A framed print that leans on the back of a shelf.
export function framedPrint(mats, w = 0.2, h = 0.26) {
  const g = new THREE.Group();
  const t = 0.018;
  g.add(box(w, t, 0.02, mats.oak, 0, h / 2 - t / 2, 0));
  g.add(box(w, t, 0.02, mats.oak, 0, -h / 2 + t / 2, 0));
  g.add(box(t, h, 0.02, mats.oak, -w / 2 + t / 2, 0, 0));
  g.add(box(t, h, 0.02, mats.oak, w / 2 - t / 2, 0, 0));
  const mat = box(w - 2 * t, h - 2 * t, 0.004, mats.white, 0, 0, -0.004);
  g.add(mat);
  const art = mesh(slotPlane(w - 2 * t - 0.04, h - 2 * t - 0.05), mats.print, { cast: false });
  art.position.z = -0.0015;
  g.add(art);
  return g;
}

// A brass bookend: an upright plate on a base that slides under the books.
export function bookend(mats, height = 0.14) {
  const g = new THREE.Group();
  g.add(box(0.004, height, 0.11, mats.black, 0, height / 2, 0));
  g.add(box(0.1, 0.002, 0.11, mats.black, -0.05, 0.001, 0));
  return g;
}

// A linen storage box for the lowest shelf.
export function storageBox(mats, w = 0.38, h = 0.22, d = 0.27) {
  const g = new THREE.Group();
  const b = mesh(new RoundedBoxGeometry(w, h, d, 2, 0.008), mats.linen);
  b.position.y = h / 2;
  g.add(b);
  const handle = box(0.08, 0.018, 0.004, mats.oak, 0, h * 0.72, d / 2 + 0.002);
  g.add(handle);
  return g;
}

// A brass plate with engraved text, as a mesh of the given size in metres.
export function brassPlate(lines, w, h, { pxPerMetre = 2400, sizes = null } = {}) {
  const c = document.createElement('canvas');
  c.width = Math.round(w * pxPerMetre);
  c.height = Math.round(h * pxPerMetre);
  const ctx = c.getContext('2d');
  drawPlate(ctx, 0, 0, c.width, c.height, lines, { sizes: sizes ?? [c.height * 0.52] });
  const tex = new THREE.CanvasTexture(c);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 8;
  const m = mesh(new THREE.PlaneGeometry(w, h), new THREE.MeshStandardMaterial({ map: tex, metalness: 0.85, roughness: 0.38 }), { cast: false });
  return m;
}

// A low wool rug. It is a box of src/geometry.js, so that the bake gives it a light map: the
// shadows of the furniture on it. Add it to the scene group, not to a group that merges.
// The rug lies at (x, y, z) in world space, turned by `rotY` (0 or a quarter turn).
export function rug(mats, w, d, { x = 0, y = 0, z = 0, rotY = 0 } = {}) {
  if (Math.abs(Math.sin(rotY)) > 0.5) [w, d] = [d, w];
  const b = new BoxBuilder({ texMetres: 0.5 });
  b.addBox([x - w / 2, y, z - d / 2], [x + w / 2, y + 0.008, z + d / 2], { grain: 'x', seg: [Math.ceil(w / 0.5), 1, Math.ceil(d / 0.5)] });
  const m = mesh(b.build(), mats.wool, { cast: false });
  m.userData.rug = true;
  return m;
}

// A long reading table of oak with benches or chairs on both sides, built into a BoxBuilder.
// `alongX` turns it to run along x; `y` is the height of the floor. Returns the positions of its
// table lamps and its floor rectangle [x0, z0, x1, z1] (with the seats) for collision.
// With `props` (a group) and `mats`, the chairs are detailed oak chairs (src/things.js), pulled
// out a little and turned at random, and the table holds open books, stacks, and small things
// (with `picker`, src/props.js).
export function addReadingTable(builder, { cx, cz, length, alongX = false, seats = 'benches', y = 0, props = null, mats = null, picker = null, seed = 1 }) {
  const L = length / 2;
  const bx = (u0, y0, v0, u1, y1, v1, grain) => (alongX
    ? builder.addBox([cx + v0, y + y0, cz + u0], [cx + v1, y + y1, cz + u1], { grain: grain === 'v' ? 'x' : grain })
    : builder.addBox([cx + u0, y + y0, cz + v0], [cx + u1, y + y1, cz + v1], { grain: grain === 'v' ? 'z' : grain }));
  bx(-0.5, 0.72, -L, 0.5, 0.76, L, 'v');
  for (const dv of [-(L - 0.15), L - 0.15]) bx(-0.42, 0, dv - 0.04, 0.42, 0.72, dv + 0.04, 'y');
  if (seats === 'benches') {
    for (const bu of [-0.85, 0.85]) {
      bx(bu - 0.17, 0.42, -(L - 0.2), bu + 0.17, 0.46, L - 0.2, 'v');
      for (const dv of [-(L - 0.4), L - 0.4]) bx(bu - 0.14, 0, dv - 0.03, bu + 0.14, 0.42, dv + 0.03, 'y');
    }
  } else if (props && mats) {
    const rng = makeRngLocal(seed);
    const n = Math.max(2, Math.floor(length / 0.75));
    for (const side of [-1, 1]) {
      for (let k = 0; k < n; k++) {
        const v = -L + (length * (k + 0.5)) / n + rng() * 0.08 - 0.04;
        const u = side * (0.62 + rng() * 0.14);
        const c = chair(mats.oak);
        // Each chair gets one of 12 turns (0.04 rad apart, in a jumping order) and one of 4 sizes
        // (2 % apart): 48 chairs in a row before a turn and a size come again, so that no two
        // chairs of a view stand the same way.
        const q = chairCount++;
        const yaw = (alongX ? (side < 0 ? 0 : Math.PI) : -side * Math.PI / 2) + (((q * 5) % 12) / 11 - 0.5) * 0.44;
        c.scale.setScalar(1 + ((Math.floor(q / 12) % 4) / 3 - 0.5) * 0.06);
        c.position.set(alongX ? cx + v : cx + u, y, alongX ? cz + u : cz + v);
        c.rotation.y = yaw;
        props.add(c);
        logProp(c, 'chair');
      }
    }
  } else {
    // Oak chairs, pulled out a little: a seat, four legs, two back posts, and a curved back rail.
    const n = Math.max(2, Math.floor(length / 0.75));
    for (const side of [-1, 1]) {
      for (let k = 0; k < n; k++) {
        const v = -L + (length * (k + 0.5)) / n + (k % 2 ? 0.03 : -0.02);
        const u = side * (0.7 + (k % 3) * 0.025);
        const back = u + side * 0.2;
        bx(u - 0.2, 0.43, v - 0.21, u + 0.2, 0.46, v + 0.21, 'v');
        for (const du of [-0.17, 0.17]) for (const dv of [-0.18, 0.18]) bx(u + du - 0.017, 0, v + dv - 0.017, u + du + 0.017, 0.43, v + dv + 0.017, 'y');
        for (const dv of [-0.18, 0.18]) bx(back - 0.018, 0.46, v + dv - 0.018, back + 0.018, 0.86, v + dv + 0.018, 'y');
        bx(back - 0.02, 0.74, v - 0.2, back + 0.02, 0.84, v + 0.2, 'v');
      }
    }
  }
  // Things on the table, between the lamps: open books, stacks, and small things.
  if (props) {
    const rng = makeRngLocal(seed + 101);
    const slots = Math.max(2, Math.round(length / 1.1));
    for (let k = 0; k < slots; k++) {
      if (rng() < 0.25) continue;
      const v = -L + (length * (k + rng() * 0.6 + 0.2)) / slots;
      const u = (rng() < 0.5 ? -1 : 1) * (0.18 + rng() * 0.14);
      const at = new THREE.Vector3(alongX ? cx + v : cx + u, y + 0.76, alongX ? cz + u : cz + v);
      const r = rng();
      const yaw = (alongX ? 0 : Math.PI / 2) + (u > 0 ? Math.PI : 0) + (rng() - 0.5) * 0.6;
      let obj;
      let own = null;
      if (r < 0.4) { obj = openBook(seed * 13 + k); own = ['openBook', seed * 13 + k]; }
      else if (r < 0.7) { obj = bookStack(seed * 17 + k); own = ['bookStack', seed * 17 + k]; }
      else if (picker) obj = picker.tableThing(at, yaw);
      if (obj && own) {
        obj.position.copy(at);
        obj.rotation.y = yaw;
        logProp(obj, own[0], { variant: own[1] });
      }
      if (obj) props.add(obj);
    }
  }
  const lamps = [];
  const n = Math.max(2, Math.round(length / 1.1));
  for (let k = 0; k < n; k++) {
    const v = -L + (length * (k + 0.5)) / n;
    lamps.push(alongX ? [cx + v, y + 0.77, cz] : [cx, y + 0.77, cz + v]);
  }
  const half = 1.04;
  const rect = alongX ? [cx - L - 0.02, cz - half, cx + L + 0.02, cz + half] : [cx - half, cz - L - 0.02, cx + half, cz + L + 0.02];
  return { lamps, rect };
}

const at = (x, y, z, sx = 1, sy = 1, sz = 1) => new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), new THREE.Quaternion(), new THREE.Vector3(sx, sy, sz));

function instanced(group, geo, mat, list, cast = true) {
  if (!list.length) return;
  const im = new THREE.InstancedMesh(geo, mat, list.length);
  list.forEach((m, i) => im.setMatrixAt(i, m));
  im.castShadow = cast;
  im.receiveShadow = true;
  group.add(im);
}

const brassShade = new THREE.MeshStandardMaterial({ color: 0xc9a25a, metalness: 1, roughness: 0.35, side: THREE.DoubleSide });

// Brass table lamps at [x, y, z]: a base, a stem, a shade, and the glow under it. Instanced.
export function addTableLamps(group, mats, lamps) {
  instanced(group, new THREE.CylinderGeometry(0.07, 0.08, 0.02, 24), mats.brassSatin, lamps.map(([x, y, z]) => at(x, y, z)));
  instanced(group, new THREE.CylinderGeometry(0.008, 0.008, 0.36, 10), mats.brass, lamps.map(([x, y, z]) => at(x, y + 0.17, z)));
  instanced(group, new THREE.CylinderGeometry(0.035, 0.085, 0.09, 32, 1, true), brassShade, lamps.map(([x, y, z]) => at(x, y + 0.33, z)));
  const glow = new THREE.CircleGeometry(0.075, 24);
  glow.rotateX(Math.PI / 2);
  const glowMat = new THREE.MeshBasicMaterial({ color: new THREE.Color(2.4, 1.9, 1.3), side: THREE.DoubleSide });
  addGlow(glowMat, glowMat.color);
  instanced(group, glow, glowMat, lamps.map(([x, y, z]) => at(x, y + 0.29, z)), false);
  for (const [x, y, z] of lamps) addLamp({ p: [x, y + 0.31, z], r: 0.03, c: [0.9, 0.7, 0.45], down: true });
}

// Brass pendants at [x, z, ceilingY]: a cord from the ceiling, a shade, and the glow. Instanced.
// `y` is the height of the shade; `scale` sizes the shade.
// A pendant may give its own shade height as a fourth value.
export function addPendants(group, mats, pendants, { y = 2.45, scale = 1 } = {}) {
  const yy = (p) => p[3] ?? y;
  instanced(group, new THREE.CylinderGeometry(0.003, 0.003, 1, 6), mats.black, pendants.map((p) => at(p[0], (yy(p) + p[2]) / 2, p[1], 1, p[2] - yy(p), 1)), false);
  instanced(group, new THREE.CylinderGeometry(0.06, 0.2, 0.17, 32, 1, true), brassShade, pendants.map((p) => at(p[0], yy(p), p[1], scale, scale, scale)));
  const glow = new THREE.CircleGeometry(0.19, 24);
  glow.rotateX(Math.PI / 2);
  const glowMat = new THREE.MeshBasicMaterial({ color: new THREE.Color(2.6, 2.1, 1.5), side: THREE.DoubleSide });
  addGlow(glowMat, glowMat.color);
  instanced(group, glow, glowMat, pendants.map((p) => at(p[0], yy(p) - 0.075 * scale, p[1], scale, 1, scale)), false);
  for (const p of pendants) addLamp({ p: [p[0], yy(p) - 0.03 * scale, p[1]], r: 0.05 * scale, c: [4.5, 3.4, 2.2], down: true });
}

// Brass balusters at [x, y, z] (the foot of each), `height` tall. Instanced.
export function addBalusters(group, mats, feet, height) {
  instanced(group, new THREE.CylinderGeometry(0.01, 0.01, height, 5, 1, true), mats.brass, feet.map(([x, y, z]) => at(x, y + height / 2, z)), false);
}
