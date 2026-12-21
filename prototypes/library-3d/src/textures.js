// Procedural textures for the rooms: pale wood, oak floor planks, plaster, wool, and linen.
// They are drawn once on canvases; nothing is downloaded.

import * as THREE from 'three';
import { makeRng } from './rng.js';

function makeNoise(seed) {
  const rng = makeRng(seed);
  const size = 256;
  const table = new Float32Array(size * size);
  for (let i = 0; i < table.length; i++) table[i] = rng.next();
  const at = (x, y) => table[((y & 255) << 8) | (x & 255)];
  const smooth = (t) => t * t * (3 - 2 * t);
  const noise = (x, y) => {
    const xi = Math.floor(x), yi = Math.floor(y);
    const xf = smooth(x - xi), yf = smooth(y - yi);
    const a = at(xi, yi), b = at(xi + 1, yi), c = at(xi, yi + 1), d = at(xi + 1, yi + 1);
    return a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf;
  };
  noise.fbm = (x, y, octaves = 4) => {
    let v = 0, amp = 0.5, f = 1;
    for (let i = 0; i < octaves; i++) {
      v += amp * noise(x * f, y * f);
      f *= 2;
      amp *= 0.5;
    }
    return v;
  };
  return noise;
}

function hexRgb(hex) {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function canvasTexture(canvas, { srgb = true, repeat = true } = {}) {
  const t = new THREE.CanvasTexture(canvas);
  if (srgb) t.colorSpace = THREE.SRGBColorSpace;
  if (repeat) t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.anisotropy = 8;
  t.needsUpdate = true;
  return t;
}

function makeCanvas(w, h) {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  return c;
}

// Wood with the grain along u. `light` and `dark` are the two tones of the grain.
// Also returns a roughness map from the same grain.
export function woodTextures({ light = '#e3cfab', dark = '#c9ac80', seed = 7, size = 1024, figure = 1 } = {}) {
  const noise = makeNoise(seed);
  const c = makeCanvas(size, size);
  const r = makeCanvas(size, size);
  const ctx = c.getContext('2d');
  const rctx = r.getContext('2d');
  const img = ctx.createImageData(size, size);
  const rim = rctx.createImageData(size, size);
  const L = hexRgb(light), D = hexRgb(dark);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const u = x / size, v = y / size;
      // Long grain lines, bent by low-frequency noise. The bending wraps in u so the texture tiles.
      const warp = noise.fbm(u * 3 + 11, v * 6, 3) * 3.0 * figure;
      const lines = Math.sin((v * 96 + warp) * Math.PI * 2) * 0.5 + 0.5;
      const fine = noise(u * 220, v * 900) * 0.5 + noise(u * 40, v * 400) * 0.5;
      let t = Math.pow(lines, 4) * 0.32 * figure + fine * 0.3 + noise.fbm(u * 2, v * 3, 2) * 0.28;
      t = Math.min(1, Math.max(0, t));
      const i = (y * size + x) * 4;
      img.data[i] = L[0] + (D[0] - L[0]) * t;
      img.data[i + 1] = L[1] + (D[1] - L[1]) * t;
      img.data[i + 2] = L[2] + (D[2] - L[2]) * t;
      img.data[i + 3] = 255;
      const rough = 150 + t * 60 + (fine - 0.5) * 30;
      rim.data[i] = rim.data[i + 1] = rim.data[i + 2] = rough;
      rim.data[i + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);
  rctx.putImageData(rim, 0, 0);
  return { map: canvasTexture(c), roughnessMap: canvasTexture(r, { srgb: false }) };
}

// Oak floor planks, 0.19 m wide. The texture covers 4 m x 4 m.
export function floorTextures({ seed = 21, size = 2048 } = {}) {
  const noise = makeNoise(seed);
  const rng = makeRng(seed);
  const c = makeCanvas(size, size);
  const r = makeCanvas(size, size);
  const ctx = c.getContext('2d');
  const rctx = r.getContext('2d');
  const img = ctx.createImageData(size, size);
  const rim = rctx.createImageData(size, size);
  const metres = 4;
  const plankW = 0.19, rows = Math.round(metres / plankW);
  const rowPx = size / rows;
  // Each row has its own joints and tones.
  const rowsInfo = [];
  for (let k = 0; k < rows; k++) {
    const joints = [];
    let x = rng.range(-1.5, 0);
    while (x < metres) {
      joints.push({ x, tone: rng.range(-1, 1), seed: rng.next() * 100 });
      x += rng.range(1.2, 2.4);
    }
    rowsInfo.push(joints);
  }
  const base = hexRgb('#d2b48a');
  const deep = hexRgb('#b08c5f');
  for (let y = 0; y < size; y++) {
    const row = Math.floor(y / rowPx);
    const inRow = (y % rowPx) / rowPx;
    const joints = rowsInfo[row];
    for (let x = 0; x < size; x++) {
      const xm = (x / size) * metres;
      let j = joints[0];
      for (const jj of joints) if (jj.x <= xm) j = jj;
      const edgeY = Math.min(inRow, 1 - inRow) * plankW * 1000; // mm to the plank edge
      const edgeX = (xm - j.x) * 1000;
      const gap = edgeY < 0.8 || edgeX < 0.8 ? 1 : 0;
      const warp = noise.fbm(xm * 0.7 + j.seed, inRow * 1.5 + row * 3.1, 3) * 2.5;
      const lines = Math.sin((inRow * 7 + warp) * Math.PI * 2) * 0.5 + 0.5;
      const fine = noise(xm * 60 + j.seed, y * 0.5);
      let t = 0.35 + j.tone * 0.12 + Math.pow(lines, 4) * 0.3 + (fine - 0.5) * 0.25;
      t = Math.min(1, Math.max(0, t));
      const i = (y * size + x) * 4;
      const shade = gap ? 0.55 : 1;
      img.data[i] = (base[0] + (deep[0] - base[0]) * t) * shade;
      img.data[i + 1] = (base[1] + (deep[1] - base[1]) * t) * shade;
      img.data[i + 2] = (base[2] + (deep[2] - base[2]) * t) * shade;
      img.data[i + 3] = 255;
      const rough = gap ? 255 : 120 + t * 70 + (fine - 0.5) * 30;
      rim.data[i] = rim.data[i + 1] = rim.data[i + 2] = rough;
      rim.data[i + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);
  rctx.putImageData(rim, 0, 0);
  return { map: canvasTexture(c), roughnessMap: canvasTexture(r, { srgb: false }), metres };
}

// A soft noise for plaster, wool, and linen. `scale` is the number of noise cells across the texture.
export function noiseTexture({ base = '#f3f1ec', amount = 10, scale = 64, seed = 3, size = 512, weave = 0 } = {}) {
  const noise = makeNoise(seed);
  const c = makeCanvas(size, size);
  const ctx = c.getContext('2d');
  const img = ctx.createImageData(size, size);
  const B = hexRgb(base);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const u = (x / size) * scale, v = (y / size) * scale;
      let n = noise.fbm(u, v, 4) - 0.5;
      if (weave) {
        const wx = Math.sin((x / size) * Math.PI * 2 * weave), wy = Math.sin((y / size) * Math.PI * 2 * weave);
        n += (wx * wy) * 0.25 + (noise(x * 0.9, y * 0.2) - 0.5) * 0.3;
      }
      const i = (y * size + x) * 4;
      img.data[i] = B[0] + n * amount;
      img.data[i + 1] = B[1] + n * amount;
      img.data[i + 2] = B[2] + n * amount;
      img.data[i + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);
  return canvasTexture(c);
}

// The sky outside the windows: a soft gradient from a pale horizon to a light blue.
export function skyTexture() {
  const c = makeCanvas(16, 256);
  const ctx = c.getContext('2d');
  const g = ctx.createLinearGradient(0, 0, 0, 256);
  g.addColorStop(0, '#9fc2e6');
  g.addColorStop(0.6, '#d6e6f2');
  g.addColorStop(1, '#f4f1ea');
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, 16, 256);
  const t = canvasTexture(c, { repeat: false });
  // With the bake, src/look.js replaces the planes that show it by the window view.
  t.userData.isSky = true;
  return t;
}

// An original abstract print for the frame on the shelf: soft shapes in muted Nordic colours.
export function printTexture() {
  const c = makeCanvas(384, 512);
  const ctx = c.getContext('2d');
  ctx.fillStyle = '#f2ede3';
  ctx.fillRect(0, 0, 384, 512);
  ctx.fillStyle = '#d9a46c';
  ctx.beginPath();
  ctx.arc(192, 210, 96, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = '#5f7a72';
  ctx.fillRect(60, 300, 264, 120);
  ctx.fillStyle = '#2f3b45';
  ctx.beginPath();
  ctx.moveTo(60, 420);
  ctx.quadraticCurveTo(192, 330, 324, 420);
  ctx.fill();
  return canvasTexture(c, { repeat: false });
}

// The view out of a window: sky with soft clouds, a line of birches and spruces, and a meadow.
// Original and procedural. The horizon is at `horizon` of the height from the bottom. The
// texture repeats along u.
export function viewTexture({ seed = 31, width = 2048, height = 768, horizon = 0.3 } = {}) {
  const c = makeCanvas(width, height);
  const ctx = c.getContext('2d');
  const rng = makeRng(seed);
  const hy = height * (1 - horizon);
  const sky = ctx.createLinearGradient(0, 0, 0, hy);
  sky.addColorStop(0, '#8fb6dd');
  sky.addColorStop(0.55, '#c4daec');
  sky.addColorStop(1, '#eef0ea');
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, width, hy + 2);
  // Soft clouds.
  for (let i = 0; i < 26; i++) {
    const x = rng.range(0, width), y = rng.range(height * 0.05, hy * 0.6), r = rng.range(40, 120);
    const g = ctx.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, 'rgba(255,255,255,0.55)');
    g.addColorStop(1, 'rgba(255,255,255,0)');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.ellipse(x, y, r * 1.8, r * 0.6, 0, 0, Math.PI * 2);
    ctx.fill();
  }
  // Far hills in blue-grey.
  ctx.fillStyle = '#a9b8b9';
  ctx.beginPath();
  ctx.moveTo(0, hy);
  for (let x = 0; x <= width; x += 16) ctx.lineTo(x, hy - 30 - 22 * Math.sin((x / width) * Math.PI * 4 + 1) - 12 * Math.sin((x / width) * Math.PI * 10));
  ctx.lineTo(width, hy);
  ctx.fill();
  // The meadow.
  const meadow = ctx.createLinearGradient(0, hy, 0, height);
  meadow.addColorStop(0, '#b3bb98');
  meadow.addColorStop(1, '#9aa57c');
  ctx.fillStyle = meadow;
  ctx.fillRect(0, hy, width, height - hy);
  // Trees: spruces (dark cones) and birches (white trunks, light crowns), back to front. The far
  // rows are paler, as in a hazy distance.
  const tree = (x, base, s, kind, haze) => {
    const l = (v) => v + (88 - v) * haze;
    if (kind === 'spruce') {
      ctx.fillStyle = `hsl(${rng.range(130, 150)}, ${rng.range(10, 18) * (1 - haze)}%, ${l(rng.range(28, 36))}%)`;
      for (let k = 0; k < 5; k++) {
        const y0 = base - s * (0.15 + k * 0.17), w = s * (0.28 - k * 0.05);
        ctx.beginPath();
        ctx.moveTo(x - w, y0 + s * 0.12);
        ctx.lineTo(x, y0 - s * 0.25);
        ctx.lineTo(x + w, y0 + s * 0.12);
        ctx.fill();
      }
    } else {
      ctx.strokeStyle = `hsl(40, 10%, ${l(86)}%)`;
      ctx.lineWidth = Math.max(1.5, s * 0.025);
      ctx.beginPath();
      ctx.moveTo(x, base);
      ctx.lineTo(x + rng.range(-3, 3), base - s * 0.85);
      ctx.stroke();
      for (let k = 0; k < 16; k++) {
        const cx = x + rng.range(-0.2, 0.2) * s, cy = base - s * rng.range(0.45, 0.95), r = s * rng.range(0.06, 0.13);
        ctx.fillStyle = `hsla(${rng.range(65, 90)}, ${rng.range(14, 26) * (1 - haze)}%, ${l(rng.range(50, 60))}%, 0.8)`;
        ctx.beginPath();
        ctx.arc(cx, cy, r, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  };
  for (const [scale, count, dy, haze] of [[0.3, 90, -4, 0.55], [0.42, 60, 6, 0.35], [0.55, 34, 18, 0.18]]) {
    for (let i = 0; i < count; i++) {
      const x = rng.range(0, width);
      const s = height * 0.42 * scale * rng.range(0.75, 1.15);
      tree(x, hy + dy * scale, s, rng.chance(0.5) ? 'spruce' : 'birch', haze);
    }
  }
  const t = canvasTexture(c, { repeat: true });
  t.userData.isSky = true;
  return t;
}

// --- Original artworks for the prints ---
// One atlas of 30 abstract compositions, each drawn from a seed in one of six styles: colour
// fields, cut-paper shapes, layered hills, botanical lines, arcs, and ink washes. Each print of a
// scene takes its own slot, so that no view shows the same artwork twice. They are generated
// here; they copy no real artwork.
const ART = { cols: 6, rows: 5, w: 768, h: 1024, texture: null, next: 0 };

const PALETTES = [
  ['#e9e1d3', '#c7623f', '#2f4858', '#d9a441', '#8aa39b'],
  ['#efe9df', '#3d5a6c', '#a4b8a8', '#d98e5f', '#1f2a30'],
  ['#f2ece2', '#7a8c6e', '#c9a27e', '#45525a', '#e3c9a3'],
  ['#ece6db', '#b5523b', '#e7b16d', '#33415c', '#94a7ae'],
  ['#f4efe6', '#556b5d', '#d7c9a8', '#9c6644', '#2e2d2b'],
  ['#ebe5da', '#6d8fa6', '#cfa25e', '#40394a', '#d8d2c5'],
];

function paperGrain(ctx, w, h, rng, amount = 10) {
  const img = ctx.getImageData(0, 0, w, h);
  const d = img.data;
  for (let i = 0; i < d.length; i += 4) {
    const n = (rng.next() - 0.5) * amount;
    d[i] += n; d[i + 1] += n; d[i + 2] += n * 0.9;
  }
  ctx.putImageData(img, 0, 0);
}

function drawArt(ctx, w, h, seed) {
  const rng = makeRng(seed * 7919 + 101);
  const pal = PALETTES[seed % PALETTES.length];
  const [paper, ...inks] = pal;
  ctx.save();
  ctx.fillStyle = paper;
  ctx.fillRect(0, 0, w, h);
  const style = seed % 6;
  const soft = (x, y, rw, rh, col, blur) => {
    ctx.filter = `blur(${blur}px)`;
    ctx.fillStyle = col;
    ctx.fillRect(x, y, rw, rh);
    ctx.filter = 'none';
  };
  if (style === 0) {
    // Colour fields with soft edges.
    const n = rng.int(2, 3);
    let y = h * 0.08;
    for (let k = 0; k < n; k++) {
      const rh = (h * 0.84 - (n - 1) * h * 0.04) / n * rng.range(0.85, 1.15);
      ctx.globalAlpha = 0.92;
      soft(w * 0.08, y, w * 0.84, rh, inks[(k + seed) % inks.length], 6);
      y += rh + h * 0.04;
    }
  } else if (style === 1) {
    // Cut-paper shapes.
    for (let k = 0; k < 7; k++) {
      ctx.fillStyle = inks[rng.int(0, inks.length - 1)];
      ctx.globalAlpha = rng.range(0.75, 1);
      ctx.beginPath();
      const cx = rng.range(0.15, 0.85) * w, cy = rng.range(0.15, 0.85) * h, r = rng.range(0.08, 0.28) * w;
      for (let a = 0; a <= 24; a++) {
        const t = (a / 24) * Math.PI * 2;
        const rr = r * (1 + 0.25 * Math.sin(t * rng.int(2, 4) + k) * rng.range(0.4, 1));
        const x = cx + Math.cos(t) * rr, y = cy + Math.sin(t) * rr * rng.range(0.7, 1.3);
        if (a === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.fill();
    }
  } else if (style === 2) {
    // Layered hills under a pale sky.
    const sky = ctx.createLinearGradient(0, 0, 0, h * 0.6);
    sky.addColorStop(0, inks[3]);
    sky.addColorStop(1, paper);
    ctx.fillStyle = sky;
    ctx.globalAlpha = 0.5;
    ctx.fillRect(0, 0, w, h);
    ctx.globalAlpha = 1;
    for (let k = 0; k < 5; k++) {
      const base = h * (0.42 + k * 0.12);
      ctx.fillStyle = inks[(k + seed) % inks.length];
      ctx.globalAlpha = 0.55 + k * 0.1;
      ctx.beginPath();
      ctx.moveTo(0, h);
      const f1 = rng.range(1, 3), f2 = rng.range(3, 7), ph = rng.range(0, 6);
      for (let x = 0; x <= w; x += 8) ctx.lineTo(x, base - h * 0.06 * Math.sin((x / w) * f1 * Math.PI + ph) - h * 0.02 * Math.sin((x / w) * f2 * Math.PI));
      ctx.lineTo(w, h);
      ctx.fill();
    }
    ctx.globalAlpha = 0.9;
    ctx.fillStyle = inks[1];
    ctx.beginPath();
    ctx.arc(rng.range(0.2, 0.8) * w, h * rng.range(0.15, 0.3), w * 0.07, 0, Math.PI * 2);
    ctx.fill();
  } else if (style === 3) {
    // Botanical lines on paper.
    ctx.strokeStyle = inks[3];
    ctx.lineCap = 'round';
    for (let s = 0; s < 3; s++) {
      let x = w * rng.range(0.3, 0.7), y = h * 0.92;
      const ang0 = -Math.PI / 2 + rng.range(-0.3, 0.3);
      let a = ang0;
      ctx.lineWidth = 3;
      for (let k = 0; k < 26; k++) {
        const nx = x + Math.cos(a) * h * 0.028, ny = y + Math.sin(a) * h * 0.028;
        ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(nx, ny); ctx.stroke();
        if (k % 3 === 1) {
          for (const side of [-1, 1]) {
            const la = a + side * rng.range(0.6, 1.1), ll = h * rng.range(0.05, 0.09);
            ctx.lineWidth = 2;
            ctx.beginPath();
            ctx.moveTo(nx, ny);
            ctx.quadraticCurveTo(nx + Math.cos(la - side * 0.4) * ll * 0.6, ny + Math.sin(la - side * 0.4) * ll * 0.6, nx + Math.cos(la) * ll, ny + Math.sin(la) * ll);
            ctx.quadraticCurveTo(nx + Math.cos(la + side * 0.4) * ll * 0.6, ny + Math.sin(la + side * 0.4) * ll * 0.6, nx, ny);
            ctx.globalAlpha = 0.35;
            ctx.fillStyle = inks[0];
            ctx.fill();
            ctx.globalAlpha = 1;
            ctx.stroke();
            ctx.lineWidth = 3;
          }
        }
        x = nx; y = ny;
        a += rng.range(-0.12, 0.12);
      }
    }
  } else if (style === 4) {
    // Arcs and half circles on a grid.
    const n = 3;
    const cw = (w * 0.8) / n;
    for (let i = 0; i < n; i++) for (let j = 0; j < 4; j++) {
      const x = w * 0.1 + i * cw, y = h * 0.1 + j * cw;
      ctx.fillStyle = inks[rng.int(0, inks.length - 1)];
      ctx.beginPath();
      const q = rng.int(0, 3);
      const cx = x + (q % 2 ? cw : 0), cy = y + (q > 1 ? cw : 0);
      ctx.moveTo(cx, cy);
      ctx.arc(cx, cy, cw, (q * Math.PI) / 2, (q * Math.PI) / 2 + Math.PI / 2);
      ctx.fill();
    }
  } else {
    // Ink washes.
    for (let k = 0; k < 9; k++) {
      ctx.globalAlpha = rng.range(0.15, 0.45);
      ctx.strokeStyle = inks[k % 2 ? 3 : 0];
      ctx.lineWidth = rng.range(20, 70);
      ctx.lineCap = 'round';
      ctx.filter = `blur(${rng.range(1, 5)}px)`;
      ctx.beginPath();
      const y = rng.range(0.15, 0.85) * h;
      ctx.moveTo(w * rng.range(0.05, 0.3), y);
      ctx.bezierCurveTo(w * 0.4, y + rng.range(-80, 80), w * 0.6, y + rng.range(-80, 80), w * rng.range(0.7, 0.95), y + rng.range(-40, 40));
      ctx.stroke();
      ctx.filter = 'none';
    }
  }
  ctx.restore();
  paperGrain(ctx, w, h, rng, 9);
}

// The atlas of artworks, made once.
export function artAtlas() {
  if (ART.texture) return ART.texture;
  const c = makeCanvas(ART.cols * ART.w, ART.rows * ART.h);
  const ctx = c.getContext('2d', { willReadFrequently: true });
  for (let k = 0; k < ART.cols * ART.rows; k++) {
    ctx.save();
    ctx.translate((k % ART.cols) * ART.w, Math.floor(k / ART.cols) * ART.h);
    ctx.beginPath();
    ctx.rect(0, 0, ART.w, ART.h);
    ctx.clip();
    drawArt(ctx, ART.w, ART.h, k + 3);
    ctx.restore();
  }
  ART.texture = canvasTexture(c, { repeat: false });
  ART.texture.generateMipmaps = true;
  return ART.texture;
}

// The texture rectangle [u0, v0, u1, v1] of the next artwork (or of slot `slot`).
export function artSlot(slot = null) {
  const k = (slot ?? ART.next++) % (ART.cols * ART.rows);
  const pad = 4;
  const u0 = ((k % ART.cols) * ART.w + pad) / (ART.cols * ART.w), u1 = ((k % ART.cols + 1) * ART.w - pad) / (ART.cols * ART.w);
  const row = Math.floor(k / ART.cols);
  // Canvas row 0 is the top; the texture's v = 1 is the top.
  const v1 = 1 - (row * ART.h + pad) / (ART.rows * ART.h), v0 = 1 - ((row + 1) * ART.h - pad) / (ART.rows * ART.h);
  return [u0, v0, u1, v1];
}

// Starts the slots of a new scene at the first artwork.
export function resetArt() {
  ART.next = 0;
}

export const artTexture = artAtlas;
