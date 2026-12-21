// The realism checks of the 3D library in headless Chrome with the GPU (README.md, "Realism
// checks"):
//   node prototypes/library-3d/realism.mjs shoot [light|dark|both] [ONLY]
//     Takes a screenshot of each fixed view of realism/views.json into
//     .design-cache/library-3d/realism/shots/NAME-SCHEME.png, for ryn-realism (tools/realism).
//   node prototypes/library-3d/realism.mjs check [ONLY]
//     Runs the automatic checks of src/realism.js on each fixed view and along recorded runs, and
//     writes .design-cache/library-3d/realism/checks.json. Exits with 1 if a check fails.
// ONLY keeps the views whose name contains it. The script starts its own server (the script serve,
// tools/serve) and its own browser session, and stops both at the end. It needs chrome-devtools-axi.

import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, '..', '..');
const OUT = join(ROOT, '.design-cache', 'library-3d', 'realism');
const PORT = Number(process.env.REALISM_PORT ?? 8779);
const VIEWS = JSON.parse(readFileSync(join(HERE, 'realism', 'views.json'), 'utf8')).views;
// The recorded runs of the repeat check: one for each tier.
const RUNS = [
  { scene: 'nook', books: 150, trace: 'tour' },
  { scene: 'home', books: 600, trace: 'tour' },
  { scene: 'gallery', books: 3000, trace: 'gallery-aisles' },
  { scene: 'hall', books: 10000, trace: 'tour' },
  { scene: 'hall', books: 60000, trace: 'upper-floor' },
];

const env = {
  ...process.env,
  CHROME_DEVTOOLS_AXI_SESSION: process.env.CHROME_DEVTOOLS_AXI_SESSION ?? 'realism-check',
  CHROME_DEVTOOLS_AXI_CHROME_ARGS: '--enable-gpu --ignore-gpu-blocklist --use-angle=metal --window-size=1440,987',
};
const axi = (...args) => execFileSync('chrome-devtools-axi', args, { env, encoding: 'utf8', maxBuffer: 64 << 20 });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Evaluates an expression in the page; the expression returns a value that JSON can hold.
function evaluate(expr) {
  const text = axi('eval', expr);
  const line = text.split('\n').find((l) => l.startsWith('result: '));
  if (!line) throw new Error(text.slice(0, 400));
  let v = JSON.parse(line.slice(8));
  while (typeof v === 'string') {
    try { v = JSON.parse(v); } catch { break; }
  }
  return v;
}

async function open(query, { timeout = 300 } = {}) {
  axi('open', `http://localhost:${PORT}/prototypes/library-3d/?hud=0&dpr=1.5&${query}`);
  for (let i = 0; i < timeout; i++) {
    const r = evaluate("JSON.stringify(window.__ready === true ? 'ready' : document.getElementById('status')?.textContent ?? '')");
    if (r === 'ready') return;
    if (/error/i.test(String(r))) throw new Error(`${query}: ${r}`);
    await sleep(1000);
  }
  throw new Error(`${query}: not ready after ${timeout} s`);
}

const inPage = (body) => `(async () => { const m = await import('/prototypes/library-3d/src/realism.js'); ${body} })()`;

async function shoot(schemes, only) {
  mkdirSync(join(OUT, 'shots'), { recursive: true });
  for (const scheme of schemes) {
    for (const v of VIEWS.filter((x) => x.name.includes(only))) {
      await open(`${v.query}&scheme=${scheme}`);
      await sleep(3000);
      const file = join(OUT, 'shots', `${v.name}-${scheme}.png`);
      axi('screenshot', file);
      console.log(file);
    }
  }
}

