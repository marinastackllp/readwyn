// The page of the reader on the landing page (site/templates/landing.html): the visitor selects
// text, highlights it, adds a note, and listens. It follows the reader of the app
// (docs/features.md, "Highlights on the Mac", and docs/reading/listening.md): the selection
// popover opens above the selection, the popover of a highlight under it, a colour becomes the
// current colour, and a press outside closes a popover and does nothing else. Look up and Find
// need the app, so the popover here does not have them.
//
// The text of the page is one string: the paragraphs with a line break between them. The
// selection, each highlight, and the spoken word are ranges of that string, and paint() draws
// them. Nothing goes on disk.
(() => {
  "use strict";
  const root = document.querySelector("[data-page]");
  if (!root) return;
  const $ = (s) => root.querySelector(s);
  const win = $(".rd-win"), paras = [...root.querySelectorAll("[data-p]")];
  const COLOURS = ["yellow", "pink", "blue", "green"];
  // A computer can have a mouse and a touch screen: the last press decides.
  let touch = matchMedia("(hover: none)").matches;
  const texts = paras.map((p) => p.textContent.trim());
  const starts = texts.map((_, i) => texts.slice(0, i).reduce((n, t) => n + t.length + 1, 0));
  const text = texts.join("\n");

  let marks = [], next = 1, colour = "yellow", sel = null, word = null;
  // The open popover: "select", "mark", or "note", with the highlight of the last two. `fresh`
  // is a highlight that "Add note" of a selection made: Cancel deletes it.
  let pop = null;

  // ---- The text
  const icon = (n) => root.querySelector(`template[data-icon="${n}"]`).innerHTML;
  const paint = () => {
    paras.forEach((p, i) => {
      const from = starts[i], to = from + texts[i].length;
      const cuts = new Set([from, to]);
      const cut = (r) => { if (r) [r.start, r.end].forEach((o) => { if (o > from && o < to) cuts.add(o); }); };
      marks.forEach(cut); cut(sel); cut(word);
      const at = [...cuts].sort((a, b) => a - b);
      const out = [];
      const inside = (r, a, b) => r && r.start <= a && r.end >= b;
      for (let k = 0; k + 1 < at.length; k++) {
        const [a, b] = [at[k], at[k + 1]];
        const m = marks.filter((x) => inside(x, a, b)).pop();
        const s = inside(sel, a, b), w = inside(word, a, b);
        const piece = text.slice(a, b);
        if (!m && !s && !w) { out.push(document.createTextNode(piece)); continue; }
        const el = document.createElement(m ? "mark" : "span");
        el.textContent = piece;
        if (m) {
          el.className = "mk-" + m.colour[0];
          el.dataset.id = m.id;
          el.tabIndex = m.start === a || (a === from && m.start < from) ? 0 : -1;
          el.setAttribute("role", "button");
          el.setAttribute("aria-label", `${Cap(m.colour)} highlight: ${piece}`);
        }
        if (s) el.classList.add("mk-sel");
        if (w) el.classList.add("mk-say");
        out.push(el);
        if (m && m.note && m.end === b) out.push(note());
      }
      p.replaceChildren(...out);
    });
  };
  const note = () => { const t = document.createElement("template"); t.innerHTML = icon("mark"); return t.content.firstElementChild; };

  // The offset of a place of the page in the text, or null outside the paragraphs.
  const offset = (node, o) => {
    const i = paras.findIndex((p) => p.contains(node));
    if (i < 0) return null;
    const r = document.createRange();
    r.setStart(paras[i], 0);
    r.setEnd(node, o);
    return starts[i] + Math.min(r.toString().length, texts[i].length);
  };
  // The selection of the browser as a range of the text, without the spaces at its ends.
  const picked = () => {
    const s = getSelection();
    if (!s.rangeCount || s.isCollapsed) return null;
    const r = s.getRangeAt(0);
    const hit = paras.filter((p) => r.intersectsNode(p));
    if (!hit.length) return null;
    const first = paras.indexOf(hit[0]), last = paras.indexOf(hit[hit.length - 1]);
    let start = offset(r.startContainer, r.startOffset) ?? starts[first];
    let end = offset(r.endContainer, r.endOffset) ?? starts[last] + texts[last].length;
    while (start < end && /\s/.test(text[start])) start++;
    while (end > start && /\s/.test(text[end - 1])) end--;
    return end > start ? { start, end } : null;
  };

  // ---- The popovers
  const box = document.createElement("div");
  box.setAttribute("role", "dialog");
  const dots = (on, label) => COLOURS.map((c) => `<button type="button" class="dot${c === on ? " on" : ""}" data-do="colour" data-c="${c}" aria-label="${label(c)}"><span style="background:var(--hl-${c})"></span></button>`).join("");
  const Cap = (c) => c[0].toUpperCase() + c.slice(1);
  const act = (what, label) => `<button type="button" class="btn btn-sm btn-plain" data-do="${what}">${label}</button>`;
  const actIcon = (what, label) => `<button type="button" class="btn btn-sm btn-plain btn-ic" data-do="${what}" aria-label="${label}" title="${label}">${icon(what)}</button>`;
  const VIEW = {
    select: () => {
      box.className = "hp";
      box.setAttribute("aria-label", "Selection");
      box.innerHTML = dots(colour, (c) => "Highlight " + c + (c === colour ? ", current colour" : "")) + '<span class="vsep"></span>' + act("note", "Add note") + actIcon("copy", "Copy") + actIcon("hear", "Listen from here");
    },
    mark: (m) => {
      box.className = "hp" + (m.note ? " hp-note" : "");
      box.setAttribute("aria-label", m.note ? "Highlight with a note" : "Highlight");
      const row = dots(m.colour, (c) => Cap(c) + (c === m.colour ? ", current colour" : "")) + '<span class="vsep"></span>' + act("note", m.note ? "Edit note" : "Add note") + act("copy", "Copy") + (m.note ? '<span class="grow"></span>' : "") + actIcon("delete", "Delete highlight");
      box.innerHTML = m.note ? `<button type="button" class="note" data-do="note" title="Edit note">${icon("said")}<span></span></button><span class="hp-row">${row}</span>` : row;
      if (m.note) box.querySelector(".note span").textContent = m.note;
    },
    note: (m) => {
      box.className = "pop ne";
      box.setAttribute("aria-label", `Note on the ${m.colour} highlight`);
      box.innerHTML = `<span class="hp-row">${dots(m.colour, (c) => Cap(c) + (c === m.colour ? ", this highlight" : ""))}<span class="grow"></span>${actIcon("delete", "Delete highlight")}</span><textarea class="inp area" id="page-note" aria-label="Note"></textarea><span class="hp-row"><span class="xs muted">⇧Return for a new line</span><span class="grow"></span><button type="button" class="btn btn-sm" data-do="cancel">Cancel</button><button type="button" class="btn btn-sm btn-primary" data-do="save">Save note</button></span>`;
      box.querySelector("textarea").value = m.note || "";
    },
  };
  // A selection has its popover above it, a highlight under it. On a touch screen, the menu of
  // the system is above the selection, so the popover goes under it.
  const place = () => {
    if (!pop) return;
    const r = pop.kind === "select" ? sel : pop.mark;
    const range = document.createRange(), i = starts.findLastIndex((s) => s <= r.start), j = starts.findLastIndex((s) => s < r.end);
    const find = (p, o) => {
      const walk = document.createTreeWalker(p, NodeFilter.SHOW_TEXT);
      let n, last = null;
      while ((n = walk.nextNode())) { last = n; if (o <= n.length) return [n, o]; o -= n.length; }
      return [last, last.length];
    };
    range.setStart(...find(paras[i], r.start - starts[i]));
    range.setEnd(...find(paras[j], r.end - starts[j]));
    const rects = [...range.getClientRects()].filter((q) => q.width > 1);
    const w = win.getBoundingClientRect(), under = pop.kind !== "select" || (touch && !pop.first);
    const line = under ? rects[rects.length - 1] : rects[0];
    const x = Math.min(Math.max(line.left - w.left, 10), w.width - box.offsetWidth - 10);
    box.style.left = Math.max(x, 6) + "px";
    let y = under ? line.bottom - w.top + 8 : line.top - w.top - box.offsetHeight - 8;
    if (under && y + box.offsetHeight > w.height - 8) y = rects[0].top - w.top - box.offsetHeight - 8;
    box.style.top = y + "px";
  };
  const open = (kind, mark, more) => {
    pop = { kind, mark, ...more };
    VIEW[kind](mark);
    if (!box.isConnected) win.append(box);
    place();
    if (kind === "note") { const t = box.querySelector("textarea"); t.focus({ preventScroll: true }); t.setSelectionRange(t.value.length, t.value.length); }
  };
  const close = () => {
    const was = pop;
    pop = null; sel = null;
    box.remove();
    if (was?.kind === "note" && was.fresh) marks = marks.filter((m) => m !== was.mark);
    paint();
  };
  const highlight = (c) => {
    const m = { id: next++, start: sel.start, end: sel.end, colour: c, note: "" };
    colour = c;
    marks.push(m);
    sel = null;
    getSelection().removeAllRanges();
    return m;
  };
  const copy = (s) => {
    if (navigator.clipboard) { navigator.clipboard.writeText(s).catch(() => {}); return; }
    addEventListener("copy", (e) => { e.clipboardData.setData("text/plain", s); e.preventDefault(); }, { once: true });
    document.execCommand("copy");
  };
  const words = (r) => text.slice(r.start, r.end).replace(/\n/g, "\n\n");

  // ---- The guide: one line that says the next thing to try, until the visitor tried each.
  const guide = $("[data-guide]");
  const GUIDE = () => ({
    colour: "Pick a colour to highlight this line.",
    select: touch ? "Now hold a word to select it yourself." : "Now drag over any words yourself.",
    mark: `Now ${touch ? "tap" : "click"} a highlight to change it.`,
  });
  let step = "colour";
  const teach = (s) => { step = s; guide.hidden = !s; if (s) guide.textContent = GUIDE()[s]; };

  const DO = {
    colour(b) {
      const c = b.dataset.c;
      if (pop.kind === "select") {
        const first = pop.first;
        highlight(c);
        close();
        if (step === "colour" || step === "select") teach(first ? "select" : "mark");
        return;
      }
      pop.mark.colour = colour = c;
      const typed = box.querySelector("textarea")?.value;
      paint();
      open(pop.kind, pop.mark, pop);
      if (typed !== undefined) box.querySelector("textarea").value = typed;
    },
    note() {
      if (pop.kind === "select") { const m = highlight(colour); paint(); open("note", m, { fresh: true }); } else open("note", pop.mark);
      if (step) teach(step === "mark" ? "" : "select");
    },
    copy() { copy(words(pop.kind === "select" ? sel : pop.mark)); if (pop.kind === "select") close(); },
    hear() { const at = sel.start; getSelection().removeAllRanges(); close(); play(at); },
    delete() { const m = pop.mark; pop.fresh = false; marks = marks.filter((x) => x !== m); close(); },
    cancel() { const { mark, fresh } = pop; if (fresh) close(); else open("mark", mark); },
    save() {
      const m = pop.mark;
      m.note = box.querySelector("textarea").value.trim();
      pop.fresh = false;
      close();
    },
  };
  box.addEventListener("click", (e) => { const b = e.target.closest("[data-do]"); if (b) DO[b.dataset.do](b); });
  box.addEventListener("keydown", (e) => { if (e.target.matches("textarea") && e.key === "Enter" && !e.shiftKey) { e.preventDefault(); DO.save(); } });

  // ---- The pointer and the keys
  let swallow = false, down = false;
  document.addEventListener("pointerdown", (e) => {
    touch = e.pointerType === "touch";
    if (box.contains(e.target)) return;
    down = paras.some((p) => p.parentNode.contains(e.target));
    swallow = !!pop && down;
    // The first popover stays until the visitor uses the page.
    if (pop && !(pop.first && !root.contains(e.target))) {
      const first = pop.first;
      close();
      if (first && step === "colour") teach("select");
    }
  });
  const showSelection = (keep) => {
    const r = picked();
    if (!r) return false;
    sel = r;
    if (!keep) { getSelection().removeAllRanges(); paint(); }
    open("select");
    return true;
  };
  document.addEventListener("pointerup", (e) => {
    if (!down || e.pointerType === "touch") { if (e.pointerType !== "touch") down = false; return; }
    down = false;
    // The browser ends its selection after this event.
    setTimeout(() => { if (!showSelection() && !swallow) tapped(e.target); });
  });
  // A press on a highlight opens its popover. On a touch screen, only a tap is a click.
  const tapped = (t) => {
    const el = t.closest?.("[data-id]"), m = el && marks.find((x) => x.id === +el.dataset.id);
    if (!m) return;
    open("mark", m);
    if (step) teach("");
  };
  root.addEventListener("click", (e) => { if (touch && !box.contains(e.target) && !swallow && getSelection().isCollapsed) tapped(e.target); });
  let wait = 0;
  document.addEventListener("selectionchange", () => { clearTimeout(wait); if (touch) wait = setTimeout(() => { if (pop?.kind !== "note") showSelection(true); }, 350); });
  root.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && pop) { const m = pop.mark; close(); if (m) root.querySelector(`[data-id="${m.id}"]`)?.focus({ preventScroll: true }); return; }
    if ((e.key === "Enter" || e.key === " ") && e.target.dataset.id) { e.preventDefault(); tapped(e.target); box.querySelector("button")?.focus({ preventScroll: true }); }
  });
  document.addEventListener("copy", (e) => { if (sel && getSelection().isCollapsed) { e.clipboardData.setData("text/plain", words(sel)); e.preventDefault(); close(); } });
  addEventListener("resize", place);

  // ---- Listen: the clip, its sentences, and the start of each word (site/data/narration.toml).
  const listen = $("[data-listen]"), bar = $("[data-player]"), pp = $("[data-pp]"), speed = $("[data-speed]");
  const units = JSON.parse(root.dataset.times);
  const spoken = [];
  let from = 0;
  units.forEach((u) => {
    const flat = text.replace(/\n/g, " "), at = flat.indexOf(u.text, from);
    from = at + u.text.length;
    const list = [...u.text.matchAll(/\S+/g)];
    u.first = spoken.length;
    // A word keeps its mark until the next word starts, so a pause leaves the mark in place.
    list.forEach((m, i) => spoken.push({ start: at + m.index, end: at + m.index + m[0].length, t0: u.words[i], t1: u.words[i + 1] ?? u.end }));
  });
  // The player says how much of the chapter is left, so the foot does not say it too.
  const foot = $("[data-foot]"), show = (on) => { bar.hidden = !on; foot.style.visibility = on ? "hidden" : ""; };
  const RATES = [1, 1.25, 1.5, 2];
  let audio = null;
  const say = (w) => {
    if (w === word) return;
    word = w;
    // A new paint would end a drag of the visitor.
    if (!down && getSelection().isCollapsed) { paint(); place(); }
  };
  const run = () => {
    if (!audio || audio.paused) return;
    const t = audio.currentTime;
    say(spoken.find((w) => t >= w.t0 && t < w.t1) || word);
    requestAnimationFrame(run);
  };
  const state = () => {
    const on = !audio.paused;
    pp.innerHTML = icon(on ? "pause" : "play");
    pp.setAttribute("aria-label", on ? "Pause" : "Play");
  };
  const stop = () => { audio.pause(); audio.currentTime = 0; say(null); show(false); listen.setAttribute("aria-pressed", "false"); if (step) guide.hidden = false; };
  // The host sends a file only as a whole (no Range), so a browser cannot go to a place that it
  // does not have, and Safari does not play the file at all. So the page takes the whole clip
  // first: when the reader comes on the screen, so that a press plays at once.
  let clip = null;
  const load = () => {
    if (clip) return clip;
    audio = new Audio();
    ["play", "pause"].forEach((n) => audio.addEventListener(n, () => { state(); run(); }));
    audio.addEventListener("ended", stop);
    const url = audio.canPlayType('audio/ogg; codecs="opus"') ? root.dataset.opus : root.dataset.m4a;
    clip = fetch(url)
      .then((r) => { if (!r.ok) throw new Error(r.status); return r.blob(); })
      .then((b) => new Promise((done, fail) => {
        audio.addEventListener("loadedmetadata", done, { once: true });
        audio.addEventListener("error", fail, { once: true });
        audio.src = URL.createObjectURL(b);
      }));
    // After a fault, the next press tries again.
    clip.catch(() => { clip = null; });
    return clip;
  };
  const seek = (t) => { audio.currentTime = t; };
  const play = (at) => {
    show(true);
    guide.hidden = true;
    listen.setAttribute("aria-pressed", "true");
    load().then(() => {
      if (bar.hidden) return;
      seek((spoken.find((w) => w.end > at) || spoken[0]).t0);
      audio.play().catch(state);
    }, () => { if (!bar.hidden) stop(); });
  };
  new IntersectionObserver((es, io) => {
    if (es.some((e) => e.isIntersecting)) { io.disconnect(); load().catch(() => {}); }
  }).observe(win);
  const jump = (d) => {
    if (audio.readyState < 1) return;
    const t = audio.currentTime, i = Math.max(0, units.findLastIndex((u) => u.start <= t + 0.05));
    const u = units[Math.min(Math.max(i + (d < 0 && t - units[i].start > 1.5 ? 0 : d), 0), units.length - 1)];
    seek(u.start + 0.01);
    say(spoken[u.first]);
  };
  listen.addEventListener("click", () => { if (bar.hidden) play(0); else stop(); });
  pp.addEventListener("click", () => { if (audio.paused) audio.play().catch(state); else audio.pause(); });
  $("[data-prev]").addEventListener("click", () => jump(-1));
  $("[data-next]").addEventListener("click", () => jump(1));
  speed.addEventListener("click", () => {
    audio.playbackRate = RATES[(RATES.indexOf(audio.playbackRate) + 1) % RATES.length];
    speed.textContent = audio.playbackRate + "×";
    speed.setAttribute("aria-label", "Speed: " + speed.textContent);
  });

  // ---- The start: the last line of the chapter is selected, with its popover.
  listen.hidden = false;
  const line = root.dataset.line, at = text.indexOf(line);
  sel = { start: at, end: at + line.length };
  paint();
  open("select", null, { first: true });
  teach("colour");
  document.fonts?.ready.then(place);
})();
