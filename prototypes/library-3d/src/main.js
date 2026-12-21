// The page: renderer, scenes, input, search, selection, and the frame loop.
//
// URL options: scene=nook|home|gallery|hall|auto, books=<count> (generated books), dpr=<pixel
// ratio>, view=<preset> (a fixed camera for screenshots), find=<title> (glides to a book after
// load), bench=1 (a scripted walk and glide that measures the frame times into window.__bench),
// run=<trace> (plays traces/<trace>.json and measures every frame into window.__run), look=<speed>
// (the mouse look speed), hfov=<degrees> or fov=<degrees> (the field of view), debug=collide (draws
// the solids). README.md lists them all.

import * as THREE from 'three';
import { loadFonts } from './spines.js';
import { makeMaterials } from './furniture.js';
import { loadOwnerBooks } from './owner.js';
import { generateBooks } from './generate.js';
import { sortBooks } from './order.js';
import { prepareBooks } from './books.js';
import { buildNook } from './nook.js';
import { buildHome } from './home.js';
import { buildHall } from './hall.js';
import { buildGallery } from './gallery.js';
import { tierFor, TIERS } from './plan.js';
import { Player, MOVE_KEYS, LOOK } from './player.js';
import { Glide } from './glide.js';
import { TraceRunner, anchors, recordFrame, checkFrames, walkTimes } from './trace.js';
import { floorStart } from './solids.js';
import { settleView } from './views.js';
import { Selection } from './select.js';
import { familyName } from './genres.js';
import { Look } from './look.js';
import { loadAssets } from './assets.js';

const params = new URLSearchParams(location.search);
const $ = (id) => document.getElementById(id);

const canvas = $('view');
const renderer = new THREE.WebGLRenderer({ canvas, antialias: params.get('post') === '0', powerPreference: 'high-performance' });
renderer.setPixelRatio(Number(params.get('dpr')) || Math.min(window.devicePixelRatio, 1.5));
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.outputColorSpace = THREE.SRGBColorSpace;
renderer.toneMapping = THREE[params.get('tone') ?? 'NeutralToneMapping'];
// The look: the baked light, the window views, the schemes, and the image (src/look.js).
const look = new Look(renderer);
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;
// Shadows are computed once per scene, not each frame.
renderer.shadowMap.autoUpdate = false;

const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(fitFov(window.innerWidth / window.innerHeight), window.innerWidth / window.innerHeight, 0.05, 80);
scene.add(camera);
const pmrem = new THREE.PMREMGenerator(renderer);

// The vertical field of view: from a natural horizontal field of view (75°, `hfov=`), kept between
// 45° and 62° vertically, so that a wide window does not stretch the edges and a tall window does
// not zoom in. `fov=` sets the vertical field of view directly.
function fitFov(aspect) {
  if (params.has('fov')) return Number(params.get('fov'));
  const h = ((Number(params.get('hfov')) || 75) * Math.PI) / 180;
  const v = (2 * Math.atan(Math.tan(h / 2) / aspect) * 180) / Math.PI;
  return Math.min(62, Math.max(45, v));
}
const lookSpeed = Number(params.get('look')) || 1;

let mats;
const scenes = {};
let current = null;
let player = null;
let glide = null;
let afterGlide = null;
const selection = new Selection(scene, camera, makePanel());
const frustum = new THREE.Frustum();
// How many spine textures to draw per frame. Screenshots raise it so that the atlas fills at once.
const atlasBudget = Number(params.get('budget')) || 8;
const projScreen = new THREE.Matrix4();

function makePanel() {
  return {
    show(b) {
      $('p-kicker').textContent = `${familyName(b.genre)} › ${b.genre}`;
      $('p-title').textContent = b.title;
      $('p-author').textContent = b.author;
      const facts = [];
      if (b.status === 'reading') facts.push(['Status', `Reading · ${Math.round(b.progress * 100)} %<div class="progress"><i style="width:${Math.round(b.progress * 100)}%"></i></div>`]);
      else facts.push(['Status', b.status === 'unread' ? 'Unread' : 'Finished']);
      if (b.series) facts.push(['Series', `${b.series}${b.seriesIndex ? ' · ' + b.seriesIndex : ''}`]);
      if (b.year) facts.push(['Year', String(b.year)]);
      facts.push(['Pages', b.pages ? String(b.pages) : '–']);
      $('p-facts').innerHTML = facts.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('');
      $('p-note').textContent = '';
      $('panel').classList.add('on');
    },
    hide() {
      $('panel').classList.remove('on');
    },
  };
}
$('p-open').addEventListener('click', () => ($('p-note').textContent = 'The prototype does not open books.'));
$('p-back').addEventListener('click', () => selection.release());