async function check(only) {
  const results = { views: {}, runs: {} };
  let failures = 0;
  const report = (ok, message) => {
    console.log(`${ok ? 'ok  ' : 'FAIL'} ${message}`);
    if (!ok) failures++;
  };
  const scenesDone = new Set();
  for (const v of VIEWS.filter((x) => x.name.includes(only))) {
    await open(`${v.query}&scheme=light`);
    await sleep(1500);
    const r = evaluate(inPage(`return JSON.stringify({ repeats: m.repeats(), contact: m.contact(), windows: m.windows(), shimmer: m.shimmer() });`));
    // The scene checks (floating objects, texture placement) once for each scene and book count.
    const sceneKey = v.query.replace(/&view=[^&]*/, '');
    if (!scenesDone.has(sceneKey)) {
      scenesDone.add(sceneKey);
      Object.assign(r, evaluate(inPage(`return JSON.stringify({ floating: m.floating(), placement: m.placement() });`)));
    }
    await open(`${v.query}&scheme=dark`);
    await sleep(1500);
    r.windowsDark = evaluate(inPage(`return JSON.stringify(m.windows());`));
    results.views[v.name] = r;
    report(!r.repeats.repeats.length, `${v.name}: no repeated object (${r.repeats.mostVisible} objects in view)${r.repeats.repeats.length ? ': ' + r.repeats.repeats.join('; ') : ''}`);
    report(r.contact.pass, `${v.name}: the image is darker at the base of ${r.contact.passed} of ${r.contact.objects} objects`);
    report(r.windows.pass, `${v.name}: the window view has detail by day (${r.windows.note ?? `contrast ${r.windows.contrast}, edges ${r.windows.edges}`})`);
    report(r.windowsDark.pass, `${v.name}: the window view has detail at dusk (${r.windowsDark.note ?? `contrast ${r.windowsDark.contrast}, edges ${r.windowsDark.edges}`})`);
    report(r.shimmer.pass, `${v.name}: the edges do not shimmer in a slow move (mean ${r.shimmer.mean}, p99 ${r.shimmer.p99})`);
    if (r.floating) report(!r.floating.floating.length, `${sceneKey}: no floating object (${r.floating.props} objects)${r.floating.floating.length ? ': ' + r.floating.floating.join('; ') : ''}`);
    if (r.placement) {
      const p = r.placement;
      report(!p.boards.same.length, `${sceneKey}: no two touching boards share a texture placement (${p.boards.pairs} pairs)${p.boards.same.length ? ': ' + p.boards.same.slice(0, 5).join('; ') : ''}`);
      report(!p.planks.same.length, `${sceneKey}: no two neighbouring floor planks share a texture placement (${p.planks.pairs} pairs)`);
      report(!p.books.same.length, `${sceneKey}: no two neighbouring books look the same (${p.books.pairs} pairs)${p.books.same.length ? ': ' + p.books.same.slice(0, 5).join('; ') : ''}`);
    }
  }
  if (!only) {
    for (const run of RUNS) {
      const name = `${run.scene}:${run.books}:${run.trace}`;
      await open(`scene=${run.scene}&books=${run.books}&run=${run.trace}`);
      let done = false;
      for (let i = 0; i < 400 && !done; i++) {
        await sleep(1000);
        done = evaluate('JSON.stringify(!!window.__run)') === true;
      }
      if (!done) { report(false, `${name}: the run did not end`); continue; }
      // The poses stay in the page: the output of an eval is cut after about 8,000 characters.
      const r = evaluate(inPage(`return JSON.stringify(m.repeats(window.__run.poses));`));
      results.runs[name] = r;
      report(!r.repeats.length, `${name}: no repeated object along the run (${r.poses} views, at most ${r.mostVisible} objects in one)${r.repeats.length ? ': ' + r.repeats.join('; ') : ''}`);
    }
  }
  mkdirSync(OUT, { recursive: true });
  writeFileSync(join(OUT, 'checks.json'), JSON.stringify(results, null, 1));
  console.log(failures ? `${failures} checks failed` : 'all checks passed');
  return failures;
}

async function main() {
  const [cmd = 'check', ...rest] = process.argv.slice(2);
  const server = spawn(join(HERE, 'serve'), [String(PORT)], { stdio: 'ignore' });
  let code = 0;
  try {
    // The first start builds the server: wait until it answers.
    for (let i = 0; i < 600; i++) {
      if (await fetch(`http://127.0.0.1:${PORT}/`).then(() => true, () => false)) break;
      await sleep(200);
    }
    if (cmd === 'shoot') {
      const which = ['light', 'dark', 'both'].includes(rest[0]) ? rest.shift() : 'both';
      await shoot(which === 'both' ? ['light', 'dark'] : [which], rest[0] ?? '');
    } else if (cmd === 'check') {
      code = (await check(rest[0] ?? '')) ? 1 : 0;
    } else {
      console.error('usage: realism.mjs shoot [light|dark|both] [ONLY] | check [ONLY]');
      code = 2;
    }
  } catch (err) {
    console.error(err.message ?? err);
    code = 1;
  } finally {
    try { axi('stop'); } catch { /* the session may be gone */ }
    server.kill();
  }
  process.exit(code);
}
main();
