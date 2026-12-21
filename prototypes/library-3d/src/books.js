// All books of a scene are one InstancedMesh: one box geometry, and one transform and colour for
// each book. A shader draws the spine, the page edges, and the bands. The nearest books get
// their title from a texture atlas; the atlas slots follow the camera.

import * as THREE from 'three';
import { measure } from './physical.js';
import { styleSpine, paletteFor, mangaAccent } from './generate.js';
import { drawSpine } from './spines.js';
import { spineTitle } from './owner.js';
import { rngFor } from './rng.js';
import { GI, BAKE } from './gi.js';

// The accent colour of Settings › Appearance (URL `accent=`): the slips of Next up books.
const ACCENTS = { cobalt: '#2f5bff', mint: '#2dd4bf', ember: '#ff5a1f', lime: '#c8ff00', magenta: '#ff2e88' };
const accentParam = new URLSearchParams(location.search).get('accent') ?? 'cobalt';
export const ACCENT = ACCENTS[accentParam.toLowerCase()] ?? (/^#?[0-9a-f]{6}$/i.test(accentParam) ? '#' + accentParam.replace('#', '') : ACCENTS.cobalt);

// Gives each book its size and the style of its spine.
export function prepareBooks(books) {
  for (const b of books) {
    measure(b);
    if (!b.spineTitle) b.spineTitle = spineTitle(b.title);
    if (!b.owner) {
      const rng = rngFor(b.id, 'style');
      const s = styleSpine(b, rng, paletteFor(b.genre));
      Object.assign(b, s);
      if (b.format === 'manga') {
        b.band = 2;
        b.accent = mangaAccent(rng);
        b.text = '#151515';
      }
    }
    b.roughness = b.material === 'cloth' ? 0.88 : b.material === 'leather' ? 0.5 : rngFor(b.id, 'gloss').range(0.38, 0.72);
  }
  return books;
}

const MATERIAL_KIND = { paper: 0, cloth: 1, leather: 2 };

const ATLAS = { size: 4096, slotW: 96, slotH: 512 };

const VERT_HEAD = /* glsl */ `
#ifdef BOOK_BAKE
attribute vec4 aBake;
uniform sampler2D uBakeAtlas;
varying vec3 vBakeA;
varying vec3 vBakeB;
#endif
attribute vec4 aRect;
attribute vec4 aMat;
attribute vec4 aExtra;
attribute vec3 aBand;
varying vec3 vBookP;
varying vec3 vBookN;
varying vec3 vBookSize;
varying vec4 vRect;
varying vec4 vMat;
varying vec4 vExtra;
varying vec3 vBand;
varying vec3 vBookX;
`;

const VERT_BODY = /* glsl */ `
vBookX = normalize((modelViewMatrix * instanceMatrix * vec4(1.0, 0.0, 0.0, 0.0)).xyz);
#ifdef BOOK_BAKE
vBakeA = texelFetch(uBakeAtlas, ivec2(aBake.xy), 0).rgb;
vBakeB = texelFetch(uBakeAtlas, ivec2(aBake.zw), 0).rgb;
#endif
vBookP = position;
vBookN = normal;
vBookSize = vec3(length(instanceMatrix[0].xyz), length(instanceMatrix[1].xyz), length(instanceMatrix[2].xyz));
vRect = aRect;
vMat = aMat;
vExtra = aExtra;
vBand = aBand;
`;

const FRAG_HEAD = /* glsl */ `
#ifdef BOOK_BAKE
uniform float uBakeRef;
varying vec3 vBakeA;
varying vec3 vBakeB;
float giGain = 1.0;
// The light of the book's place on the shelf, from the samples at a quarter and at four fifths
// of its height (src/gi.js).
#define BAKED_IRR mix(vBakeA, vBakeB, smoothstep(-0.25, 0.3, vBookP.y))
#endif
uniform sampler2D uAtlas;
varying vec3 vBookP;
varying vec3 vBookN;
varying vec3 vBookSize;
varying vec4 vRect;
varying vec4 vMat;
varying vec4 vExtra;
varying vec3 vBand;
float bookHash(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
float bookNoise(vec2 p) {
  vec2 i = floor(p); vec2 f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(bookHash(i), bookHash(i + vec2(1.0, 0.0)), f.x), mix(bookHash(i + vec2(0.0, 1.0)), bookHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float inBand(float x, float a, float b) { return step(a, x) * step(x, b); }
varying vec3 vBookX;
float spineBend = 0.0;
`;

// Runs after <color_fragment>. Sets diffuseColor, and the book's roughness, metalness, and occlusion.
const FRAG_BODY = /* glsl */ `
vec3 sz = vBookSize * 1000.0;
float mx = (vBookP.x + 0.5) * sz.x;
float my = (vBookP.y + 0.5) * sz.y;
float mz = (vBookP.z + 0.5) * sz.z;
float fromTop = sz.y - my;
float bookRough = vMat.x;
float bookMetal = 0.0;
float bookAO = vExtra.x;
float hard = vExtra.z;
float kind = vMat.y;
vec3 pageCol = mix(vec3(0.86, 0.82, 0.73), vec3(0.76, 0.66, 0.5), fract(vExtra.y * 7.31) * fract(vExtra.y * 3.17));
vec2 atlasUv = vec2(mix(vRect.x, vRect.z, vBookP.x + 0.5), mix(vRect.y, vRect.w, 0.5 - vBookP.y));
vec4 atl = texture2D(uAtlas, atlasUv);
if (vBookN.z > 0.5) {
  // The spine.
  int style = int(vMat.z + 0.5);
  float band = 0.0;
  if (style == 1) {
    band = inBand(fromTop, 11.0, 12.2) + inBand(fromTop, 13.4, 14.0) + inBand(my, 11.0, 12.2) + inBand(my, 13.4, 14.0);
  } else if (style == 2) {
    band = step(fromTop, min(34.0, sz.y * 0.15));
  } else if (style == 3) {
    float bh = min(24.0, sz.y * 0.11);
    band = step(fromTop, bh) + step(my, bh);
  } else if (style == 4) {
    // Raised bands of a leather binding, with foil lines.
    for (int i = 0; i < 5; i++) {
      float c = sz.y * (0.2 + 0.16 * float(i));
      band += inBand(fromTop, c - 2.6, c - 2.0) + inBand(fromTop, c + 2.0, c + 2.6);
      float rib = 1.0 - smoothstep(0.0, 1.8, abs(fromTop - c));
      diffuseColor.rgb *= 1.0 + 0.25 * rib;
    }
  }
  band = clamp(band, 0.0, 1.0);
  diffuseColor.rgb = mix(diffuseColor.rgb, vBand, band);
  if (style == 4 || (style == 1 && vMat.w > 0.5)) { bookMetal = max(bookMetal, band * 0.85); bookRough = mix(bookRough, 0.3, band); }
  // Cloth weave and leather grain.
  if (kind > 0.5 && kind < 1.5) diffuseColor.rgb *= 0.95 + 0.07 * bookNoise(vec2(mx * 3.0, my * 3.0)) + 0.03 * sin(mx * 9.0) * sin(my * 9.0);
  if (kind > 1.5) diffuseColor.rgb *= 0.9 + 0.14 * bookNoise(vec2(mx * 0.9, my * 0.9));
  // Sun fading toward the top of the spine.
  diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * 0.9 + 0.08, 0.25 * vExtra.w * smoothstep(sz.y * 0.4, sz.y, my));
  // Wear, fading with distance so that the fine lines never shimmer.
  float px = max(fwidth(mx), fwidth(my));
  float near = 1.0 - smoothstep(0.25, 0.8, px);
  float seed2 = fract(vExtra.y * 13.7);
  if (hard < 0.5) {
    // A read paperback: one to three creases along the spine.
    for (int k = 0; k < 3; k++) {
      float cx = sz.x * (0.25 + 0.5 * fract(seed2 * (3.1 + float(k) * 1.7)));
      float on = step(0.45, fract(seed2 * (7.3 + float(k) * 2.9)));
      float line = 1.0 - smoothstep(0.15, 0.45, abs(mx - cx));
      float broken = smoothstep(0.35, 0.6, bookNoise(vec2(float(k) * 7.0, my * 0.08)));
      diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * 0.75 + 0.2, on * line * broken * near * 0.7);
    }
  } else {
    // The joints of a hardcover: a groove beside each edge of the spine.
    float j = min(mx, sz.x - mx);
    diffuseColor.rgb *= 1.0 - 0.22 * near * (1.0 - smoothstep(0.4, 1.0, abs(j - 1.4)));
  }
  // Rubbed head and tail of the spine.
  float ends = min(my, fromTop);
  float rub = (1.0 - smoothstep(0.0, 1.6, ends)) * (0.4 + 0.6 * bookNoise(vec2(mx * 0.7, ends)));
  diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * 0.7 + 0.16, rub * 0.55 * near);
  // A few spots and scuffs.
  float scuff = smoothstep(0.82, 0.95, bookNoise(vec2(mx * 0.35 + seed2 * 40.0, my * 0.12)));
  diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * 0.85 + 0.06, scuff * 0.35 * near);
  if (vRect.x >= 0.0) {
    vec3 textCol = atl.a > 0.004 ? clamp(atl.rgb / atl.a, 0.0, 1.0) : vec3(0.0);
    textCol = mix(textCol / 12.92, pow((textCol + 0.055) / 1.055, vec3(2.4)), step(0.04045, textCol));
    diffuseColor.rgb = mix(diffuseColor.rgb, textCol, atl.a);
    if (vMat.w > 0.5) { bookMetal = mix(bookMetal, 0.9, atl.a); bookRough = mix(bookRough, 0.28, atl.a); }
  } else {
    // A far spine: a faint strip where the title stands, so that the change to the atlas text is soft.
    float strip = inBand(abs(vBookP.x), 0.0, 0.18) * inBand(fromTop, sz.y * 0.16, sz.y * 0.7);
    diffuseColor.rgb = mix(diffuseColor.rgb, vBand, 0.06 * strip);
  }
  // The rounded spine of a hardcover, also in the normal (a paperback is nearly flat).
  spineBend = vBookP.x * 2.0 * mix(0.3, 1.1, hard);
  float e = abs(vBookP.x) * 2.0;
  diffuseColor.rgb *= mix(1.0 - 0.12 * pow(e, 4.0), 1.0 - 0.3 * pow(e, 3.0), hard);
} else if (abs(vBookN.y) > 0.5) {
  // The top and the bottom: the page block inside the covers.
  float rim = hard > 0.5 ? 2.3 : 0.5;
  float covered = 1.0 - step(rim, mx) * step(mx, sz.x - rim) * step(mz, sz.z - rim * 1.6);
  // The page block: fine lines of the pages along the depth, slightly yellowed and darker toward
  // the boards (the boards overhang the pages by about 3 mm), and a dark line where they meet.
  float pxw = fwidth(mx);
  float fineL = mix(0.5 + 0.5 * sin(mx * 9.0 + bookNoise(vec2(mx * 2.0, mz * 0.2)) * 4.0), 0.5, smoothstep(0.1, 0.4, pxw));
  vec3 pages = pageCol * (0.9 + 0.1 * fineL) * (0.96 + 0.06 * bookNoise(vec2(mx * 0.3, mz * 0.05)));
  float edgeIn = min(mx - rim, sz.x - rim - mx);
  pages *= mix(0.55, 1.0, smoothstep(0.0, 1.2 + pxw, edgeIn)) * mix(0.8, 1.0, smoothstep(0.0, 3.0, sz.z - rim * 1.6 - mz));
  diffuseColor.rgb = mix(pages, diffuseColor.rgb, covered);
  bookRough = mix(0.92, bookRough, covered);
  bookMetal *= covered;
} else if (vBookN.z < -0.5) {
  // The fore-edge.
  float rim = hard > 0.5 ? 2.3 : 0.5;
  float covered = 1.0 - step(rim, mx) * step(mx, sz.x - rim);
  float pxw = fwidth(mx);
  float fineL = mix(0.5 + 0.5 * sin(mx * 9.0 + bookNoise(vec2(mx * 2.0, my * 0.05)) * 4.0), 0.5, smoothstep(0.1, 0.4, pxw));
  vec3 pages = pageCol * (0.88 + 0.12 * fineL);
  float edgeIn = min(mx - rim, sz.x - rim - mx);
  pages *= mix(0.6, 1.0, smoothstep(0.0, 1.2 + pxw, edgeIn));
  diffuseColor.rgb = mix(pages, diffuseColor.rgb, covered);
  bookRough = mix(0.92, bookRough, covered);
} else {
  // The front and back covers: a little darker than the spine.
  diffuseColor.rgb *= 0.92;
}
// Contact shadow where the book stands on the shelf.
bookAO *= mix(0.45, 1.0, smoothstep(0.0, 14.0, my));
`;

export class BookSet {
  // `placements` is a list of {book, bay, shelf, x, lean, inset, pull}.
  constructor(placements, { renderer } = {}) {
    this.placements = placements;
    this.books = placements.map((p) => p.book);
    this.renderer = renderer;
    const n = placements.length;
    this.count = n;
    this.group = new THREE.Group();

    const geo = new THREE.BoxGeometry(1, 1, 1);
    const aRect = new Float32Array(n * 4).fill(-1);
    const aMat = new Float32Array(n * 4);
    const aExtra = new Float32Array(n * 4);
    const aBand = new Float32Array(n * 3);
    this.aRect = new THREE.InstancedBufferAttribute(aRect, 4);
    this.aRect.setUsage(THREE.DynamicDrawUsage);
    geo.setAttribute('aRect', this.aRect);
    geo.setAttribute('aMat', new THREE.InstancedBufferAttribute(aMat, 4));
    geo.setAttribute('aExtra', new THREE.InstancedBufferAttribute(aExtra, 4));
    geo.setAttribute('aBand', new THREE.InstancedBufferAttribute(aBand, 3));

    // The atlas of spine textures: a render target that the GPU writes. It holds premultiplied
    // sRGB values; the book shader decodes them.
    this.atlasTarget = new THREE.WebGLRenderTarget(ATLAS.size, ATLAS.size, {
      depthBuffer: false,
      generateMipmaps: true,
      minFilter: THREE.LinearMipmapLinearFilter,
      magFilter: THREE.LinearFilter,
      anisotropy: renderer.capabilities.getMaxAnisotropy(),
    });
    this.atlas = this.atlasTarget.texture;

    const material = new THREE.MeshStandardMaterial({ color: 0xffffff, roughness: 0.7, metalness: 0 });
    const baked = GI.on;
    material.onBeforeCompile = (shader) => {
      shader.uniforms.uAtlas = { value: this.atlas };
      shader.uniforms.uBakeAtlas = BAKE.uBakeAtlas;
      shader.uniforms.uBakeRef = BAKE.uBakeRef;
      shader.vertexShader = VERT_HEAD + shader.vertexShader.replace('#include <begin_vertex>', '#include <begin_vertex>\n' + VERT_BODY);
      shader.fragmentShader = FRAG_HEAD + shader.fragmentShader
        .replace('#include <color_fragment>', '#include <color_fragment>\n' + FRAG_BODY)
        .replace('#include <normal_fragment_maps>', '#include <normal_fragment_maps>\nnormal = normalize(normal + vBookX * spineBend);')
        .replace('#include <roughnessmap_fragment>', '#include <roughnessmap_fragment>\nroughnessFactor = bookRough;')
        .replace('#include <metalnessmap_fragment>', '#include <metalnessmap_fragment>\nmetalnessFactor = bookMetal;')
        .replace('#include <aomap_fragment>', '#include <aomap_fragment>\nreflectedLight.indirectDiffuse *= bookAO;\nreflectedLight.indirectSpecular *= bookAO;');
      if (baked) {
        shader.vertexShader = '#define BOOK_BAKE\n' + shader.vertexShader;
        shader.fragmentShader = '#define BOOK_BAKE\n' + shader.fragmentShader;
      }
    };
    material.customProgramCacheKey = () => (baked ? 'books-v3-baked' : 'books-v3');
    this.material = material;

    const mesh = new THREE.InstancedMesh(geo, material, n);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    mesh.frustumCulled = false;
    // The books draw after the walls and the furniture, so that the depth test rejects the books
    // behind a wall before their shader runs. Without it, a view from the far end of a large hall
    // shades every book of the rooms near the entrance.
    mesh.renderOrder = 2;
    this.mesh = mesh;
    this.group.add(mesh);

    // Paper slips of unread books and ribbons of the books being read.
    const unread = placements.filter((p) => p.book.status === 'unread');
    const reading = placements.filter((p) => p.book.status === 'reading');
    this.slips = new THREE.InstancedMesh(new THREE.BoxGeometry(1, 1, 1), new THREE.MeshStandardMaterial({ color: 0xffffff, roughness: 0.85 }), Math.max(1, unread.length));
    this.slips.count = unread.length;
    this.slips.castShadow = true;
    this.slips.receiveShadow = true;
    this.slips.frustumCulled = false;
    this.ribbons = new THREE.InstancedMesh(new THREE.BoxGeometry(1, 1, 1), new THREE.MeshStandardMaterial({ color: 0x8e1b2a, roughness: 0.42, metalness: 0.05 }), Math.max(1, reading.length));
    this.ribbons.count = reading.length;
    this.ribbons.castShadow = true;
    this.ribbons.frustumCulled = false;
    this.group.add(this.slips, this.ribbons);
    this.slipOf = new Map();
    this.ribbonOf = new Map();

    const colour = new THREE.Color();
    const m = new THREE.Matrix4();
    this.boxes = new Float32Array(n * 6);
    this.centres = new Float32Array(n * 3);
    this.matrices = [];
    let si = 0, ri = 0;
    const box = new THREE.Box3();
    placements.forEach((p, i) => {
      const b = p.book;
      const local = this.localMatrix(p);
      m.multiplyMatrices(p.bay.matrix, local);
      mesh.setMatrixAt(i, m);
      this.matrices.push(m.clone());
      mesh.setColorAt(i, colour.set(b.color));
      colour.set(b.accent ?? b.text);
      aBand.set([colour.r, colour.g, colour.b], i * 3);
      aMat.set([b.roughness, MATERIAL_KIND[b.material] ?? 0, b.band ?? 0, b.foil ? 1 : 0], i * 4);
      const seed = rngFor(b.id, 'seed').next();
      aExtra.set([baked ? 1 : p.ao ?? 1, seed, b.hard ? 1 : 0, rngFor(b.id, 'fade').next()], i * 4);
      // The world box for picking, without the lean.
      box.makeEmpty();
      for (const sx of [-0.5, 0.5]) for (const sy of [-0.5, 0.5]) for (const sz of [-0.5, 0.5]) {
        box.expandByPoint(new THREE.Vector3(sx, sy, sz).applyMatrix4(m));
      }
      this.boxes.set([box.min.x, box.min.y, box.min.z, box.max.x, box.max.y, box.max.z], i * 6);
      const c = box.getCenter(new THREE.Vector3());
      this.centres.set([c.x, c.y, c.z], i * 3);

      // Slips and ribbons are placed in the frame of the book without its scale.
      const rigid = new THREE.Matrix4().multiplyMatrices(p.bay.matrix, this.localMatrix(p, true));
      if (b.status === 'unread') {
        const r = rngFor(b.id, 'slip');
        // A thin paper slip that sticks out 1.2 to 1.8 cm, about 4 cm behind the spine, turned a
        // little and leaning, as a bookmark does.
        const slipH = 0.07, slipD = 0.024, out = r.range(0.012, 0.018);
        const sm = new THREE.Matrix4().compose(
          new THREE.Vector3(r.range(-0.15, 0.15) * b.w, b.h / 2 + out - slipH / 2, b.d / 2 - 0.035 - slipD / 2),
          new THREE.Quaternion().setFromEuler(new THREE.Euler(r.range(-0.12, 0.12), (r.chance(0.5) ? 1 : -1) * r.range(0.08, 0.2), 0)),
          new THREE.Vector3(0.0003, slipH, slipD));
        this.slips.setMatrixAt(si, rigid.clone().multiply(sm));
        // A Next up book has a slip in the accent colour; a To read book a plain one.
        const nextUp = b.nextUp ?? rngFor(b.id, 'next').chance(0.12);
        this.slips.setColorAt(si, colour.set(nextUp ? ACCENT : r.pick(['#ece5d3', '#e8e0cc', '#efe9db', '#e4dfd2'])));
        this.slipOf.set(i, si);
        si++;
      }
      if (b.status === 'reading') {
        // The ribbon hangs below the book in front of the shelf edge. Its length shows the progress.
        const len = 0.012 + b.progress * 0.17;
        const rm = new THREE.Matrix4().compose(
          new THREE.Vector3(b.w * 0.15, -b.h / 2 + (0.02 - len) / 2, b.d / 2 - 0.006),
          new THREE.Quaternion(),
          new THREE.Vector3(0.007, len + 0.02, 0.0006));
        this.ribbons.setMatrixAt(ri, rigid.clone().multiply(rm));
        this.ribbonOf.set(i, ri);
        ri++;
      }
    });
    mesh.instanceMatrix.needsUpdate = true;
    mesh.instanceColor.needsUpdate = true;

    // Groups the books by bay for picking and for the atlas.
    this.bays = [];
    const byBay = new Map();
    placements.forEach((p, i) => {
      if (!byBay.has(p.bay)) {
        byBay.set(p.bay, []);
        this.bays.push(p.bay);
      }
      byBay.get(p.bay).push(i);
    });
    this.byBay = byBay;

    // Atlas slots.
    this.cols = Math.floor(ATLAS.size / ATLAS.slotW);
    this.rows = Math.floor(ATLAS.size / ATLAS.slotH);
    this.slotCount = this.cols * this.rows;
    this.slotOwner = new Int32Array(this.slotCount).fill(-1);
    this.bookSlot = new Int32Array(n).fill(-1);
    // Each new spine is uploaded as a small texture of its own and copied into its slot by the GPU,
    // at most 12 per frame. Writing into the atlas from the CPU would wait for the frames that still
    // use it.
    this.stripCount = 12;
    this.slotCanvas = document.createElement('canvas');
    this.slotCanvas.width = ATLAS.slotW;
    this.slotCanvas.height = ATLAS.slotH;
    this.slotCtx = this.slotCanvas.getContext('2d', { willReadFrequently: true });
    this.copyScene = new THREE.Scene();
    this.copyCamera = new THREE.OrthographicCamera(0, 1, 1, 0, -1, 1);
    this.copyQuads = [];
    const quadGeo = new THREE.PlaneGeometry(1, 1);
    quadGeo.translate(0.5, 0.5, 0);
    for (let k = 0; k < this.stripCount; k++) {
      const m = new THREE.Mesh(quadGeo, new THREE.ShaderMaterial({
        uniforms: { uStrip: { value: null }, uU: { value: new THREE.Vector2() } },
        vertexShader: 'varying vec2 vUv; void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }',
        // The texture's row 0 is the top of the drawing; the atlas keeps the top at the higher v.
        fragmentShader: 'uniform sampler2D uStrip; uniform vec2 uU; varying vec2 vUv; void main() { vec4 c = texture2D(uStrip, vec2(mix(uU.x, uU.y, vUv.x), 1.0 - vUv.y)); gl_FragColor = vec4(c.rgb * c.a, c.a); }',
        blending: THREE.NoBlending,
        depthTest: false,
        depthWrite: false,
      }));
      m.frustumCulled = false;
      this.copyQuads.push(m);
      this.copyScene.add(m);
    }
    this.oldStrips = [];
    // A worker draws the spines, so that text rasterisation never delays a frame. Without a worker
    // (no OffscreenCanvas, or the worker fails), the page draws them itself.
    this.worker = null;
    this.workerReady = false;
    this.jobs = new Map();
    this.drawn = [];
    this.nextJob = 1;
    if (typeof OffscreenCanvas !== 'undefined' && !new URLSearchParams(location.search).has('noworker')) {
      try {
        this.worker = new Worker(new URL('./spine-worker.js', import.meta.url), { type: 'module' });
        this.worker.onmessage = (e) => {
          const m = e.data;
          if (m.type === 'ready') this.workerReady = true;
          else if (m.type === 'drawn') this.drawn.push(...m.results);
          else if (m.type === 'error') this.dropWorker(m.message);
        };
        this.worker.onerror = (e) => this.dropWorker(e.message);
        const css = document.querySelector('link[rel="stylesheet"][href*="fonts.googleapis"]')?.href;
        this.worker.postMessage({ type: 'init', w: ATLAS.slotW, h: ATLAS.slotH, css });
      } catch (err) {
        this.dropWorker(String(err));
      }
    }
    this.frame = 0;
    this.pending = [];
    this.atlasReady = false;
    this.uploads = 0;
    this.timing = { draw: 0, copy: 0, n: 0 };
  }

  localMatrix(p, rigid = false) {
    const b = p.book;
    const lean = p.lean ?? 0;
    const y = p.shelf.y + (b.h / 2) * Math.cos(lean) + (b.w / 2) * Math.abs(Math.sin(lean));
    const z = -(p.inset ?? 0.012) - b.d / 2 + (p.pull ?? 0);
    return new THREE.Matrix4().compose(
      new THREE.Vector3(p.x, y, z),
      new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 0, 1), lean),
      rigid ? new THREE.Vector3(1, 1, 1) : new THREE.Vector3(b.w, b.h, b.d));
  }

  // Hides or shows one book, with its slip and ribbon.
  setVisible(i, visible) {
    const zero = new THREE.Matrix4().makeScale(0, 0, 0);
    this.mesh.setMatrixAt(i, visible ? this.matrices[i] : zero);
    this.mesh.instanceMatrix.needsUpdate = true;
    if (this.slipOf.has(i)) {
      const si = this.slipOf.get(i);
      if (!visible) {
        this._slipKeep ??= new Map();
        const keep = new THREE.Matrix4();
        this.slips.getMatrixAt(si, keep);
        this._slipKeep.set(si, keep);
        this.slips.setMatrixAt(si, zero);
      } else if (this._slipKeep?.has(si)) this.slips.setMatrixAt(si, this._slipKeep.get(si));
      this.slips.instanceMatrix.needsUpdate = true;
    }
    if (this.ribbonOf.has(i)) {
      const ri = this.ribbonOf.get(i);
      if (!visible) {
        this._ribbonKeep ??= new Map();
        const keep = new THREE.Matrix4();
        this.ribbons.getMatrixAt(ri, keep);
        this._ribbonKeep.set(ri, keep);
        this.ribbons.setMatrixAt(ri, zero);
      } else if (this._ribbonKeep?.has(ri)) this.ribbons.setMatrixAt(ri, this._ribbonKeep.get(ri));
      this.ribbons.instanceMatrix.needsUpdate = true;
    }
  }

  // The nearest book that the ray hits, as {index, distance}, or null.
  raycast(ray, maxDistance = 8) {
    const o = ray.origin, d = ray.direction;
    const inv = [1 / d.x, 1 / d.y, 1 / d.z];
    const hit = (b, off) => {
      let tmin = -Infinity, tmax = Infinity;
      for (let k = 0; k < 3; k++) {
        const oo = [o.x, o.y, o.z][k];
        const t1 = (b[off + k] - oo) * inv[k];
        const t2 = (b[off + 3 + k] - oo) * inv[k];
        tmin = Math.max(tmin, Math.min(t1, t2));
        tmax = Math.min(tmax, Math.max(t1, t2));
      }
      return tmax >= Math.max(tmin, 0) ? Math.max(tmin, 0) : -1;
    };
    let best = null;
    const bayBox = new Float32Array(6);
    for (const bay of this.bays) {
      bayBox.set([bay.box.min.x, bay.box.min.y, bay.box.min.z, bay.box.max.x, bay.box.max.y, bay.box.max.z]);
      const tb = hit(bayBox, 0);
      if (tb < 0 || tb > maxDistance || (best && tb > best.distance)) continue;
      for (const i of this.byBay.get(bay)) {
        if (this.hidden === i) continue;
        const t = hit(this.boxes, i * 6);
        if (t >= 0 && t <= maxDistance && (!best || t < best.distance)) best = { index: i, distance: t };
      }
    }
    return best;
  }

  dropWorker(reason) {
    console.warn('spine worker unavailable, drawing on the main thread:', reason);
    this.worker?.terminate();
    this.worker = null;
    this.workerReady = false;
    // Slots that wait for the worker go back to the queue.
    for (const { i, slot } of this.jobs.values()) {
      if (this.slotOwner[slot] === i) {
        this.slotOwner[slot] = -1;
        this.bookSlot[i] = -1;
      }
    }
    this.jobs.clear();
  }

  // Takes a free slot for book i, and evicts the book that held it.
  takeSlot(i) {
    const slot = this.freeSlot();
    if (slot < 0) return -1;
    const old = this.slotOwner[slot];
    if (old >= 0) {
      this.bookSlot[old] = -1;
      this.aRect.array.set([-1, -1, -1, -1], old * 4);
      this.aRect.needsUpdate = true;
    }
    this.slotOwner[slot] = i;
    this.bookSlot[i] = slot;
    return slot;
  }

  // Assigns atlas slots to the nearest visible books and draws their spines. Call once per frame.
  updateAtlas(camera, frustum, budget = 10) {
    const r = this.renderer;
    if (!this.atlasReady) {
      const prev = r.getRenderTarget();
      r.setRenderTarget(this.atlasTarget);
      r.setClearColor(0x000000, 0);
      r.clear(true, false, false);
      r.setRenderTarget(prev);
      this.atlasReady = true;
    }
    // Frees the textures that the GPU no longer reads.
    while (this.oldStrips.length && this.oldStrips[0].frame < this.frame - 3) this.oldStrips.shift().tex.dispose();
    this.frame++;
    this.lastDrawn = 0;
    if (this.frame % 4 === 1 || this.pending.length === 0) this.chooseBooks(camera, frustum);
    const t0 = performance.now();
    // Each upload is one texture of one spine, copied into its slot by a quad.
    const uploads = [];
    if (this.worker) {
      if (!this.workerReady) return;
      // Sends new jobs: at most 48 spines wait for the worker at a time.
      const jobs = [];
      while (this.pending.length && this.jobs.size + jobs.length < 48) {
        const i = this.pending.shift();
        if (this.bookSlot[i] >= 0) continue;
        const slot = this.takeSlot(i);
        if (slot < 0) break;
        const b = this.books[i];
        const id = this.nextJob++;
        this.jobs.set(id, { i, slot });
        jobs.push({ id, book: { id: b.id, w: b.w, h: b.h, band: b.band, spineTitle: b.spineTitle, caps: b.caps, surname: b.surname, author: b.author, format: b.format, seriesIndex: b.seriesIndex, font: b.font, text: b.text } });
      }
      if (jobs.length) this.worker.postMessage({ type: 'draw', jobs });
      // Uploads the spines that the worker has drawn.
      while (this.drawn.length && uploads.length < Math.min(budget, this.stripCount)) {
        const res = this.drawn.shift();
        const job = this.jobs.get(res.id);
        this.jobs.delete(res.id);
        if (!job || this.slotOwner[job.slot] !== job.i) continue;
        uploads.push({ i: job.i, slot: job.slot, data: res.data });
      }
    } else {
      // Draws on the main thread: at most `budget` spines, and about 4 ms, per frame.
      while (this.pending.length && uploads.length < Math.min(budget, this.stripCount) && performance.now() - t0 < 4) {
        const i = this.pending.shift();
        if (this.bookSlot[i] >= 0) continue;
        const slot = this.takeSlot(i);
        if (slot < 0) break;
        drawSpine(this.slotCtx, this.books[i], ATLAS.slotW, ATLAS.slotH);
        uploads.push({ i, slot, data: this.slotCtx.getImageData(0, 0, ATLAS.slotW, ATLAS.slotH).data });
      }
    }
    if (!uploads.length) return;
    const t1 = performance.now();
    const S = ATLAS.size;
    this.copyQuads.forEach((q, k) => {
      q.visible = k < uploads.length;
      if (!q.visible) return;
      const { slot, data } = uploads[k];
      const tex = new THREE.DataTexture(data, ATLAS.slotW, ATLAS.slotH);
      tex.magFilter = tex.minFilter = THREE.LinearFilter;
      tex.needsUpdate = true;
      this.oldStrips.push({ tex, frame: this.frame });
      const sx = (slot % this.cols) * ATLAS.slotW;
      const sy = Math.floor(slot / this.cols) * ATLAS.slotH;
      q.position.set(sx / S, sy / S, 0);
      q.scale.set(ATLAS.slotW / S, ATLAS.slotH / S, 1);
      q.material.uniforms.uStrip.value = tex;
      q.material.uniforms.uU.value.set(0, 1);
    });
    // The copy must not take the shadow update that a new scene asked for.
    const shadowNeeds = r.shadowMap.needsUpdate;
    r.shadowMap.needsUpdate = false;
    const prevTarget = r.getRenderTarget();
    const prevAuto = r.autoClear;
    r.autoClear = false;
    r.setRenderTarget(this.atlasTarget);
    r.render(this.copyScene, this.copyCamera);
    r.setRenderTarget(prevTarget);
    r.autoClear = prevAuto;
    r.shadowMap.needsUpdate = shadowNeeds;
    for (const { i, slot } of uploads) {
      const sx = (slot % this.cols) * ATLAS.slotW;
      const sy = Math.floor(slot / this.cols) * ATLAS.slotH;
      // u0, v at the top of the spine, u1, v at the bottom.
      this.aRect.array.set([(sx + 0.5) / S, (sy + ATLAS.slotH - 0.5) / S, (sx + ATLAS.slotW - 0.5) / S, (sy + 0.5) / S], i * 4);
    }
    this.aRect.needsUpdate = true;
    this.lastDrawn = uploads.length;
    this.uploads += uploads.length;
    this.timing.draw += t1 - t0;
    this.timing.copy += performance.now() - t1;
    this.timing.n += uploads.length;
  }

  freeSlot() {
    for (let s = 0; s < this.slotCount; s++) if (this.slotOwner[s] < 0) return s;
    // Evicts a slot whose book is no longer wanted.
    for (let s = 0; s < this.slotCount; s++) if (!this.wanted.has(this.slotOwner[s])) return s;
    return -1;
  }

  chooseBooks(camera, frustum) {
    const cam = camera.position;
    const want = Math.min(this.slotCount - 8, this.count);
    let candidates;
    if (this.count <= want) {
      candidates = [...Array(this.count).keys()];
    } else {
      // The bays nearest to the camera, then their books, nearest first.
      const bays = this.bays
        .map((bay) => ({ bay, d: bay.box.distanceToPoint(cam) }))
        .filter((e) => e.d < 9 && frustum.intersectsBox(e.bay.box))
        .sort((a, b) => a.d - b.d);
      candidates = [];
      for (const e of bays) {
        for (const i of this.byBay.get(e.bay)) candidates.push(i);
        if (candidates.length > want * 2.5) break;
      }
      const c = this.centres;
      const dist = (i) => (c[i * 3] - cam.x) ** 2 + (c[i * 3 + 1] - cam.y) ** 2 + (c[i * 3 + 2] - cam.z) ** 2;
      candidates = candidates.map((i) => [i, dist(i)]).sort((a, b) => a[1] - b[1]).slice(0, want).map((e) => e[0]);
    }
    this.wanted = new Set(candidates);
    this.pending = candidates.filter((i) => this.bookSlot[i] < 0);
  }
}