// The average luminance of a captured cube map, from a sample of its pixels.
function averageLuminance(rt) {
  const n = rt.width;
  const buf = new Uint16Array(n * n * 4);
  let sum = 0, count = 0;
  for (let face = 0; face < 6; face++) {
    renderer.readRenderTargetPixels(rt, 0, 0, n, n, buf, face);
    for (let i = 0; i < buf.length; i += 4 * 7) {
      const f = THREE.DataUtils.fromHalfFloat;
      sum += 0.2126 * f(buf[i]) + 0.7152 * f(buf[i + 1]) + 0.0722 * f(buf[i + 2]);
      count++;
    }
  }
  return sum / count;
}

// Renders the room once from its middle into a cube map, and uses it as the environment light.
function captureEnvironment(ctx) {
  const rt = new THREE.WebGLCubeRenderTarget(256, { type: THREE.HalfFloatType });
  const cube = new THREE.CubeCamera(0.05, 60, rt);
  cube.position.copy(ctx.envProbe);
  scene.add(cube);
  const prevEnv = scene.environment;
  scene.environment = ctx.firstEnv;
  renderer.shadowMap.needsUpdate = true;
  cube.update(renderer, scene);
  scene.remove(cube);
  ctx.envLuminance = averageLuminance(rt);
  const env = pmrem.fromCubemap(rt.texture).texture;
  rt.dispose();
  prevEnv?.dispose?.();
  return env;
}

// The number of generated books from the URL, or null for the defaults: the owner's 22 books in
// the nook and the home library, 3,000 books in the gallery, and 10,000 books in the hall.
const bookCount = params.has('books') ? Math.max(1, Math.round(Number(params.get('books')) || 1)) : null;
const DEFAULT_COUNT = { gallery: 3000, hall: 10000 };
const BUILDERS = { nook: buildNook, home: buildHome, gallery: buildGallery, hall: buildHall };

async function buildScene(name) {
  if (scenes[name]) return scenes[name];
  const status = $('status');
  let books;
  if ((name === 'nook' || name === 'home') && bookCount === null) {
    status.textContent = 'Reading the 22 books…';
    books = sortBooks(prepareBooks(await loadOwnerBooks()));
  } else {
    const n = bookCount ?? DEFAULT_COUNT[name];
    status.textContent = `Generating ${n.toLocaleString('en')} books…`;
    await new Promise((r) => setTimeout(r, 0));
    books = sortBooks(prepareBooks(generateBooks(undefined, n)));
  }
  look.beginScene();
  scenes[name] = BUILDERS[name]({ books, mats, renderer });
  scenes[name].bakeInput = look.endScene();
  scenes[name].count = books.length;
  status.textContent = '';
  return scenes[name];
}

// Uploads every geometry and texture of a scene once, so that nothing uploads the first time it
// comes into view (a level of detail of a distant room, for example): one render of everything,
// without culling, into a small target.
function warmUp(ctx) {
  const lods = [], culled = [];
  ctx.group.traverse((o) => {
    if (o.isLOD) {
      lods.push(o);
      o.autoUpdate = false;
      for (const l of o.levels) l.object.visible = true;
    }
    if (o.isMesh && o.frustumCulled) {
      culled.push(o);
      o.frustumCulled = false;
    }
  });
  const target = new THREE.WebGLRenderTarget(64, 64);
  const shadow = renderer.shadowMap.needsUpdate;
  renderer.shadowMap.needsUpdate = false;
  renderer.setRenderTarget(target);
  renderer.render(scene, camera);
  renderer.setRenderTarget(null);
  renderer.shadowMap.needsUpdate = shadow;
  target.dispose();
  for (const o of culled) o.frustumCulled = true;
  for (const o of lods) {
    o.autoUpdate = true;
    o.update(camera);
  }
}

