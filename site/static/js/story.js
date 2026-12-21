// The motion of the landing page and the features page (site/static/css/story.css). The page
// works without this script: each step of the story is then a plain section. With reduced
// motion (the class "still"), only the top bar and the features navigation run.
//
// The checks of a change of the motion (docs/website/site.md, "The story of the landing page"):
// - Every stop: a screenshot at each stop at 1280 × 800, 1366 × 768, 1920 × 1080, 1024 × 768,
//   768 × 1024, 390 × 844, 375 × 667, and 360 × 640. At each stop, the .step-body of the open
//   step has its clientHeight equal to its scrollHeight, and no text or part of the window is
//   cut or covered.
// - The first paint looks like the top of the story after this script runs: record the load in
//   headless Chrome (Page.startScreencast) with a 4 × slower CPU and a slow network, and
//   compare the first frame with a frame at 3 s.
// - The cost: in headless Chrome at 390 × 844 with a 4 × slower CPU, scroll the whole landing
//   page in 35 s and record a trace. Compare the main frames and the raster time with the build
//   before the change, and compare screenshots of both builds at the still places of the
//   story, pixel by pixel, at several sizes and in both themes.
// - The look: screenshots at places of the story at 1280 × 800 and 390 × 844, in both themes.
//   Each layer of the window has isolation: isolate, so a z-index inside a layer cannot rise
//   over another layer.
(() => {
  const root = document.documentElement;
  const still = root.classList.contains("still");
  const clamp = (v, a, b) => Math.min(Math.max(v, a), b);
  const ease = (t) => 1 - Math.pow(1 - t, 3);
  const put = window.ReadwynLive ? window.ReadwynLive.put : (el, k, v) => el.style.setProperty(k, v);

  // The top bar gets a surface once the page scrolls.
  const bar = document.querySelector("[data-topbar]");
  const onBar = () => bar && bar.classList.toggle("scrolled", scrollY > 8);

  // Reveal on entry.
  const io = new IntersectionObserver((es) => {
    for (const e of es) if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); }
  }, { rootMargin: "0px 0px -10% 0px" });
  document.querySelectorAll(".rv").forEach((el) => io.observe(el));

  // The features navigation: the part on screen is the current one.
  const seg = document.querySelector("[data-seg]");
  if (seg) {
    const links = [...seg.querySelectorAll("a")];
    const pill = seg.querySelector(".seg-pill");
    const mark = (a) => {
      links.forEach((l) => l.classList.toggle("on", l === a));
      if (a && pill) { pill.style.setProperty("--x", a.offsetLeft + "px"); pill.style.setProperty("--w", a.offsetWidth + "px"); }
    };
    const parts = links.map((l) => document.querySelector(l.getAttribute("href")));
    const po = new IntersectionObserver(() => {
      let cur = links[0];
      parts.forEach((p, i) => { if (p && p.getBoundingClientRect().top < innerHeight * 0.45) cur = links[i]; });
      mark(cur);
    }, { threshold: [0, 0.2, 0.5, 0.8, 1], rootMargin: "-40% 0px -40% 0px" });
    parts.forEach((p) => p && po.observe(p));
    mark(links[0]);
    addEventListener("resize", () => mark(seg.querySelector("a.on")));
  }

  // The spotlight of a card follows the pointer.
  document.querySelectorAll(".bx").forEach((c) => c.addEventListener("pointermove", (e) => {
    const r = c.getBoundingClientRect();
    c.style.setProperty("--mx", (e.clientX - r.left) + "px");
    c.style.setProperty("--my", (e.clientY - r.top) + "px");
  }));

  addEventListener("scroll", onBar, { passive: true });
  onBar();

  // The 3D library (the component library_still, site/templates/live.html): its section opens
  // from a card to the whole screen (--wo), the view moves in a little with the scroll (--wp),
  // and a caption shows over its part of the section. Each value goes on the element that uses
  // it, and while the view moves, it is a layer of its own ("wm"): the browser scales the
  // picture that it has and does not paint the photo again in each frame.
  if (!still) document.querySelectorAll("[data-walk]").forEach((sec) => {
    const caps = [...sec.querySelectorAll("[data-at]")].map((li) => [li, ...li.dataset.at.split(",").map(Number)]);
    const stick = sec.querySelector(".walk-stick"), view = sec.querySelector(".walk-v");
    let wmT = 0;
    const onScroll = () => {
      const r = sec.getBoundingClientRect(), vh = innerHeight;
      if (r.bottom < -vh || r.top > 2 * vh) return;
      const p = clamp(-r.top / (r.height - vh), 0, 1);
      const wo = ease(clamp((vh - r.top) / vh, 0, 1)).toFixed(4), wp = p.toFixed(4);
      if (view && (wo !== view.style.getPropertyValue("--wo") || wp !== view.style.getPropertyValue("--wp"))) {
        view.classList.add("wm");
        clearTimeout(wmT);
        wmT = setTimeout(() => view.classList.remove("wm"), 240);
      }
      if (stick) put(stick, "--wo", wo);
      if (view) { put(view, "--wo", wo); put(view, "--wp", wp); }
      caps.forEach(([li, a, b]) => { li.classList.toggle("on", p >= a && p < b); li.classList.toggle("past", p >= b); });
    };
    addEventListener("scroll", onScroll, { passive: true });
    addEventListener("resize", onScroll);
    onScroll();
  });

  if (still) return;

  const story = document.querySelector("[data-story]");
  const steps = story ? [...story.querySelectorAll(".step")] : [];
  const rail = story ? [...story.querySelectorAll(".story-rail li")] : [];
  const par = [...document.querySelectorAll("[data-par]")];
  // --py goes on each element that uses it (story.css, "--py"): on a card, and on each cover
  // of the finale.
  for (const el of par) el._py = el.classList.contains("fin-cloud") ? [...el.querySelectorAll(".fc")] : [el];
  const flow = story && story.querySelector("[data-flow]");
  if (story) root.classList.add("staged");

  // cur is the place of the story in steps (from -0.62 to 5.4, ReadwynLive.flow). pos is the
  // place of the scroll: from -1 at the top of the page to 0 when the stage sticks, then 0 to
  // U over the track. KEYS ties pos to cur and to the share of the stage that the window
  // fills (F): the window opens the story over the whole stage, settles in its column, and
  // fills the stage again to read and to listen. The title is above .story-track, which is
  // 1140vh high; its .story-stage sticks to the top of the screen (story.css). While the
  // window fills the stage, the contents are hidden (--ix), and the caption .stage-cap names
  // the step. place() sets the left, top, and width of .flow-col; .flow-slot keeps the place
  // of the column.
  const KEYS = [
    // pos, cur, F
    [0, -0.62, 1],
    [0.5, -0.5, 1], // the files fall in
    [1.6, -0.04, 1], // "Drop to add", the books come in
    [2.4, 0.3, 0], // the window settles in its column
    [3.0, 0.45, 0],
    [4.0, 1.0, 0], // Find
    [5.0, 1.9, 0], // the cover opens into the reader
    [5.7, 2.06, 1], // Read, over the whole stage
    [6.7, 2.3, 1],
    [7.4, 2.55, 0],
    [8.4, 3.45, 0], // Mark
    [9.1, 3.74, 1], // Listen, over the whole stage, in the dark
    [10.6, 4.3, 1],
    [11.3, 4.56, 0],
    [12.3, 5.1, 0], // Sync
    [13.0, 5.4, 0],
  ];
  const U = KEYS[KEYS.length - 1][0];
  const smooth = (t) => t * t * (3 - 2 * t);
  const keyAt = (u) => {
    for (let j = 1; j < KEYS.length; j++) {
      if (u > KEYS[j][0]) continue;
      const [u0, p0, f0] = KEYS[j - 1], [u1, p1, f1] = KEYS[j];
      const t = clamp((u - u0) / (u1 - u0), 0, 1);
      return [p0 + (p1 - p0) * t, f0 + (f1 - f0) * smooth(t)];
    }
    return [KEYS[KEYS.length - 1][1], KEYS[KEYS.length - 1][2]];
  };
  const track = story && story.querySelector("[data-track]");
  const stage = story && story.querySelector(".story-stage");
  const col = flow && flow.querySelector(".flow-col");
  const slot = flow && flow.querySelector(".flow-slot");
  // The elements that use the values of the scroll (story.css, "The story, staged").
  const win = flow && flow.querySelector(".flow-win");
  const screen = flow && flow.querySelector(".flow-screen");
  // The app in the window and its shadow, layers of their own while the window changes its size
  // (story.css, "wm" and "shm").
  const inner = screen && screen.querySelector(".screen-in");
  const shEl = win && win.querySelector(".flow-sh");
  let wmT = 0, moving = false, shBase = 1;
  // The glow under the window: the size of the window under the title, scaled with the window
  // (story.css, ".flow-glow").
  const glow = flow && flow.querySelector(".flow-glow");
  let glowW = 0;
  // The files that fall into the window, layers of their own while they move (story.css, "fm").
  const files = flow && flow.querySelector(".flow-files");
  let fmT = 0;
  const heroEls = flow ? [win, flow.querySelector(".floaters"), flow.querySelector(".flow-glow")].filter(Boolean) : [];
  const dark = story && story.querySelector(".story-dark");
  const railEl = story && story.querySelector(".story-rail");
  let pos = -1, goal = -1, cur = KEYS[0][1], ci = -1, running = false, shown = NaN;

  // A wheel moves the page in steps, so there the story glides after the scroll. A finger
  // moves the page smoothly and the phone carries it on after the flick: there the story
  // follows the scroll at once. A glide on top of that momentum makes the stage trail the
  // finger and drift on after it stops.
  const glide = matchMedia("(hover: hover) and (pointer: fine)").matches;

  // The places that change only with the size of the window, measured again on a resize
  // (dims): the size of the stage (W × Hh, 100svh high), the width of the window (vw), the
  // height of the track (th), and the column of the window in the stage (colBox).
  let W = 0, Hh = 0, vw = 0, th = 0, colBox = null, capH = 0;

  // The contents of the story (.story-index): each step is a line of the contents, and the step
  // of the place opens into its headline and its text. The sizes come from the page, measured
  // again when the fonts or the window change.
  const index = story && story.querySelector("[data-index]");
  const parts = steps.map((el) => {
    const h2 = el.querySelector("h2");
    // Each word of the headline inks in on its own.
    const ws = [];
    const walk = (n) => [...n.childNodes].forEach((c) => {
      if (c.nodeType !== 3) { walk(c); return; }
      const frag = document.createDocumentFragment();
      c.textContent.split(/(\s+)/).forEach((t) => {
        if (!t) return;
        if (/^\s+$/.test(t)) { frag.append(t); return; }
        const w = document.createElement("span");
        w.className = "w";
        w.textContent = t;
        ws.push(w);
        frag.append(w);
      });
      c.replaceWith(frag);
    });
    if (index) walk(h2);
    return { el, h2, ws, k: el.querySelector(".step-k"), body: el.querySelector(".step-body"), kh: 0, hh: 0, bh: 0 };
  });
  // All reads come before all writes: a read after a write makes the browser lay out the page
  // again (docs/website/site.md, "Reads before writes"). dims() makes the reads that change
  // only with the size of the window, so a frame of the scroll reads only the place of the
  // track.
  let ih = 0;
  // The place of the story (pos) where the story comes to the place cur (KEYS, inverted).
  const posOf = (c) => {
    for (let j = 1; j < KEYS.length; j++) {
      const [u0, p0] = KEYS[j - 1], [u1, p1] = KEYS[j];
      if (c <= p1) return u0 + (u1 - u0) * clamp((c - p0) / (p1 - p0), 0, 1);
    }
    return U;
  };
  // The stops of the story (cur): the story comes to rest only there (page, below), and the
  // motion of the step is done at each stop (live.js, flow). The first stop has the files in
  // the window and the drop card, over the whole stage; the second has the 1,206 books added.
  // live.js (flow) gives the times of the motion in cur: if a time changes there, check that
  // each stop is still after the motion of its step.
  const STOPS = [-0.08, 0.5, 1.08, 2.25, 3.31, 3.93, 5.4];
  const STOP_STEP = [0, 0, 1, 2, 3, 4, 5];
  // The contents follow ci, not cur: ci holds each step still for 0.06 around its stop, so
  // the text of the step is open all the way at its stop (--o is 1). A text that is not open
  // all the way is cut at its foot.
  // The last stop of each step holds it.
  const CI = [];
  STOPS.forEach((c, j) => { if (STOP_STEP[j + 1] !== STOP_STEP[j]) CI.push([c - 0.06, STOP_STEP[j]], [c + 0.06, STOP_STEP[j]]); });
  const ciOf = (c) => {
    if (c <= CI[0][0]) return c - CI[0][0];
    for (let j = 1; j < CI.length; j++) {
      const [c0, i0] = CI[j - 1], [c1, i1] = CI[j];
      if (c <= c1) return i0 + (i1 - i0) * (c - c0) / (c1 - c0);
    }
    return CI[CI.length - 1][1];
  };
  // The clock of a run of the paging: the seconds that each part of the story takes, so that
  // each motion of the window plays at a pace that the eye can follow. HERO: the title goes and
  // the window comes up under it. CLOCK: [cur, the seconds from the last place to this one].
  const HERO = 0.9;
  const CLOCK = [
    [-0.62, 0], [-0.5, 0.5], [-0.1, 1.4], [-0.08, 0.1], // the files fall in
    [0.02, 0.25], [0.4, 2.0], [0.5, 0.4], // the 1,206 books come in, the window to its column
    [0.72, 0.35], [0.98, 1.0], [1.08, 0.25], // "Midd"
    [1.2, 0.15], [1.84, 1.0], [1.95, 0.25], [2.06, 0.45], [2.2, 0.8], [2.25, 0.15], // the cover opens, the notes
    [2.36, 0.25], [2.55, 0.55], [3.06, 1.0], [3.21, 0.5], [3.31, 0.15], // the highlight, the Notebook
    [3.62, 0.55], [3.74, 0.35], [3.93, 0.45], // the night
    [4.38, 0.6], [4.5, 0.2], [4.86, 0.75], [4.92, 0.1], [5.12, 1.1], [5.34, 1.0], [5.4, 0.15], // Sync
  ];
  for (let j = 1; j < CLOCK.length; j++) CLOCK[j][1] += CLOCK[j - 1][1];
  // The clock at the place of the story pos, and the place at the clock tc.
  const clockAt = (pos) => {
    if (pos <= 0) return (pos + 1) * HERO;
    const c = keyAt(pos)[0];
    for (let j = 1; j < CLOCK.length; j++) {
      const [c0, t0] = CLOCK[j - 1], [c1, t1] = CLOCK[j];
      if (c <= c1) return HERO + t0 + (t1 - t0) * clamp((c - c0) / (c1 - c0), 0, 1);
    }
    return HERO + CLOCK[CLOCK.length - 1][1];
  };
  const posAtClock = (tc) => {
    if (tc <= HERO) return tc / HERO - 1;
    tc -= HERO;
    for (let j = 1; j < CLOCK.length; j++) {
      const [c0, t0] = CLOCK[j - 1], [c1, t1] = CLOCK[j];
      if (tc <= t1) return posOf(c0 + (c1 - c0) * clamp((tc - t0) / (t1 - t0), 0, 1));
    }
    return U;
  };
  let trackTop = 0;
  const dims = () => {
    if (!track) return;
    W = stage.clientWidth; Hh = stage.clientHeight; vw = innerWidth; th = track.offsetHeight;
    if (slot) {
      const st = stage.getBoundingClientRect(), sr = slot.getBoundingClientRect();
      colBox = { l: sr.left - st.left, t: sr.top - st.top, w: sr.width };
    }
    if (index) {
      ih = index.clientHeight;
      for (const p of parts) {
        p.kh = p.k.offsetHeight;
        p.hh = p.h2.offsetHeight;
        p.bh = p.body.scrollHeight;
      }
      for (const p of parts) put(p.body, "--bh", String(p.bh));
    }
    trackTop = track.getBoundingClientRect().top + scrollY;
    capH = capMax();
    if (glow) {
      // The box of .flow-glow (inset: 6% 4% -8%) in the window under the title.
      const gut = clamp(W * 0.04, 16, 48), hw = +Math.min(1120, W - 2 * gut).toFixed(1), hh = (hw * 660) / 1040;
      glowW = hw;
      put(glow, "left", (0.04 * hw).toFixed(3) + "px");
      put(glow, "top", (0.06 * hh).toFixed(3) + "px");
      put(glow, "width", (0.92 * hw).toFixed(3) + "px");
      put(glow, "height", (1.02 * hh).toFixed(3) + "px");
      put(glow, "transform-origin", `${(-0.04 * hw).toFixed(3)}px ${(-0.06 * hh).toFixed(3)}px`);
    }
    shown = NaN;
  };
  parts.forEach((p, i) => p.el.addEventListener("click", (e) => {
    if (!index || p.el.classList.contains("on")) return;
    e.preventDefault();
    toStep(i);
  }));
  const layout = (vw) => {
    const narrow = vw <= 760;
    const lo = narrow ? 0.5 : 0.42, gap = narrow ? 20 : 30;
    const ys = [], hs = [];
    let y = 0;
    const rows = parts.map((p, i) => {
      // f: 1 while the step is the place, 0 a little more than half a step away. The last step
      // stays open to the end of the story, where the stage lets go of the screen.
      const d = i === parts.length - 1 ? Math.max(0, i - ci) : Math.abs(ci - i);
      const f = smooth(clamp((0.62 - d) / 0.4, 0, 1));
      const o = smooth(clamp((f - 0.35) / 0.65, 0, 1));
      const hs1 = lo + (1 - lo) * f;
      const h = p.kh + 10 + 12 * f + p.hh * hs1 + p.bh * o;
      ys.push(y); hs.push(h);
      y += h + gap;
      return { f, o, hs1 };
    });
    // The point of the column between the middles of the two steps around the place stays at
    // the middle of the column.
    const k = clamp(Math.floor(ci), 0, parts.length - 2), fr = clamp(ci - k, 0, 1);
    const mid = (i) => ys[i] + hs[i] / 2;
    const t0 = ih / 2 - (mid(k) + (mid(k + 1) - mid(k)) * fr);
    // The step at its stop clears the fades at the edges of the contents (story.css,
    // .story-index, mask-image) if there is room: the list moves by the least that clears them.
    const short = Hh <= 700;
    const fadeT = narrow ? (short ? 84 : 116) : 168, fadeB = narrow ? (short ? 40 : 84) : 140;
    const clear = (i) => {
      const a = ys[i] + t0, b = a + hs[i];
      if (a < fadeT) return Math.min(fadeT - a, Math.max(0, ih - fadeB - b));
      if (b > ih - fadeB) return -Math.min(b - (ih - fadeB), Math.max(0, a - fadeT));
      return 0;
    };
    const t = t0 + clear(k) * (1 - fr) + clear(k + 1) * fr;
    parts.forEach((p, i) => {
      const { f, o, hs1 } = rows[i];
      const el = p.el;
      // The place of the line is its own transform, not a value that its words inherit: the
      // whole column glides in each frame, and a value that passes down makes the browser
      // compute the style of each word again.
      put(el, "transform", `translate3d(0, ${(ys[i] + t).toFixed(1)}px, 0)`);
      // Each value goes on the part that uses it: a value on the step passes down to each word.
      put(p.k, "--f", f.toFixed(3));
      put(p.body, "--o", o.toFixed(3));
      put(p.h2, "--hs", hs1.toFixed(4));
      put(p.h2, "--hm", (p.hh * (hs1 - 1)).toFixed(1));
      const n = p.ws.length, w = f * (n + 2);
      p.ws.forEach((wd, j) => put(wd, "--wi", clamp(w - j - 1, 0, 1).toFixed(2)));
      p.el.classList.toggle("on", f > 0.5);
    });
  };

  const measure = () => {
    if (!track) return;
    const r = track.getBoundingClientRect();
    const intro = Math.max(1, r.top + scrollY);
    goal = r.top > 0 ? -clamp(r.top / intro, 0, 1) : clamp(-r.top / (th - Hh), 0, 1) * U;
  };

  // The caption of the step while the window fills the stage, and the Listen button, which
  // goes into it while the reader reads aloud over the whole stage.
  const cap = story && story.querySelector("[data-cap]");
  const lbtn = story && story.querySelector("[data-listen]");
  const lhome = lbtn && [lbtn.parentNode, lbtn.nextSibling];
  let capN = -1;
  const caption = (n, on) => {
    if (n !== capN) {
      capN = n;
      const p = parts[n];
      cap.querySelector("[data-capk]").textContent = p.k.textContent.replace(/\s+/g, " ").trim();
      cap.querySelector("[data-caph]").innerHTML = [...p.h2.querySelectorAll(".ln")].map((l) => l.innerHTML).join(" ");
    }
    cap.classList.toggle("on", on);
    if (!lbtn) return;
    const inCap = lbtn.parentNode === cap.querySelector("[data-capx]");
    if (on && n === 4 && !inCap) cap.querySelector("[data-capx]").append(lbtn);
    else if ((!on || n !== 4) && inCap) lhome[0].insertBefore(lbtn, lhome[1]);
  };
  // The height of the tallest caption: Listen, with its button. On a resize only (dims).
  const capMax = () => {
    if (!cap || W > 760) return 0;
    const n = capN, on = cap.classList.contains("on");
    capN = -1;
    caption(4, true);
    const hgt = cap.offsetHeight;
    capN = -1;
    caption(n < 0 ? 0 : n, on);
    if (n < 0) capN = -1;
    return hgt;
  };

  // The place of the window: under the title (h), over the stage (F), or in its column.
  const place = (h, F, P) => {
    const ar = 660 / 1040;
    const gut = clamp(W * 0.04, 16, 48), hw = Math.min(1120, W - 2 * gut);
    const c = colBox;
    // Over the stage, the window starts under the bar of the site and fills the width; it may
    // run off the foot of the stage by an eighth of its height, never more.
    // z: 0 over the library, 1 over the reader. The library fills the width of the stage and
    // may run off its foot by an eighth. The reader keeps all of its page: it stops above the
    // caption, and on a phone it comes close on its right page, where the marks and the voice are.
    const z = smooth(clamp((P - 1.6) / 0.3, 0, 1)), top = 72;
    let f;
    if (W > 760) {
      const fit = (Hh - top) / ar, lib = Math.max(Math.min(fit, W), Math.min(W, fit * 1.12));
      const fw = lib + (Math.min(W - 2 * gut, (Hh - top - 84) / ar) - lib) * z;
      f = { l: (W - fw) / 2, t: top, w: fw };
    } else {
      // The window stays under the bar of the site and above the tallest caption (capMax).
      const bot = Hh - 50 - capH - 12;
      const fw = Math.min(W * (1 + z), (Hh - 150) / ar, (bot - top) / ar);
      f = { l: ((W - fw) / 2) * (1 - z) + (W - fw * 0.985) * z, t: Math.max(top, Math.min((Hh - fw * ar) / 2, bot - fw * ar)), w: fw };
    }
    const he = { l: (W - hw) / 2, t: 28, w: hw };
    const mix = (a, b, k) => ({ l: a.l + (b.l - a.l) * k, t: a.t + (b.t - a.t) * k, w: a.w + (b.w - a.w) * k });
    const r = mix(mix(c, f, F), he, h);
    const w = r.w.toFixed(1) + "px";
    // --full: the window has lost its corners and its shadow to the edges of the stage.
    const full = F * (1 - h) * (W > 760 ? 1 - z : 1);
    // While the window changes its size, the app in it and its shadow are layers of their own
    // (story.css, "wm" and "shm"); 240 ms after the last change, the window is still again.
    // A blur, a shadow, or a photo that the browser paints again in each frame costs more
    // than the rest of the frame: as a layer, the browser moves the picture that it has. When
    // the class goes, the browser paints the element again at its new size, so a still page
    // is the same as without the layers.
    // On a phone only: on a wide screen, the browser can keep the picture of the last frame
    // after the window stops, and the type of the app comes out a little different.
    if (inner && shEl && W <= 760 && w !== col.style.width) {
      if (!moving) {
        moving = true;
        shBase = r.w;
        put(shEl, "width", w);
        put(shEl, "height", (r.w * ar).toFixed(1) + "px");
        put(shEl, "border-radius", (12 * (1 - full)).toFixed(2) + "px");
        win.classList.add("shm");
      }
      clearTimeout(wmT);
      wmT = setTimeout(() => {
        moving = false;
        inner.classList.remove("wm");
        win.classList.remove("shm");
      }, 240);
    }
    if (moving) {
      // Under the title the window leans back in 3D, and there the browser would scale up a
      // small picture of the app: there the app is painted in each frame.
      inner.classList.toggle("wm", h === 0);
      put(shEl, "transform", `scale(${(r.w / shBase).toFixed(4)})`);
      put(shEl, "opacity", (1 - full).toFixed(3));
    }
    put(col, "left", r.l.toFixed(1) + "px");
    put(col, "top", r.t.toFixed(1) + "px");
    put(col, "width", w);
    for (const el of heroEls) put(el, "--hero", h.toFixed(4));
    if (glow && glowW && h > 0) put(glow, "transform", `scale(${(+r.w.toFixed(1) / glowW).toFixed(5)})`);
    if (screen) put(screen, "--full", full.toFixed(3));
  };

  const apply = () => {
    // Reads before writes (docs/website/site.md, "Reads before writes"): the places of the
    // cards ([data-par]) and of the track come first, before this frame writes a style, then
    // ReadwynLive.flow reads its places, and place() moves the window after that. A read after
    // a write makes the browser compute the styles and the layout of the page again, and
    // Lighthouse counts that time as TBT. The other places are from dims().
    const vh = innerHeight;
    const tilt = [];
    for (const el of par) {
      const r = el.getBoundingClientRect();
      if (r.bottom >= -200 && r.top <= vh + 200) tilt.push([el, clamp((r.top + r.height / 2 - vh / 2) / vh, -1, 1)]);
    }
    // The story changes only when its place changes: off the track, the scroll moves only the
    // cards.
    if (track && pos !== shown) {
      shown = pos;
      const h = smooth(clamp(-pos, 0, 1));
      const [P, F] = keyAt(Math.max(pos, 0));
      cur = P;
      ci = ciOf(P);
      // The screens read their own places (live.js) before the window moves.
      const f0 = files && files.style.getPropertyValue("--f");
      if (flow && window.ReadwynLive) window.ReadwynLive.flow(flow, cur);
      if (col && colBox) place(h, F, P);
      if (files && (moving || files.style.getPropertyValue("--f") !== f0)) {
        files.classList.add("fm");
        clearTimeout(fmT);
        fmT = setTimeout(() => files.classList.remove("fm"), 240);
      }
      // Under the title, the chips float around the window; once the window leaves the
      // title, they and the glow are gone, and so is their motion.
      story.classList.toggle("settled", h === 0);
      // The contents come in only when the window is almost in its column, so that no line of
      // them is under the window while it moves.
      const ix = smooth(clamp(1 - F / 0.3, 0, 1)) * (1 - h);
      for (const el of [index, railEl]) if (el) put(el, "--ix", ix.toFixed(3));
      story.classList.toggle("ix-off", ix < 0.5);
      const capo = clamp((F * (1 - h) - 0.6) / 0.3, 0, 1);
      if (cap) put(cap, "--capo", capo.toFixed(3));
      if (cap) caption(clamp(Math.round(ci), 0, parts.length - 1), capo > 0.5);
      // --dk: the night of Listen, on the stage, the contents, the rail, and the caption.
      steps.forEach((el, i) => {
        if (!el.classList.contains("step-dark")) return;
        const dk = ease(clamp((0.62 - Math.abs(cur - i)) / 0.24, 0, 1)).toFixed(3);
        for (const d of [dark, index, railEl, cap]) if (d) put(d, "--dk", dk);
        // While the night comes or goes, it is a layer of its own (story.css, "dkm").
        if (dark) dark.classList.toggle("dkm", dk > 0 && dk < 1);
      });
      if (index) layout(vw);
      const n = Math.round(ci);
      rail.forEach((li, i) => li.classList.toggle("on", i === n));
      // The voice gets ready when the story comes near Listen, and stops when the story
      // leaves the step. This frame knows the new place; a scroll event knows only the last.
      if (au && cur > 2.5) au.warm();
      if (au && !au.paused && (cur < 3.5 || cur > 4.5)) au.pause();
    }
    for (const [el, py] of tilt) for (const t of el._py) put(t, "--py", py.toFixed(3));
  };

  // Paging: one gesture moves the story to the next or the previous stop, and the page then
  // runs there by itself (docs/website/site.md, "Paging"). The story comes to rest only at the
  // top of the page and at STOPS. Before the first stop and after the last stop, the page
  // scrolls as usual.
  const yOf = (u) => Math.round(u < 0 ? (u + 1) * trackTop : trackTop + (u / U) * (th - Hh));
  const stops = () => [0, ...STOPS.map((c) => yOf(posOf(c)))];
  const yEnd = () => trackTop + th - Hh;
  // The place of the story (pos) at the scroll y.
  const posAt = (y) => (y < trackTop ? -1 + y / Math.max(1, trackTop) : ((y - trackTop) / (th - Hh)) * U);
  const near = 4;
  // The progress at the time t (0 to 1) of a run that starts at the speed v0 (in lengths of
  // the run for each time of the run) and ends at rest. The speed goes in a straight line from
  // v0 to its top in the first RAMP of the time, holds, and comes down to rest in the last
  // RAMP, so a long run does not rush through its middle.
  const RAMP = 0.22;
  const prog = (t, v0) => {
    const vp = (1 - (RAMP * v0) / 2) / (1 - RAMP);
    if (t < RAMP) return v0 * t + ((vp - v0) * t * t) / (2 * RAMP);
    if (t < 1 - RAMP) return (RAMP * (v0 + vp)) / 2 + vp * (t - RAMP);
    return 1 - (vp * (1 - t) * (1 - t)) / (2 * RAMP);
  };
  // The scroll goes to the stop by itself. The smooth scroll of the page (scroll-behavior) is
  // off while a gesture or a run moves the page, so each frame sets the scroll at once.
  let run = null, held = 0;
  const hold = (on) => {
    held = Math.max(0, held + (on ? 1 : -1));
    root.style.scrollBehavior = held ? "auto" : "";
  };
  const stopRun = () => { if (run) { cancelAnimationFrame(run.raf); run = null; hold(false); } };
  // A run moves on the clock of the story (CLOCK), not on the scroll, so that each part of the
  // story takes its own time. v: the speed of the scroll at the start, in px/ms, so the run
  // takes the page on from the finger without a jolt.
  const runTo = (to, v = 0) => {
    stopRun();
    const from = scrollY;
    if (Math.abs(to - from) < 1) return;
    const c0 = clockAt(posAt(from)), c1 = clockAt(posAt(to));
    const T = Math.max(350, Math.abs(c1 - c0) * 1000);
    // The speed of the start, in lengths of the run for each time of the run.
    const dc = clockAt(posAt(from + Math.sign(to - from))) - c0;
    const v0 = clamp(c1 !== c0 ? (v * Math.abs(dc) * T) / Math.abs(c1 - c0) : 0, 0, 2.5);
    hold(true);
    const t0 = performance.now();
    const step = (now) => {
      // A scroll that the run did not make (the scroll bar, a link) ends the run.
      if (Math.abs(scrollY - run.at) > 2) { stopRun(); return; }
      const t = clamp((now - t0) / T, 0, 1);
      const y = t < 1 ? yOf(posAtClock(c0 + (c1 - c0) * prog(t, v0))) : to;
      scrollTo(0, y);
      run.v = (scrollY - run.at) / Math.max(1, now - run.t);
      run.at = scrollY; run.t = now;
      if (t < 1) run.raf = requestAnimationFrame(step);
      else { run = null; hold(false); }
    };
    run = { to, at: from, t: t0, v: 0, raf: requestAnimationFrame(step) };
  };
  // The stop in the direction dir from y0, where the gesture began. y is the scroll now: a
  // gesture that went past a stop goes on to the next one, and a gesture that turned back
  // comes to the stop where it began.
  const target = (dir, y0, y) => {
    const ss = stops();
    if (dir > 0) {
      const lo = y >= y0 ? Math.max(y0 + near, y - near) : y - near;
      return ss.find((s) => s > lo);
    }
    const hi = y <= y0 ? Math.min(y0 - near, y + near) : y + near;
    return [...ss].reverse().find((s) => s < hi);
  };
  // A gesture in the direction dir from y belongs to the paging while it has a stop to go to.
  const owns = (dir, y) => {
    if (!track) return false;
    const ss = stops(), lastStop = ss[ss.length - 1];
    return dir > 0 ? y < lastStop - near : y > near && y < yEnd() + near;
  };
  const nearest = (y) => stops().reduce((a, s) => (Math.abs(s - y) < Math.abs(a - y) ? s : a));
  // A press on a step of the contents goes to the last stop of the step.
  const toStep = (i) => runTo(stops()[STOP_STEP.lastIndexOf(i) + 1]);
  // Only the landing page has the story; the features page uses the rest of this script.
  if (track) {
    const cta = document.querySelector('.story-hero a[href="#how"]');
    if (cta) cta.addEventListener("click", (e) => { e.preventDefault(); runTo(stops()[1]); });

    // A finger: the page follows the finger, and on release it runs on to the next stop in the
    // direction of the flick. A small move without speed goes back to the nearest stop. A second
    // finger or a swipe to the side leaves the gesture to the browser. The listeners of the
    // finger and the wheel are on the story only: they wait for the script, and the rest of the
    // page keeps the fast scroll of the browser.
    let tg = null;
    story.addEventListener("touchstart", (e) => {
      const t = e.touches[0];
      const was = run ? run.to : null;
      stopRun();
      tg = e.touches.length > 1 ? null : { x: t.clientX, cy: t.clientY, y0: scrollY, mine: undefined, was, pts: [] };
    }, { passive: true });
    story.addEventListener("touchmove", (e) => {
      if (!tg) return;
      if (e.touches.length > 1) { if (tg.mine) hold(false); tg = null; return; }
      const t = e.touches[0], dy = tg.cy - t.clientY, dx = tg.x - t.clientX;
      if (tg.mine === undefined) {
        if (Math.abs(dy) < 6 && Math.abs(dx) < 6) return;
        tg.mine = e.cancelable && Math.abs(dy) > Math.abs(dx) && owns(Math.sign(dy), tg.y0);
        if (tg.mine) hold(true);
      }
      if (!tg.mine) return;
      e.preventDefault();
      const y = Math.max(0, tg.y0 + dy);
      scrollTo(0, y);
      const now = performance.now();
      tg.pts.push([now, y]);
      while (tg.pts.length > 2 && now - tg.pts[0][0] > 100) tg.pts.shift();
    }, { passive: false });
    const touchEnd = () => {
      const g = tg;
      tg = null;
      if (!g) return;
      if (!g.mine) {
        // A tap on the page while it ran stops the run; the page then runs on to its stop.
        if (g.mine === undefined && g.was !== null) runTo(g.was);
        return;
      }
      hold(false);
      const y = scrollY, now = performance.now(), p = g.pts;
      let v = 0;
      if (p.length > 1 && now - p[p.length - 1][0] < 80) v = (p[p.length - 1][1] - p[0][1]) / Math.max(1, p[p.length - 1][0] - p[0][0]);
      const dir = Math.abs(v) > 0.25 ? Math.sign(v) : Math.abs(y - g.y0) > 24 ? Math.sign(y - g.y0) : 0;
      // A flick on a run in its direction goes on to the stop after the stop of the run.
      const on = dir && g.was !== null && Math.sign(g.was - g.y0) === dir;
      const to = !dir ? nearest(y) : on ? target(dir, g.was, g.was) : target(dir, g.y0, y);
      if (to !== undefined) runTo(to, Math.sign(to - y) === Math.sign(v) ? Math.abs(v) : 0);
    };
    story.addEventListener("touchend", touchEnd, { passive: true });
    story.addEventListener("touchcancel", touchEnd, { passive: true });

    // A wheel or a trackpad: one step for each gesture. The events of a gesture come close
    // together, and the inertia of a trackpad sends more of them with smaller and smaller
    // deltas, so a new gesture starts after 250 ms without an event, or, with no run, with a
    // delta that grows 300 ms after the gesture began. A new gesture on a run in its direction
    // goes on to the stop after the stop of the run.
    let wLast = 0, wAbs = 0, wStart = 0;
    story.addEventListener("wheel", (e) => {
      if (e.ctrlKey || Math.abs(e.deltaX) > Math.abs(e.deltaY) || !e.deltaY) return;
      // The time when the event was made, not when the page reads it: a busy frame delays the
      // events, and then they come together.
      const now = e.timeStamp, a = Math.abs(e.deltaY), dir = Math.sign(e.deltaY);
      const fresh = now - wLast > 250 || (!run && a > wAbs * 1.5 && a >= 4 && now - wStart > 300);
      if (fresh) wStart = now;
      wLast = now; wAbs = a;
      if (run) {
        e.preventDefault();
        if (!fresh) return;
        const base = Math.sign(run.to - scrollY) === dir ? run.to : scrollY;
        const to = target(dir, base, base);
        if (to !== undefined) runTo(to, Math.sign(run.v) === dir ? Math.abs(run.v) : 0);
        return;
      }
      if (!owns(dir, scrollY)) return;
      e.preventDefault();
      if (!fresh) return;
      const to = target(dir, scrollY, scrollY);
      if (to !== undefined) runTo(to);
    }, { passive: false });

    // The keys that scroll a page: one step for each press.
    addEventListener("keydown", (e) => {
      if (e.altKey || e.ctrlKey || e.metaKey || e.defaultPrevented) return;
      const el = e.target;
      if (el && (el.isContentEditable || /^(INPUT|TEXTAREA|SELECT|BUTTON)$/.test(el.tagName))) return;
      const k = e.key;
      const dir = k === "ArrowDown" || k === "PageDown" || (k === " " && !e.shiftKey) ? 1
        : k === "ArrowUp" || k === "PageUp" || (k === " " && e.shiftKey) ? -1 : 0;
      if (!dir) return;
      const y = run ? run.to : scrollY;
      if (!owns(dir, y)) return;
      e.preventDefault();
      const to = target(dir, y, y);
      if (to !== undefined) runTo(to);
    });

    // A scroll that the paging did not make (the scroll bar, a link, the place restored on a
    // reload) comes to the nearest stop 160 ms after it ends, if it ends inside the story.
    let idleT = 0, btn = false;
    addEventListener("pointerdown", (e) => { if (e.pointerType === "mouse") btn = true; }, { passive: true });
    addEventListener("pointerup", () => { if (btn) { btn = false; clearTimeout(idleT); idleT = setTimeout(settle, 160); } }, { passive: true });
    const settle = () => {
      if (run || tg || btn || !track) return;
      const y = scrollY, ss = stops();
      if (y <= near || y >= ss[ss.length - 1] - near || ss.some((s) => Math.abs(s - y) <= near)) return;
      runTo(nearest(y));
    };
    addEventListener("scroll", () => {
      if (run || held) return;
      clearTimeout(idleT);
      idleT = setTimeout(settle, 160);
    }, { passive: true });
  }

  let last = 0;
  const frame = (now) => {
    measure();
    // A run of the paging moves the page smoothly: the story follows it at once.
    if (glide && !run) {
      // The same glide at any rate of frames: 14 % of the way in each 1/60 s.
      const dt = last ? Math.min(now - last, 100) : 1000 / 60;
      pos += (goal - pos) * (1 - Math.pow(0.86, dt / (1000 / 60)));
      if (Math.abs(goal - pos) < 0.0005) pos = goal;
    } else pos = goal;
    last = now;
    apply();
    if (pos !== goal) requestAnimationFrame(frame); else { running = false; last = 0; }
  };
  const kick = () => { if (!running) { running = true; requestAnimationFrame(frame); } };

  addEventListener("scroll", kick, { passive: true });
  // A phone changes the height of the window when its address bar comes or goes. The stage is
  // 100svh and the story maps the scroll over the height of the stage, not of the window, so
  // the story does not jump then.
  addEventListener("resize", () => { dims(); kick(); });
  dims();
  if (index && document.fonts) document.fonts.ready.then(() => { dims(); apply(); });

  // Listen: the button of step 5 plays the voice of the app over the page of the window
  // (apply stops it when the story leaves the step).
  let au = null;
  if (flow && window.ReadwynLive) {
    flow.addEventListener("flowtick", () => window.ReadwynLive.say(flow, cur));
    const btn = story.querySelector("[data-listen]");
    if (btn && btn.dataset.times) {
      au = window.ReadwynLive.listen(flow, btn, JSON.parse(btn.dataset.times));
    }
  }
  measure();
  pos = goal;
  apply();
  // The first frame is placed: the library in the window takes its state (story.css, "placed").
  root.classList.add("placed");
})();
