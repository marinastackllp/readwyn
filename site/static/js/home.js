(() => {
  "use strict";
  const $ = (r, s) => r.querySelector(s);
  const $$ = (r, s) => [...r.querySelectorAll(s)];

  const shelf = $(document, "[data-shelf]"), books = $$(shelf, ".bk");
  const out = $(document, "[data-line-out]"), by = $(document, "[data-by-out]"), hint = $(document, "[data-hint]");
  const place = () => {
    const vw = shelf.clientWidth, first = shelf.getBoundingClientRect().left;
    const at = books.map((b) => { const r = b.getBoundingClientRect(); return [r.left - first, r.width, r.height * 0.667]; });
    books.forEach((b, i) => {
      const [x, w, c] = at[i], edge = 12;
      const to = Math.min(Math.max(x + (w - c) / 2, edge), vw - edge - c);
      b.style.setProperty("--dx", (to - x).toFixed(1) + "px");
      b.disabled = x + w < 8 || x > vw - 8;
    });
    const box = document.createElement("div");
    box.style.cssText = `position:absolute;visibility:hidden;width:${out.parentNode.clientWidth}px`;
    box.append(...books.map((b) => { const p = out.cloneNode(); p.textContent = b.dataset.line; return p; }));
    out.parentNode.append(box);
    const most = Math.max(...[...box.children].map((p) => p.getBoundingClientRect().height));
    box.remove();
    out.parentNode.style.minHeight = Math.ceil(most) + "px";
  };
  const pick = (b, focus) => {
    books.forEach((x) => { const on = x === b; x.setAttribute("aria-checked", on); if (b) x.tabIndex = on ? 0 : -1; });
    hint.hidden = !!b;
    if (!b) return;
    if (focus) b.focus({ preventScroll: true });
    out.textContent = b.dataset.line;
    by.textContent = `${b.dataset.t}, ${b.dataset.a}`;
  };
  books.forEach((b) => {
    // A press on the open book puts it back, so the books behind it are free.
    b.addEventListener("click", () => pick(b.getAttribute("aria-checked") === "true" ? null : b));
    b.addEventListener("keydown", (e) => {
      const d = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
      if (!d) return;
      e.preventDefault();
      const seen = books.filter((x) => !x.disabled);
      pick(seen[(seen.indexOf(b) + d + seen.length) % seen.length], true);
    });
  });
  hint.hidden = false;
  place();
  document.fonts?.ready.then(place);
  requestAnimationFrame(() => requestAnimationFrame(() => shelf.classList.add("go")));
  addEventListener("resize", place);

  const room = $(document, "[data-room]"), lamp = $(room, "[data-lamp]");
  const light = (eve) => { room.classList.toggle("eve", eve); lamp.setAttribute("aria-checked", eve); };
  lamp.hidden = false;
  light(matchMedia("(prefers-color-scheme: dark)").matches);
  lamp.addEventListener("click", () => light(!room.classList.contains("eve")));
})();