async function enterScene(name) {
  const ctx = await buildScene(name);
  if (current) scene.remove(current.group);
  if (selection.busy) selection.finish();
  glide = null;
  current = ctx;
  scene.add(ctx.group);
  scene.background = new THREE.Color(ctx.background);
  await look.prepare(ctx);
  renderer.toneMappingExposure = ctx.exposure;
  if (!ctx.env) {
    // A neutral first environment for the capture, then the captured room itself.
    const { RoomEnvironment } = await import('three/addons/environments/RoomEnvironment.js');
    ctx.firstEnv = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    ctx.env = captureEnvironment(ctx);
  }
  scene.environment = ctx.env;
  // A scene with `envLuminance` (the gallery) scales its environment light to that level, so that a
  // short room, whose capture sees more of its sunlit floor, is not brighter than a long one.
  const envScale = ctx.envTarget && ctx.envLuminance ? Math.min(1.2, Math.max(0.35, ctx.envTarget / ctx.envLuminance)) : 1;
  scene.environmentIntensity = ctx.envIntensity * envScale;
  // The far plane reaches the end of the longest hall.
  camera.far = Math.max(80, (ctx.geometry?.z1 ?? ctx.plan?.geometry?.length ?? 0) + 25);
  camera.updateProjectionMatrix();
  renderer.shadowMap.needsUpdate = true;
  // Compiles every material now, so that no shader compiles while the user walks. The selected
  // book uses its own materials; a hidden copy of them compiles here too.
  if (!ctx.compiled) {
    const probe = selection.probeMesh();
    scene.add(probe);
    renderer.compile(scene, camera);
    scene.remove(probe);
    warmUp(ctx);
    ctx.compiled = true;
  }
  player = new Player(ctx.world, { lookSpeed });
  const s = ctx.spawn;
  player.place(s.x, s.y, s.z, s.yaw, s.pitch);
  syncCamera();
  if (params.get('debug') === 'collide' && !ctx.debugMesh) ctx.group.add((ctx.debugMesh = debugMesh(ctx.world)));
  for (const b of document.querySelectorAll('[data-scene]')) b.classList.toggle('on', b.dataset.scene === name);
  const tier = TIERS.find((t) => t.name === name);
  const floors = ctx.floors > 1 ? ` · ${ctx.floors} floors` : '';
  $('info').textContent = `${tier.title} · ${ctx.count.toLocaleString('en')} books${floors}`;
  applyView(params.get('view'));
  const u = new URL(location.href);
  u.searchParams.set('scene', name);
  history.replaceState(null, '', u);
}

// Fixed cameras for screenshots.
function applyView(view) {
  if (!view || !current) return;
  const set = (x, y, z, yaw, pitch) => {
    player.place(x, y, z, yaw, pitch);
    syncCamera();
  };
  const G = current.geometry ?? {};
  const GL = current.plan?.geometry ?? {};
  const V = {
    nook: {
      overview: () => set(0.0, 0, 1.35, 0.12, -0.05),
      shelf: () => set(-0.85, 0, -1.08, 0, -0.42),
      near: () => set(-0.95, 0, -1.24, 0, -0.62),
      chair: () => set(1.6, 0, 1.3, 0.75, -0.12),
    },
    home: {
      // The shelving wall faces +z; the front of its bays is at z = -2.28.
      overview: () => set(0, 0, 2.15, 0, 0.03),
      shelf: () => set(-0.9, 0, -1.5, 0, -0.28),
      near: () => set(-1.35, 0, -1.9, 0, -0.55),
      chair: () => set(-1.4, 0, 1.6, -1.05, -0.05),
      ladder: () => set(2.3, 0, 0.6, 0.7, 0.28),
    },
    hall: {
      // Room i on a side has its centre at z = 6.8 + 7.3 i. The openings are at |x| = G.nave (5 m
      // with one floor), the back walls at |x| = G.back. Room 0 is on the left (x > 0); a yaw of
      // -π/2 looks along +x.
      overview: () => set(0, 0, 1.6, Math.PI, 0.04),
      far: () => set(0, 0, current.rooms.at(-1).z + 4, 0, 0.1),
      room: () => set(G.nave - 2.0, 0, 6.8, -Math.PI / 2, -0.02),
      inside: () => set(G.front + 0.6, 0, 9.7, -0.62, -0.06),
      near: () => set(G.back - 0.64, 0, 6.35, -Math.PI / 2, -0.3),
      table: () => set(G.back - 1.1, 0, 8.9, Math.PI / 2 - 0.45, 0.02),
      reading: () => set(-(G.nave - 2.0), 0, current.rooms.filter((r) => r.floor === 0).at(-1).z, Math.PI / 2, -0.02),
      nave: () => set(-(G.nave - 1.0), 0, 12.0, Math.PI - 0.55, 0.12),
      // The entrance directory, on the right wall by the door.
      directory: () => set(-(G.nave - 1.7), 0, (G.zWall(0) + G.wall) / 2, Math.PI / 2, -0.06),
      // More than one floor: the hall from the ground floor, looking up at the galleries; a gallery;
      // the foot of the stair; the landing; the bridge; and the directories at the stair.
      up: () => set(-1.2, 0, G.runEnd * 0.42, Math.PI + 0.12, 0.5),
      gallery: () => set(G.nave - 1.5, G.storey, G.runEnd * 0.3, Math.PI - 0.32, -0.12),
      stairfoot: () => set(-2.6, 0, G.zs - 6.5, Math.PI + 0.25, 0.22),
      stair: () => set(-1.3, G.storey * 0.25, (G.zs + G.ze) / 2, Math.PI, 0.18),
      landing: () => set(0, G.storey / 2, G.ze + 1.2, 0, -0.02),
      bridge: () => set(0.4, G.storey, G.zBridge + 1.0, 0, -0.18),
      stairdir: () => set((G.spine + G.stairHalf) / 2, 0, G.zs - 2.0, Math.PI, -0.04),
      floordir: () => set(G.nave - 1.9, G.storey, G.zs + 1.4, -Math.PI / 2, -0.04),
      upper: () => set(-(G.nave - 1.5), G.storey, G.runEnd * 0.55, Math.PI + 0.45, -0.05),
    },
    gallery: {
      // The entrance is at z = 0 and the room runs along +z. The left wall is at x = +4.5.
      overview: () => set(0, 0, 1.0, Math.PI, 0.05),
      run: () => set(GL.halfWidth - 0.32 - 2.7, 0, current.runs[0].z, -Math.PI / 2, 0.0),
      near: () => set(GL.halfWidth - 0.32 - 0.36, 0, current.runs[0].z - 0.2, -Math.PI / 2, -0.32),
      aisle: () => set(-2.8, 0, 1.6, Math.PI + 0.32, 0.06),
      table: () => set(1.9, 0, current.plan.tables[0].z - 2.2, Math.PI - 0.9, -0.12),
      lounge: () => set(-2.2, 0, GL.length - 6.6, Math.PI + 0.3, 0.02),
      back: () => set(0.6, 0, GL.length - 3.4, 0.08, 0.06),
      window: () => set(2.6, 0, current.runs[0].z1 + 0.9, -Math.PI / 2 - 0.5, 0.18),
    },
  };
  // `view=cam:x,y,z,yaw,pitch`: any fixed camera (the feet at y), for the realism views.
  if (view.startsWith('cam:')) set(...view.slice(4).split(',').map(Number));
  else V[current.name]?.[view]?.();
}

// --- Input ---
let locked = false;
canvas.addEventListener('click', () => {
  if (!current) return;
  if (!locked) {
    if (selection.busy) selection.release();
    canvas.requestPointerLock();
    return;
  }
  pick();
});
document.addEventListener('pointerlockchange', () => {
  locked = document.pointerLockElement === canvas;
  if (locked) $('start').style.display = 'none';
});
document.addEventListener('mousemove', (e) => {
  if (locked && player && !glide && !selection.busy) player.look(e.movementX, e.movementY);
});

// The camera follows the player, or the glide.
function pose() {
  return glide ? glide.pose : player.view();
}
function syncCamera() {
  const p = pose();
  camera.position.set(p.x, p.y, p.z);
  camera.rotation.set(p.pitch, p.yaw, 0, 'YXZ');
}

// A wireframe of every solid, for debugging: walls in red, walkable solids in green.
function debugMesh(world) {
  const g = new THREE.Group();
  for (const s of world.solids) {
    const size = new THREE.Vector3(s.max.x - s.min.x, s.max.y - s.min.y, s.max.z - s.min.z);
    const m = new THREE.LineSegments(new THREE.EdgesGeometry(new THREE.BoxGeometry(size.x, size.y, size.z)), new THREE.LineBasicMaterial({ color: s.wall ? 0xff0000 : 0x00aa00 }));
    m.position.set(s.min.x, s.min.y, s.min.z).addScaledVector(size, 0.5);
    g.add(m);
  }
  return g;
}

function centreRay() {
  const ray = new THREE.Raycaster();
  ray.setFromCamera(new THREE.Vector2(0, 0), camera);
  return ray;
}

// The book or the sign under the crosshair, if no wall stands in front of it.
function aimed() {
  if (!current) return null;
  const rc = centreRay();
  const book = current.bookSet.raycast(rc.ray, 6);
  const wall = current.world.raycast(rc.ray, 30);
  let sign = null;
  if (current.signs.length) {
    // A sign glides to its room or run; a directory to the room of the line under the crosshair.
    const hits = rc.intersectObjects(current.signs, false);
    if (hits.length && hits[0].distance < wall + 0.05) {
      const ud = hits[0].object.userData;
      const place = ud.place ?? ud.lineAt?.(hits[0].uv)?.place;
      if (place) sign = { room: place, distance: hits[0].distance };
    }
  }
  if (book && book.distance < wall + 0.02 && (!sign || book.distance < sign.distance)) return { book: book.index };
  if (sign) return { sign: sign.room };
  return null;
}

function pick() {
  const a = aimed();
  if (!a) return;
  if (a.book !== undefined) {
    selection.start(current, a.book);
    document.exitPointerLock();
  } else if (a.sign) {
    startGlide(current.viewForRoom(a.sign, camera.position));
  }
}

function startGlide(view, then) {
  if (selection.busy) selection.finish();
  // A glide to another floor is long: it goes by the stair.
  glide = new Glide(pose(), settleView(current.world, view.points), view.target, view.long ? { speed: 4.5, maxDuration: 18 } : {});
  afterGlide = then ?? null;
}

// A movement key stops the glide: the player goes on from the pose and the velocity of the glide.
function cancelGlide() {
  player.takeOver(glide.pose, glide.velocity);
  glide = null;
  afterGlide = null;
}

function keyDown(code) {
  if (MOVE_KEYS.has(code)) {
    if (glide) cancelGlide();
    if (selection.busy) selection.release();
  }
  player?.keyDown(code);
}

window.addEventListener('keydown', (e) => {
  if (document.activeElement === $('q')) return;
  if (e.key === '/') {
    e.preventDefault();
    openSearch();
    return;
  }
  if (e.code === 'Escape' && selection.busy) selection.release();
  if (MOVE_KEYS.has(e.code) || e.code.startsWith('Shift')) {
    if (!e.repeat) keyDown(e.code);
    if (e.code === 'Space' || e.code.startsWith('Arrow')) e.preventDefault();
  }
});
window.addEventListener('keyup', (e) => player?.keyUp(e.code));
window.addEventListener('blur', () => player?.clearKeys());

// --- Search ---
let results = [];
let resultIndex = 0;
function openSearch() {
  document.exitPointerLock();
  $('search').classList.add('on');
  $('q').value = '';
  $('results').innerHTML = '';
  setTimeout(() => $('q').focus(), 0);
}
function closeSearch() {
  $('search').classList.remove('on');
  $('q').blur();
}
function findBooks(q) {
  const s = q.trim().toLowerCase();
  if (!s || !current) return [];
  const books = current.bookSet.books;
  const starts = [], within = [];
  for (let i = 0; i < books.length && starts.length < 8; i++) {
    const t = books[i].title.toLowerCase();
    if (t.startsWith(s)) starts.push(i);
    else if (within.length < 8 && t.includes(s)) within.push(i);
  }
  return [...starts, ...within].slice(0, 8);
}
function showResults() {
  const books = current.bookSet.books;
  $('results').innerHTML = results.map((i, k) => `<div data-i="${i}" class="${k === resultIndex ? 'on' : ''}">${books[i].title}<span>${books[i].author}</span></div>`).join('');
}
$('q').addEventListener('input', () => {
  results = findBooks($('q').value);
  resultIndex = 0;
  showResults();
});
$('q').addEventListener('keydown', (e) => {
  if (e.key === 'Escape') { closeSearch(); return; }
  if (e.key === 'ArrowDown') { resultIndex = Math.min(results.length - 1, resultIndex + 1); showResults(); e.preventDefault(); }
  if (e.key === 'ArrowUp') { resultIndex = Math.max(0, resultIndex - 1); showResults(); e.preventDefault(); }
  if (e.key === 'Enter' && results.length) goToBook(results[resultIndex]);
});
$('results').addEventListener('click', (e) => {
  const row = e.target.closest('[data-i]');
  if (row) goToBook(Number(row.dataset.i));
});
function goToBook(i) {
  closeSearch();
  $('start').style.display = 'none';
  startGlide(current.viewFor(i, camera.position), () => {
    selection.start(current, i);
  });
}

// --- Frame loop ---
const clock = new THREE.Clock();
let frames = 0, fpsTime = 0;
let hoverTick = 0;
// The frame times of the current benchmark part, or null when no benchmark runs.
let recording = null;
let slowFrames = [];
let lastWork = [0, 0, 0];

// The logic of one frame, without the render. Tests call it through window.__app.tick.
function update(dt) {
  if (!current) return;
  {
    if (glide) {
      if (glide.update(dt)) {
        player.takeOver(glide.pose);
        glide = null;
        const then = afterGlide;
        afterGlide = null;
        then?.();
      }
    } else if (!selection.busy || selection.active.back) {
      player.update(dt);
    }
    syncCamera();
    selection.update(dt);
    camera.updateMatrixWorld();
    projScreen.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    frustum.setFromProjectionMatrix(projScreen);
    current.bookSet.updateAtlas(camera, frustum, atlasBudget);
    if (++hoverTick % 4 === 0) {
      const a = locked && !glide ? aimed() : null;
      $('hover').textContent = a?.book !== undefined ? current.bookSet.books[a.book].title : a?.sign ? a.sign.label : '';
    }
  }
}

function frame(now) {
  const raw = clock.getDelta();
  const dt = Math.min(0.05, raw);
  recording?.push(raw);
  if (current) {
    const t0 = performance.now();
    run?.frame(dt, now);
    update(dt);
    run?.after(dt);
    const t1 = performance.now();
    look.render(scene, camera);
    const t2 = performance.now();
    // The slow frames of a benchmark, with the time of the previous frame's work.
    if (recording && raw > 1 / 60 + 0.0005) slowFrames.push({ ms: +(raw * 1000).toFixed(1), prevUpdateMs: lastWork[0], prevRenderMs: lastWork[1], prevSpines: lastWork[2] });
    lastWork = [+(t1 - t0).toFixed(1), +(t2 - t1).toFixed(1), current.bookSet.lastDrawn ?? 0];
  }
  frames++;
  fpsTime += dt;
  if (fpsTime >= 0.5) {
    $('fps').textContent = `${Math.round(frames / fpsTime)} fps`;
    frames = 0;
    fpsTime = 0;
  }
  requestAnimationFrame(frame);
}

window.addEventListener('resize', () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.fov = fitFov(camera.aspect);
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
  look.setSize(window.innerWidth, window.innerHeight);
});

for (const b of document.querySelectorAll('[data-scene]')) {
  b.addEventListener('click', async (e) => {
    e.stopPropagation();
    b.blur();
    await enterScene(b.dataset.scene);
  });
}

// The scheme buttons: the scheme changes the bake and the materials, so the page loads again
// with `scheme=` set and the current scene kept. The bake cache makes the second visit fast.
for (const b of document.querySelectorAll('[data-scheme]')) {
  b.classList.toggle('on', b.dataset.scheme === look.scheme);
  b.addEventListener('click', (e) => {
    e.stopPropagation();
    if (b.dataset.scheme === look.scheme) return;
    const q = new URLSearchParams(location.search);
    q.set('scheme', b.dataset.scheme);
    if (current) q.set('scene', current.name);
    location.search = q.toString();
  });
}

// --- Benchmark: a scripted walk and two glides, with the frame times of each part. ---
async function bench() {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const stats = (list) => {
    const ms = list.map((d) => d * 1000).sort((a, b) => a - b);
    const avg = ms.reduce((s, v) => s + v, 0) / ms.length;
    return {
      frames: ms.length,
      avgMs: +avg.toFixed(2),
      fps: +(1000 / avg).toFixed(1),
      p95Ms: +ms[Math.floor(ms.length * 0.95)].toFixed(2),
      maxMs: +ms[ms.length - 1].toFixed(2),
      over16_7: ms.filter((v) => v > 1000 / 60 + 0.5).length,
    };
  };
  const gl = renderer.getContext();
  const dbg = gl.getExtension('WEBGL_debug_renderer_info');
  const out = { gpu: dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : 'unknown', size: [innerWidth, innerHeight], pixelRatio: renderer.getPixelRatio() };
  await wait(2000);
  slowFrames = [];
  // Walks down the hall between the tables and the columns, then turns and walks back.
  const hall = current.name === 'hall' || current.name === 'gallery';
  player.place(hall ? (current.name === 'gallery' ? 2.6 : 2.2) : 0, 0, hall ? 2.6 : 1.8, Math.PI * (hall ? 1 : 0), 0);
  recording = [];
  syncCamera();
  player.keyDown('KeyW');
  player.keyDown('ShiftLeft');
  for (let k = 0; k < 30; k++) await wait(100);
  for (let k = 0; k < 20; k++) {
    player.look(-Math.PI / 20 / (LOOK * lookSpeed), 0);
    await wait(100);
  }
  for (let k = 0; k < 30; k++) await wait(100);
  player.clearKeys();
  out.walk = stats(recording);
  await wait(500);
  // Glides to a book far away, then to another.
  const books = current.bookSet.books;
  const targets = hall ? [books.length - 30, Math.floor(books.length * 0.35)] : [0, books.length - 1];
  recording = [];
  for (const t of targets) {
    await new Promise((resolve) => startGlide(current.viewFor(t, camera.position), resolve));
    await wait(1500);
    selection.release();
    await wait(600);
  }
  out.glide = stats(recording);
  recording = null;
  out.slowFrames = slowFrames.sort((a, b) => b.ms - a.ms).slice(0, 12);
  out.uploads = current.bookSet.uploads;
  out.atlasTiming = Object.fromEntries(Object.entries(current.bookSet.timing).map(([k, v]) => [k, +v.toFixed(1)]));
  out.calls = renderer.info.render.calls;
  out.triangles = renderer.info.render.triangles;
  window.__bench = out;
  console.log('bench', JSON.stringify(out));
}

// --- Recorded runs: a trace (traces/NAME.json, src/trace.js) played in real time. The run
// measures every frame (the time between animation frames) and checks the movement of each frame.
// The result goes to window.__run and the console. `start=ANCHOR` overrides the start of the trace,
// for example `start=gallery1` for the first floor of the hall. ---
let run = null;
async function startRun(name, { delay = 1500 } = {}) {
  const trace = await (await fetch(new URL(`../traces/${name}.json`, import.meta.url))).json();
  await new Promise((r) => setTimeout(r, delay));
  const places = anchors(current.name, current.plan);
  const startName = params.get('start') ?? trace.start ?? 'spawn';
  const start = places[startName] ?? (startName.startsWith('floor') ? floorStart(current.plan, Number(startName.slice(5))) : null);
  if (!start) throw new Error(`no anchor ${startName} in ${current.name}`);
  glide = null;
  if (selection.busy) selection.finish();
  player.place(start.x, start.y, start.z, start.yaw, start.pitch ?? 0);
  syncCamera();
  const mouse = { yaw: 0, pitch: 0 };
  const placesOf = () => current.runs ?? current.rooms ?? [];
  const app = {
    lookSpeed,
    keyDown,
    keyUp: (c) => player.keyUp(c),
    mouse(dx, dy) {
      if (glide || selection.busy) return;
      const y0 = player.yaw, p0 = player.pitch;
      player.look(dx, dy);
      mouse.yaw += player.yaw - y0;
      mouse.pitch += player.pitch - p0;
    },
    pose,
    anchor: (n) => places[n],
    glideToBook: (i) => startGlide(current.viewFor(i, camera.position)),
    glideToRoom: (k) => placesOf().length && startGlide(current.viewForRoom(placesOf()[k], camera.position)),
    search: (i) => goToBook(i),
    take(spec) {
      const i = spec === 'aimed' ? aimed()?.book : spec;
      if (i !== undefined) selection.start(current, i);
    },
    putBack: () => selection.release(),
    get gliding() { return !!glide; },
    get taking() { return selection.busy && !selection.active.back; },
    get bookCount() { return current.bookSet.books.length; },
    get roomCount() { return placesOf().length; },
  };
  const runner = new TraceRunner(trace, app);
  const rec = [], deltas = [], glidePen = [];
  // Marks for a DevTools performance trace of the run (frames.mjs).
  performance.mark('run-start');
  let t = 0, lastNow = null;
  const out = { trace: name, scene: current.name, books: current.count, start: startName, size: [innerWidth, innerHeight], pixelRatio: renderer.getPixelRatio() };
  return new Promise((resolve) => {
    run = {
      frame(dt, now) {
        if (lastNow !== null) deltas.push(now - lastNow);
        lastNow = now;
        mouse.yaw = mouse.pitch = 0;
        t += dt;
        runner.frame(dt);
      },
      after(dt) {
        const p = pose();
        recordFrame(rec, { t, dt, pose: p, player, world: current.world, gliding: !!glide, glideMax: glide ? glide.maxSpeed : 0, taking: app.taking, mouseYaw: mouse.yaw, mousePitch: mouse.pitch });
        if (glide) glidePen.push(current.world.penetration(p.x, p.z, p.y - 1.65, 0.2));
        if (!runner.done) return;
        performance.mark('run-end');
        run = null;
        const ms = deltas.slice(3);
        const sorted = [...ms].sort((a, b) => a - b);
        const refresh = sorted[Math.floor(sorted.length / 2)];
        out.frames = ms.length;
        out.seconds = +t.toFixed(1);
        out.refreshMs = +refresh.toFixed(2);
        out.p99Ms = +sorted[Math.floor(sorted.length * 0.99)].toFixed(2);
        out.maxMs = +sorted.at(-1).toFixed(2);
        out.missed = ms.filter((d) => d > refresh * 1.5).length;
        out.slowest = [...ms.entries()].sort((a, b) => b[1] - a[1]).slice(0, 8).map(([i, d]) => [+rec[i + 3]?.t.toFixed(2), +d.toFixed(1)]);
        const checked = checkFrames(rec, { label: name });
        out.movement = { failures: checked.failures, ...checked.stats, ...walkTimes(rec), glideMaxPen: +Math.max(0, ...glidePen).toFixed(3) };
        out.traceFailures = runner.failures;
        out.pass = out.missed === 0 && !checked.failures.length && !runner.failures.length;
        // The camera every quarter second, for the repeat check of realism.mjs.
        out.poses = rec.filter((r, k) => k === 0 || Math.floor(r.t * 4) !== Math.floor(rec[k - 1].t * 4)).map((r) => ({ x: r.x, y: r.y, z: r.z, yaw: r.yaw, pitch: r.pitch }));
        window.__run = out;
        console.log('run', JSON.stringify({ ...out, poses: out.poses.length }));
        resolve(out);
      },
    };
  });
}

async function main() {
  try {
    await loadFonts();
    $('status').textContent = 'Loading the textures and the models…';
    await loadAssets(renderer);
    mats = makeMaterials();
    let first = params.get('scene');
    if (first === 'auto') first = tierFor(bookCount ?? 22);
    if (!BUILDERS[first]) first = 'nook';
    await enterScene(first);
    $('enter').disabled = false;
    $('enter').textContent = 'Enter the library';
    $('enter').addEventListener('click', () => canvas.requestPointerLock());
    if (params.has('view') || params.has('find') || params.has('bench')) $('start').style.display = 'none';
    requestAnimationFrame(frame);
    if (params.get('find')) {
      setTimeout(() => {
        const r = findBooks(params.get('find'));
        if (r.length) goToBook(r[0]);
      }, 600);
    }
    if (params.get('bench') === '1') bench();
    if (params.get('run')) startRun(params.get('run'));
    window.__app = { bench, startRun, THREE, renderer, scene, camera, look, get current() { return current; }, get envScale() { return scene.environmentIntensity / current.envIntensity; }, get player() { return player; }, get glide() { return glide; }, selection, enterScene, findBooks, goToBook, startGlide, aimed, pick, applyView, tick: update };
    window.__ready = true;
  } catch (err) {
    console.error(err);
    $('status').textContent = String(err.message ?? err);
  }
}
main();
